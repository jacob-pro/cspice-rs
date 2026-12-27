use super::system::{Tdb, Tdt, UniformTimeSystem};
use super::{JulianDate, SecondsPastJ2000, TimeOps};
use crate::error::{get_last_error, Error};
use crate::string::CStrExt;
use cspice_sys::{unitim_c, SpiceDouble};
use std::ffi::CStr;

mod sealed {
    use super::*;

    pub trait Sealed {}

    impl<S: UniformTimeSystem> Sealed for SecondsPastJ2000<S> {}
    impl Sealed for JulianDate<Tdb> {}
    impl Sealed for JulianDate<Tdt> {}
}

/// A numeric, additive time representation supported by SPICE's UNITIM.
pub trait UniformTimeScale: sealed::Sealed + From<SpiceDouble> + Into<SpiceDouble> {
    /// SPICE time scale identifier accepted by UNITIM.
    const NAME: &'static CStr;
}

impl<S: UniformTimeSystem> UniformTimeScale for SecondsPastJ2000<S> {
    const NAME: &'static CStr = S::NAME;
}

impl UniformTimeScale for JulianDate<Tdb> {
    const NAME: &'static CStr = c"JDTDB";
}

impl UniformTimeScale for JulianDate<Tdt> {
    const NAME: &'static CStr = c"JDTDT";
}

impl TimeOps {
    /// Convert between uniform time scales using [unitim_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/unitim_c.html).
    ///
    /// Requires time conversion constants normally supplied by a
    /// leapseconds kernel (LSK). Leap second history is not used.
    ///
    /// ```no_run
    /// use cspice::time::{Et, JulianDate, SecondsPastJ2000, system::{Tai, Tdt}};
    /// # fn main() -> Result<(), cspice::Error> {
    /// let spice = cspice::CSpice::acquire();
    /// spice.kernels().furnish("naif0012.tls")?;
    /// let tai: SecondsPastJ2000<Tai> = spice.time().convert_uniform_time(Et::new(0.0))?;
    /// let jd = spice.time().convert_uniform_time::<JulianDate<Tdt>>(tai)?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn convert_uniform_time<T: UniformTimeScale>(
        &self,
        time: impl UniformTimeScale,
    ) -> Result<T, Error> {
        fn scale_name<S: UniformTimeScale>(_: &S) -> &'static CStr {
            S::NAME
        }

        let input = scale_name(&time);
        let value = unsafe { unitim_c(time.into(), input.as_spice_ptr(), T::NAME.as_spice_ptr()) };
        get_last_error()?;
        Ok(T::from(value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::cspice_with_test_kernels;
    use crate::time::calendar::Gregorian;
    use crate::time::system::{Gps, Tai, Utc};
    use crate::time::{DateTime, Et, J2000, SECONDS_PER_DAY};
    use googletest::prelude::*;
    use static_assertions::assert_not_impl_any;

    assert_not_impl_any!(JulianDate<Utc>: UniformTimeScale);
    assert_not_impl_any!(SecondsPastJ2000<Utc>: UniformTimeScale);

    #[test]
    fn uniform_time_scale_names() {
        assert_eq!(Et::NAME, c"TDB");
        assert_eq!(SecondsPastJ2000::<Tdt>::NAME, c"TDT");
        assert_eq!(SecondsPastJ2000::<Tai>::NAME, c"TAI");
        assert_eq!(SecondsPastJ2000::<Gps>::NAME, c"GPS");
        assert_eq!(JulianDate::<Tdb>::NAME, c"JDTDB");
        assert_eq!(JulianDate::<Tdt>::NAME, c"JDTDT");
    }

    #[test]
    fn julian_dates_preserve_milliseconds() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let et = Et::new(0.001);
        let tdb: JulianDate<Tdb> = spice.time().convert_uniform_time(et)?;
        let tdt: JulianDate<Tdt> = spice.time().convert_uniform_time(et)?;
        // Adjacent f64 Julian dates near J2000 are about 40.2 microseconds apart.
        assert_that!(
            spice.time().convert_uniform_time::<Et>(tdb)?.value,
            near(et.value, 21e-6)
        );
        assert_that!(
            spice.time().convert_uniform_time::<Et>(tdt)?.value,
            near(et.value, 21e-6)
        );
        Ok(())
    }

    #[test]
    fn uniform_time_conversions() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let tdt = SecondsPastJ2000::<Tdt>::new(0.0);
        let tai: SecondsPastJ2000<Tai> = spice.time().convert_uniform_time(tdt)?;
        let gps: SecondsPastJ2000<Gps> = spice.time().convert_uniform_time(tai)?;
        assert_that!(tai.value, near(-32.184, 1e-12));
        assert_that!(gps.value, near(-51.184, 1e-12));

        let jd: JulianDate<Tdt> = spice.time().convert_uniform_time(gps)?;
        assert_that!(jd.value, near(J2000, 1e-10));
        let et: Et = spice.time().convert_uniform_time(jd)?;
        assert_that!(et.value, near(-0.000073, 1e-6));
        let noon = DateTime::<Gregorian, _>::new(2000, 1, 1, 12, 0, 0.0, Tdt);
        assert_that!(
            spice.time().date_time_to_et(noon)?.value,
            near(et.value, 1e-10)
        );
        assert_eq!(spice.time().et_to_date_time::<Gregorian, _>(et, Tdt)?, noon);

        let midnight = Et::new(-SECONDS_PER_DAY / 2.0);
        let jd: JulianDate<Tdb> = spice.time().convert_uniform_time(midnight)?;
        assert_that!(jd.value, near(J2000 - 0.5, 1e-10));
        let et = spice.time().convert_uniform_time::<Et>(jd)?;
        assert_that!(et.value, near(midnight.value, 1e-10));
        Ok(())
    }
}
