use super::system::{TimeSystem, Utc};
use super::{Et, SecondsPastJ2000, TimeOps, J2000, SECONDS_PER_DAY};
use crate::SpiceError;
use cspice_sys::SpiceDouble;
use std::fmt::{Display, Formatter};
use std::marker::PhantomData;

/// A count of days and fractional days since noon on 1 January 4713 BC in the Julian calendar.
///
/// Use [TimeOps::convert_uniform_time] for TDB and TDT. For UTC, use
/// [TimeOps::et_to_utc_julian_date] and [TimeOps::utc_julian_date_to_et].
///
/// See [Julian Date](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/req/time.html#Julian%20Date).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct JulianDate<S: TimeSystem> {
    pub value: SpiceDouble,
    scale: PhantomData<S>,
}

impl<S: TimeSystem> From<SpiceDouble> for JulianDate<S> {
    fn from(s: SpiceDouble) -> Self {
        JulianDate::new(s)
    }
}

impl<S: TimeSystem> From<JulianDate<S>> for SpiceDouble {
    fn from(jd: JulianDate<S>) -> Self {
        jd.value
    }
}

impl<S: TimeSystem> JulianDate<S> {
    #[inline]
    pub const fn new(jd: SpiceDouble) -> Self {
        Self {
            value: jd,
            scale: PhantomData,
        }
    }
}

impl TimeOps {
    /// Convert ephemeris time to a UTC Julian date. Requires a leap seconds kernel.
    ///
    /// Each day is treated as 86,400 seconds, so a positive leap second shares
    /// its Julian date with the first second of the next day. Keep the original
    /// [Et] if you need to distinguish those instants.
    pub fn et_to_utc_julian_date(&self, et: Et) -> Result<JulianDate<Utc>, SpiceError> {
        // TIMOUT limits Julian dates to 14 significant digits, losing milliseconds
        // near J2000. Use DELTET because UNITIM only supports uniform time scales.
        let utc = et.value - self.delta_et(et)?;
        Ok(JulianDate::new(J2000 + utc / SECONDS_PER_DAY))
    }

    /// Convert a UTC Julian date to ephemeris time. Requires a leap seconds kernel.
    ///
    /// For a Julian date shared by a positive leap second and the first second
    /// of the next day, SPICE selects the latter.
    pub fn utc_julian_date_to_et(&self, jd: JulianDate<Utc>) -> Result<Et, SpiceError> {
        // Use DELTET in UTC mode to invert the conversion without parsing a string.
        let utc = SecondsPastJ2000::<Utc>::new((jd.value - J2000) * SECONDS_PER_DAY);
        Ok(Et::new(utc.value + self.delta_et(utc)?))
    }
}

impl<S: TimeSystem> Display for JulianDate<S> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "JD {} {}", S::name(), self.value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::cspice_with_test_kernels;
    use crate::time::calendar::{Gregorian, Mixed};
    use crate::time::DateTime;
    use crate::Error;
    use googletest::prelude::*;

    #[test]
    fn utc_julian_date_preserves_milliseconds() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let et = spice.time().string_to_et("2000 JAN 01 12:00:00.001 UTC")?;
        let jd = spice.time().et_to_utc_julian_date(et)?;
        assert_that!((jd.value - J2000) * SECONDS_PER_DAY, near(0.001, 21e-6));
        assert_that!(
            spice.time().utc_julian_date_to_et(jd)?.value,
            near(et.value, 21e-6)
        );
        Ok(())
    }

    #[test]
    fn utc_julian_date_maps_leap_second_to_midnight() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let leap = spice.time().string_to_et("2016 DEC 31 23:59:60 UTC")?;
        let midnight = spice.time().string_to_et("2017 JAN 01 00:00:00 UTC")?;
        let jd = spice.time().et_to_utc_julian_date(leap)?;
        assert_eq!(jd, spice.time().et_to_utc_julian_date(midnight)?);
        assert_that!(
            spice.time().utc_julian_date_to_et(jd)?.value,
            near(midnight.value, 1e-6)
        );
        Ok(())
    }

    #[test]
    fn utc_julian_date_is_independent_of_calendar_and_offset() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let utc = DateTime::<Mixed, _>::new(-599, 1, 1, 0, 0, 0.0, Utc::default());
        let local = DateTime::<Mixed, _>::new(-599, 1, 1, 3, 0, 0.0, Utc::positive(3, 0).unwrap());
        let gregorian = DateTime::<Gregorian, _>::new(-600, 12, 26, 0, 0, 0.0, Utc::default());
        let et = spice.time().date_time_to_et(utc)?;
        assert_eq!(spice.time().date_time_to_et(local)?, et);
        assert_eq!(spice.time().date_time_to_et(gregorian)?, et);

        let jd = spice.time().et_to_utc_julian_date(et)?;
        // Allow one f64 step at this Julian date.
        assert_that!(jd.value, near(1_502_273.5, 2.33e-10));
        Ok(())
    }
}
