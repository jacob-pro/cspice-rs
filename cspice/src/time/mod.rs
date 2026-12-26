//! Structures and functions for the various SPICE time subsystems.
#[cfg(feature = "chrono")]
mod chrono;
mod date_time;
mod defaults;
mod julian_date;
mod local_solar_time;
mod seconds_past_j2000;
mod time_strings;
mod uniform;

pub mod calendar;
pub mod system;

#[cfg(feature = "chrono")]
pub use chrono::ChronoError;
pub use date_time::DateTime;
pub use julian_date::JulianDate;
pub use local_solar_time::{LocalSolarTime, LongitudeConvention};
pub use seconds_past_j2000::SecondsPastJ2000;
pub use time_strings::{TimePictureError, UtcFormat};
pub use uniform::UniformTimeScale;

pub use crate::constants::{
    B1900, B1950, J1900, J1950, J2000, J2100, SECONDS_PER_DAY, SECONDS_PER_JULIAN_YEAR,
    SECONDS_PER_TROPICAL_YEAR,
};
use crate::error::get_last_error;
use crate::string::CStrExt;
use crate::SpiceError;
use cspice_sys::{deltet_c, SpiceDouble};
use std::ffi::CStr;
use std::marker::PhantomData;

/// Ephemeris time in TDB seconds past J2000.
pub type Et = SecondsPastJ2000<system::Tdb>;

/// Time conversions available through [`crate::CSpice::time`].
pub struct TimeOps(pub(crate) PhantomData<*mut ()>);

impl TimeOps {
    /// Return ET minus UTC in seconds at the given ephemeris time.
    /// Requires a leap seconds kernel.
    ///
    /// See [deltet_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/deltet_c.html).
    pub fn delta_et(&self, et: Et) -> Result<SpiceDouble, SpiceError> {
        self.delta_et_at(et.value, c"ET")
    }

    fn delta_et_at(&self, epoch: SpiceDouble, system: &CStr) -> Result<SpiceDouble, SpiceError> {
        let mut delta = 0.0;
        unsafe { deltet_c(epoch, system.as_spice_ptr(), &mut delta) };
        get_last_error()?;
        Ok(delta)
    }
}

#[cfg(test)]
mod tests {
    use crate::tests::cspice_with_test_data;
    use crate::Error;

    #[test]
    fn delta_et() -> Result<(), Error> {
        use googletest::prelude::*;
        let spice = cspice_with_test_data();
        let et = spice.time().string_to_et("2000 JAN 01 12:00:00 UTC")?;
        assert_that!(spice.time().delta_et(et)?, near(64.183927, 1e-6));
        Ok(())
    }
}
