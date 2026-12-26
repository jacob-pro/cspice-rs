use crate::time::calendar::Calendar;
use crate::time::system::FormattableTimeSystem;
use crate::time::{DateTime, Et, TimeOps};
use crate::Error;
use cspice_sys::SpiceDouble;
use std::fmt::{Display, Formatter};
use std::marker::PhantomData;

/// A count of days and fractional days since noon on 1 January 4713 BC in the Julian calendar.
///
/// See [Julian Date](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/req/time.html#Julian%20Date).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct JulianDate<S: FormattableTimeSystem> {
    pub value: SpiceDouble,
    scale: PhantomData<S>,
}

impl<S: FormattableTimeSystem> From<SpiceDouble> for JulianDate<S> {
    fn from(s: SpiceDouble) -> Self {
        JulianDate::new(s)
    }
}

impl<S: FormattableTimeSystem> From<JulianDate<S>> for SpiceDouble {
    fn from(jd: JulianDate<S>) -> Self {
        jd.value
    }
}

impl<S: FormattableTimeSystem> JulianDate<S> {
    #[inline]
    pub fn new(jd: SpiceDouble) -> Self {
        Self {
            value: jd,
            scale: Default::default(),
        }
    }
}

impl TimeOps {
    /// Convert a Julian date to ephemeris time (TDB).
    pub fn julian_date_to_et<S: FormattableTimeSystem>(
        &self,
        jd: JulianDate<S>,
    ) -> Result<Et, Error> {
        self.string_to_et(jd.to_string())
    }

    /// Convert ephemeris time (TDB) to a Julian date in the requested time system.
    pub fn et_to_julian_date<S: FormattableTimeSystem>(
        &self,
        et: Et,
    ) -> Result<JulianDate<S>, Error> {
        let picture = format!("JULIAND.############# ::{}", S::name());
        let output = self.et_to_string(et, picture)?;
        let value = output
            .trim()
            .parse()
            .expect("TIMOUT should return a numeric Julian date for JULIAND");
        Ok(JulianDate::new(value))
    }

    /// Convert a calendar date and time to a Julian date in the same time system.
    pub fn date_time_to_julian_date<C: Calendar, S: FormattableTimeSystem>(
        &self,
        dt: DateTime<C, S>,
    ) -> Result<JulianDate<S>, Error> {
        self.et_to_julian_date(self.date_time_to_et(dt)?)
    }
}

impl<S: FormattableTimeSystem> Display for JulianDate<S> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "JD {} {}", S::name(), self.value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::cspice_with_test_data;
    use crate::time::calendar::{Gregorian, Mixed};
    use crate::time::system::{Tdb, Utc};
    use crate::time::J2000;

    #[test]
    fn test_et_to_jd() -> Result<(), Error> {
        let spice = cspice_with_test_data();
        assert_eq!(
            spice.time().et_to_julian_date(Et::new(0.0))?,
            JulianDate::<Tdb>::new(J2000)
        );
        Ok(())
    }

    #[test]
    fn test_date_time_to_jd() -> Result<(), Error> {
        let spice = cspice_with_test_data();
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
