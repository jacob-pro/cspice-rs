use super::{Et, TimeOps};
use crate::error::get_last_error;
use crate::string::{c_str_from_buffer, CStrExt};
use crate::SpiceError;
use cspice_sys::{et2lst_c, SpiceDouble, SpiceInt};
use std::ffi::CStr;

/// Longitude convention for [TimeOps::et_to_local_solar_time].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LongitudeConvention {
    Planetocentric,
    Planetographic,
}

impl LongitudeConvention {
    pub(crate) fn as_c_str(&self) -> &'static CStr {
        match self {
            Self::Planetocentric => c"PLANETOCENTRIC",
            Self::Planetographic => c"PLANETOGRAPHIC",
        }
    }
}

/// Local true solar time, expressed as both clock components and formatted strings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalSolarTime {
    pub hour: SpiceInt,
    pub minute: SpiceInt,
    pub second: SpiceInt,
    /// Time on a 24-hour clock.
    pub time: String,
    /// Time on a 12-hour clock with an A.M. or P.M. suffix.
    pub ampm: String,
}

impl TimeOps {
    /// Compute local true solar time at a longitude in radians on a body
    /// identified by its NAIF ID. Requires ephemeris and body orientation data.
    ///
    /// See [et2lst_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/et2lst_c.html).
    pub fn et_to_local_solar_time(
        &self,
        et: Et,
        body: SpiceInt,
        longitude: SpiceDouble,
        convention: LongitudeConvention,
    ) -> Result<LocalSolarTime, SpiceError> {
        let (mut hour, mut minute, mut second) = (0, 0, 0);
        let mut time = [0; 9];
        let mut ampm = [0; 14];
        unsafe {
            et2lst_c(
                et.value,
                body,
                longitude,
                convention.as_c_str().as_spice_ptr(),
                time.len() as SpiceInt,
                ampm.len() as SpiceInt,
                &mut hour,
                &mut minute,
                &mut second,
                time.as_mut_ptr(),
                ampm.as_mut_ptr(),
            );
        }
        get_last_error()?;
        Ok(LocalSolarTime {
            hour,
            minute,
            second,
            time: c_str_from_buffer(&time).to_string_lossy().into_owned(),
            ampm: c_str_from_buffer(&ampm).to_string_lossy().into_owned(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::LongitudeConvention;
    use crate::tests::cspice_with_test_kernels;
    use crate::Error;

    #[test]
    fn solar_time_at_greenwich() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let et = spice.time().string_to_et("2000 JAN 01 12:00:00 UTC")?;
        for convention in [
            LongitudeConvention::Planetocentric,
            LongitudeConvention::Planetographic,
        ] {
            let local = spice
                .time()
                .et_to_local_solar_time(et, 399, 0.0, convention)?;
            assert_eq!((local.hour, local.minute, local.second), (11, 56, 31));
            assert_eq!(local.time, "11:56:31");
            assert_eq!(local.ampm, "11:56:31 A.M.");
        }
        Ok(())
    }
}
