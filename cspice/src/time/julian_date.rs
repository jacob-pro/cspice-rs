use crate::time::calendar::Calendar;
use crate::time::system::System;
use crate::time::{DateTime, Et, TimeOps};
use crate::Error;
use cspice_sys::SpiceDouble;
use std::fmt::{Display, Formatter};
use std::marker::PhantomData;

/// See [Julian Date](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/req/time.html#Julian%20Date).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct JulianDate<S: System> {
    pub value: SpiceDouble,
    scale: PhantomData<S>,
}

impl<S: System> From<SpiceDouble> for JulianDate<S> {
    fn from(s: SpiceDouble) -> Self {
        JulianDate::new(s)
    }
}

impl<S: System> JulianDate<S> {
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
    pub fn julian_date_to_et<S: System>(&self, jd: JulianDate<S>) -> Result<Et, Error> {
        self.string_to_et(jd.to_string())
    }

    /// Convert ephemeris time (TDB) to a Julian date in the requested time system.
    pub fn et_to_julian_date<S: System>(&self, et: Et) -> Result<JulianDate<S>, Error> {
        let picture = format!("JULIAND.############# ::{}", S::system_name());
        let output = self.time_out(et, picture, 40)?;
        let value = output
            .trim()
            .parse()
            .expect("TIMOUT should return a numeric Julian date for JULIAND");
        Ok(JulianDate::new(value))
    }

    /// Convert a calendar date and time to a Julian date in the same time system.
    pub fn date_time_to_julian_date<C: Calendar, S: System>(
        &self,
        dt: DateTime<C, S>,
    ) -> Result<JulianDate<S>, Error> {
        self.et_to_julian_date(self.date_time_to_et(dt)?)
    }
}

impl<S: System> Display for JulianDate<S> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "JD {} {}", S::system_name(), self.value)
    }
}
