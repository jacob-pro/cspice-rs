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
        let output = self.time_out(et, picture)?;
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
