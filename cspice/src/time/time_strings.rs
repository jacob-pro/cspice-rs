use super::{Et, TimeOps};
use crate::common::as_bool;
use crate::error::get_last_error;
use crate::string::{c_str_from_buffer, CStrExt, TryIntoSpiceStr};
use crate::{Error, SpiceError};
use cspice_sys::{et2utc_c, str2et_c, timout_c, tpictr_c, SpiceInt};
use std::ffi::CStr;

/// Predefined formats for [TimeOps::et_to_utc].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UtcFormat {
    /// `1986 APR 12 16:31:09.814`
    Calendar,
    /// `1986-102 // 16:31:09.814`
    DayOfYear,
    /// `JD 2446533.18834276`
    JulianDate,
    /// `1986-04-12T16:31:09.814`
    IsoCalendar,
    /// `1986-102T16:31:09.814`
    IsoDayOfYear,
}

impl UtcFormat {
    pub(crate) fn as_c_str(&self) -> &'static CStr {
        match self {
            Self::Calendar => c"C",
            Self::DayOfYear => c"D",
            Self::JulianDate => c"J",
            Self::IsoCalendar => c"ISOC",
            Self::IsoDayOfYear => c"ISOD",
        }
    }
}

/// Errors inferring a format picture with [TimeOps::infer_time_picture].
#[derive(Debug, Clone, thiserror::Error)]
pub enum TimePictureError {
    /// CSPICE could not recognize the sample and returned a diagnostic.
    #[error("{0}")]
    InvalidSample(String),
    /// The sample contained a NUL byte.
    #[error(transparent)]
    Nul(#[from] std::ffi::NulError),
    /// CSPICE reported a failure through its error subsystem.
    #[error(transparent)]
    Spice(#[from] SpiceError),
}

impl TimeOps {
    /// Convert a time string to Ephemeris Time (TDB)
    ///
    /// See [str2et_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/str2et_c.html)
    #[inline]
    pub fn string_to_et(&self, string: impl TryIntoSpiceStr) -> Result<Et, Error> {
        let mut output = 0f64;
        unsafe {
            str2et_c(string.into_spice_str()?.as_spice_ptr(), &mut output);
        };
        get_last_error()?;
        Ok(Et::new(output))
    }

    /// Convert Ephemeris Time to a different time format.
    ///
    /// See [timout_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/timout_c.html).
    #[inline]
    pub fn et_to_string(&self, et: Et, picture: impl TryIntoSpiceStr) -> Result<String, Error> {
        // CSPICE N0067 limits the format picture to 255 bytes and formatted output to 256 bytes.
        // Allow one extra byte for the NUL terminator in addition to the 256 output bytes.
        let mut buffer = [0; 257];
        unsafe {
            timout_c(
                et.value,
                picture.into_spice_str()?.as_spice_ptr(),
                buffer.len() as SpiceInt,
                buffer.as_mut_ptr(),
            );
        };
        get_last_error()?;
        Ok(c_str_from_buffer(&buffer).to_string_lossy().into_owned())
    }

    /// Infer a format picture for [Self::et_to_string] from a sample time string.
    ///
    /// See [tpictr_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/tpictr_c.html).
    pub fn infer_time_picture(
        &self,
        sample: impl TryIntoSpiceStr,
    ) -> Result<String, TimePictureError> {
        // N0067 uses 320-character fields for the picture and parser diagnostics.
        let mut picture = [0; 321];
        let mut message = [0; 321];
        let mut ok = 0;
        unsafe {
            tpictr_c(
                sample.into_spice_str()?.as_spice_ptr(),
                picture.len() as SpiceInt,
                message.len() as SpiceInt,
                picture.as_mut_ptr(),
                &mut ok,
                message.as_mut_ptr(),
            );
        }
        get_last_error()?;
        if !as_bool(ok) {
            return Err(TimePictureError::InvalidSample(
                c_str_from_buffer(&message).to_string_lossy().into_owned(),
            ));
        }
        Ok(c_str_from_buffer(&picture).to_string_lossy().into_owned())
    }

    /// Format an epoch in UTC using a loaded leap seconds kernel.
    /// CSPICE rounds fractional seconds (days for Julian dates) to the
    /// requested number of decimal places, capped at 14.
    ///
    /// See [et2utc_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/et2utc_c.html).
    pub fn et_to_utc(
        &self,
        et: Et,
        format: UtcFormat,
        precision: u8,
    ) -> Result<String, SpiceError> {
        let mut output = [0; 64];
        unsafe {
            et2utc_c(
                et.value,
                format.as_c_str().as_spice_ptr(),
                precision.into(),
                output.len() as SpiceInt,
                output.as_mut_ptr(),
            );
        }
        get_last_error()?;
        Ok(c_str_from_buffer(&output).to_string_lossy().into_owned())
    }
}

#[cfg(test)]
mod tests {
    use super::{TimePictureError, UtcFormat};
    use crate::tests::cspice_with_test_data;
    use crate::{CSpice, Error};

    #[test]
    fn infer_time_picture() -> Result<(), TimePictureError> {
        let spice = CSpice::acquire();
        assert!(matches!(
            spice.time().infer_time_picture("bad\0sample"),
            Err(TimePictureError::Nul(_))
        ));
        assert!(matches!(
            spice.time().infer_time_picture(""),
            Err(TimePictureError::Spice(_))
        ));
        assert!(
            matches!(spice.time().infer_time_picture("invalid"), Err(TimePictureError::InvalidSample(message)) if !message.is_empty())
        );
        assert_eq!(
            spice
                .time()
                .infer_time_picture("Thu Oct 01 11:11:11 PDT 1111")?,
            "Wkd Mon DD HR:MN:SC PDT YYYY ::UTC-7"
        );
        Ok(())
    }

    #[test]
    fn utc_formats_and_leap_seconds() -> Result<(), Error> {
        let spice = cspice_with_test_data();
        let et = spice.time().string_to_et("2000 JAN 01 12:00:00 UTC")?;
        for (format, expected) in [
            (UtcFormat::Calendar, "2000 JAN 01 12:00:00.000"),
            (UtcFormat::DayOfYear, "2000-001 // 12:00:00.000"),
            (UtcFormat::JulianDate, "JD 2451545.000"),
            (UtcFormat::IsoCalendar, "2000-01-01T12:00:00.000"),
            (UtcFormat::IsoDayOfYear, "2000-001T12:00:00.000"),
        ] {
            assert_eq!(spice.time().et_to_utc(et, format, 3)?, expected);
        }
        let leap = spice.time().string_to_et("2016 DEC 31 23:59:60.789 UTC")?;
        assert_eq!(
            spice.time().et_to_utc(leap, UtcFormat::IsoCalendar, 2)?,
            "2016-12-31T23:59:60.79"
        );
        assert_eq!(
            spice.time().et_to_utc(leap, UtcFormat::IsoCalendar, 0)?,
            "2017-01-01T00:00:00"
        );
        Ok(())
    }
}
