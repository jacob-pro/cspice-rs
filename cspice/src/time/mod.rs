//! Structures and functions for the various SPICE time subsystems.
#[cfg(feature = "chrono")]
mod chrono;
mod date_time;
mod julian_date;

pub mod calendar;
pub mod system;

#[cfg(feature = "chrono")]
pub use chrono::ChronoError;
pub use date_time::DateTime;
pub use julian_date::JulianDate;

use crate::common::SET;
use crate::error::{get_last_error, Error};
use crate::string::{static_spice_str, SpiceStr, SpiceString, StaticSpiceStr, StringParam};
use calendar::Calendar;
use cspice_sys::{str2et_c, timdef_c, timout_c, SpiceDouble, SpiceInt};
use derive_more::{From, Into};
use std::fmt::{Debug, Display, Formatter};
use std::marker::PhantomData;

pub(crate) static CALENDAR: StaticSpiceStr = static_spice_str!("CALENDAR");

/// Ephemeris Time (time in seconds past the ephemeris epoch J2000) (TDB).
///
/// See [ET Means TDB](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/FORTRAN/req/time.html#In%20the%20Toolkit%20ET%20Means%20TDB).
#[derive(Copy, Clone, Debug, PartialEq, From, Into)]
pub struct Et(pub SpiceDouble);

impl Display for Et {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "ET {}", self.0)
    }
}

/// Time conversions available through [`crate::CSpice::time`].
pub struct TimeOps(pub(crate) PhantomData<*mut ()>);

impl TimeOps {
    /// Convert Ephemeris Time to a different time format.
    ///
    /// `out_length` must be large enough to store the output string or otherwise this function
    /// will return Err.
    ///
    /// See [timout_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/timout_c.html).
    #[inline]
    pub fn time_out<'p, P: Into<StringParam<'p>>>(
        &self,
        et: Et,
        picture: P,
        out_length: usize,
    ) -> Result<String, Error> {
        let mut buffer = vec![0; out_length];
        unsafe {
            timout_c(
                et.0,
                picture.into().as_mut_ptr(),
                buffer.len() as SpiceInt,
                buffer.as_mut_ptr(),
            );
        };
        get_last_error()?;
        Ok(SpiceStr::from_buffer(&buffer).to_string())
    }

    /// Convert a time string to Ephemeris Time (TDB)
    ///
    /// See [str2et_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/str2et_c.html)
    #[inline]
    pub fn string_to_et<'p, P: Into<StringParam<'p>>>(&self, string: P) -> Result<Et, Error> {
        let mut output = 0f64;
        unsafe {
            str2et_c(string.into().as_mut_ptr(), &mut output);
        };
        get_last_error()?;
        Ok(Et(output))
    }

    /// Sets the default calendar to use with input strings.
    ///
    /// See [timdef_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/timdef_c.html).
    #[inline]
    pub fn set_default_calendar<C: Calendar>(&self) {
        let name = SpiceString::from(C::name());
        unsafe {
            timdef_c(
                SET.as_mut_ptr(),
                CALENDAR.as_mut_ptr(),
                0,
                name.as_mut_ptr(),
            );
        };
        get_last_error().unwrap();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::load_test_data;
    use crate::time::calendar::{Gregorian, Julian, Mixed};
    use crate::time::system::{Tdb, Utc};
    use crate::CSpice;

    #[test]
    fn failed_conversion_restores_default_calendar() -> Result<(), Error> {
        load_test_data();
        let spice = CSpice::acquire();
        let timestamp = "2000 JAN 01 12:00:00 TDB";
        let before = spice.time().string_to_et(timestamp)?;
        let invalid = DateTime::<Julian, _>::new(2000, 99, 99, 0, 0, 0.0, Tdb);
        assert!(spice.time().date_time_to_et(invalid).is_err());
        assert!(spice.time().date_time_to_julian_date(invalid).is_err());
        assert_eq!(spice.time().string_to_et(timestamp)?, before);
        Ok(())
    }

    #[test]
    fn negative_subhour_offset_round_trip() -> Result<(), Error> {
        load_test_data();
        let spice = CSpice::acquire();
        let offset = Utc::negative(0, 30).unwrap();
        let local = DateTime::<Gregorian, _>::new(2000, 1, 1, 11, 30, 0.0, offset);
        let et = spice.time().string_to_et("2000 JAN 01 12:00:00 UTC")?;
        assert_eq!(spice.time().date_time_to_et(local)?, et);
        assert_eq!(
            spice.time().et_to_date_time::<Gregorian, _>(et, offset)?,
            local
        );
        Ok(())
    }

    #[test]
    fn extended_years_round_trip() -> Result<(), Error> {
        load_test_data();
        let spice = CSpice::acquire();
        for year in [-40_000, 11_000, 40_000, 1_000_000] {
            let dt = DateTime::<Gregorian, _>::new(year, 1, 1, 0, 0, 0.0, Tdb);
            let et = spice.time().date_time_to_et(dt)?;
            assert_eq!(spice.time().et_to_date_time::<Gregorian, _>(et, Tdb)?, dt);
        }
        Ok(())
    }

    #[test]
    fn test_et_to_jd() -> Result<(), Error> {
        load_test_data();
        let spice = CSpice::acquire();
        assert_eq!(
            spice.time().et_to_julian_date(Et(0.0))?,
            JulianDate::<Tdb>::new(2451545.0)
        );
        Ok(())
    }

    #[test]
    fn test_jd_to_date_time() -> Result<(), Error> {
        load_test_data();
        let spice = CSpice::acquire();
        let jd = JulianDate::<Tdb>::new(1502273.5);
        let dt = spice.time().julian_date_to_date_time::<Mixed, _>(jd)?;
        assert_eq!(dt, DateTime::new(-599, 1, 1, 0, 0, 0.0, Tdb));
        Ok(())
    }

    #[test]
    fn test_date_time_to_jd() -> Result<(), Error> {
        load_test_data();
        let spice = CSpice::acquire();
        let jd = JulianDate::<Utc>::new(1502273.5);
        let utc = DateTime::<Mixed, _>::new(-599, 1, 1, 0, 0, 0.0, Utc::default());
        let local = DateTime::<Mixed, _>::new(-599, 1, 1, 3, 0, 0.0, Utc::positive(3, 0).unwrap());
        let gregorian = DateTime::<Gregorian, _>::new(-600, 12, 26, 0, 0, 0.0, Utc::default());
        assert_eq!(spice.time().date_time_to_julian_date(utc)?, jd);
        assert_eq!(spice.time().date_time_to_julian_date(local)?, jd);
        assert_eq!(spice.time().date_time_to_julian_date(gregorian)?, jd);
        Ok(())
    }
}
