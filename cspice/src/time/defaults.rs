use super::{calendar::Calendar, system::FormattableTimeSystem, TimeOps};
use crate::common::{GET, SET};
use crate::error::get_last_error;
use crate::string::{c_str_from_buffer, CStrExt, TryIntoSpiceStr};
use crate::{Error, SpiceError};
use cspice_sys::{timdef_c, tparch_c, tsetyr_c, SpiceInt};
use std::ffi::{CStr, CString};

/// Time defaults are process-wide and persist after the handle is dropped.
impl TimeOps {
    fn get_default(&self, item: &CStr) -> CString {
        // TIMDEF stores each value in a 16-character field.
        let mut value = [0; 17];
        unsafe {
            timdef_c(
                GET.as_spice_ptr(),
                item.as_spice_ptr(),
                value.len() as SpiceInt,
                value.as_mut_ptr(),
            );
        }
        get_last_error().expect("valid TIMDEF item and output buffer");
        c_str_from_buffer(&value).to_owned()
    }

    fn set_default(&self, item: &CStr, value: &CStr) -> Result<(), SpiceError> {
        unsafe {
            timdef_c(
                SET.as_spice_ptr(),
                item.as_spice_ptr(),
                0,
                value.as_spice_ptr(),
            )
        };
        get_last_error()
    }

    /// Return the calendar used by [Self::string_to_et] and [Self::et_to_string]
    /// unless overridden.
    ///
    /// See [timdef_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/timdef_c.html).
    pub fn default_calendar(&self) -> CString {
        self.get_default(c"CALENDAR")
    }

    pub(super) fn set_calendar(&self, name: &CStr) {
        self.set_default(c"CALENDAR", name)
            .expect("valid SPICE calendar");
    }

    /// Set the calendar for parsing dates with [Self::string_to_et] and
    /// formatting them with [Self::et_to_string]. A picture can override this
    /// setting with `::GCAL`, `::JCAL` or `::MCAL`.
    ///
    /// [Self::date_time_to_et] and [Self::et_to_date_time] use the calendar
    /// specified by their type parameter.
    ///
    /// See [timdef_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/timdef_c.html).
    pub fn set_default_calendar<C: Calendar>(&self) {
        self.set_calendar(C::name());
    }

    /// Return the time system used by [Self::string_to_et] and [Self::et_to_string]
    /// when no system or zone is specified. The initial value is `UTC`.
    /// Returns `None` when a [default time zone](Self::default_time_zone) is active.
    ///
    /// See [timdef_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/timdef_c.html).
    pub fn default_time_system(&self) -> Option<CString> {
        let system = self.get_default(c"SYSTEM");
        (!system.is_empty()).then_some(system)
    }

    /// Set the time system for unlabeled times and clear the default time zone.
    ///
    /// [Self::string_to_et] uses this system when the input omits the system
    /// and zone. [Self::et_to_string] uses it when the picture omits both markers.
    /// [Self::et_to_utc] always formats in UTC.
    ///
    /// See [timdef_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/timdef_c.html).
    pub fn set_default_time_system<S: FormattableTimeSystem>(&self) {
        self.set_default(c"SYSTEM", S::NAME)
            .expect("valid SPICE time system");
    }

    /// Return the UTC offset used by [Self::string_to_et] and [Self::et_to_string]
    /// when no system or zone is specified. Returns `None` when a
    /// [default time system](Self::default_time_system) is active.
    ///
    /// See [timdef_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/timdef_c.html).
    pub fn default_time_zone(&self) -> Option<CString> {
        let zone = self.get_default(c"ZONE");
        (!zone.is_empty()).then_some(zone)
    }

    /// Set a UTC offset such as `UTC+5:30` or a US zone such as `PST` and
    /// clear the default time system.
    ///
    /// [Self::string_to_et] interprets unlabeled times in this zone.
    /// [Self::et_to_string] formats in this zone unless the picture specifies
    /// a system or zone. [Self::et_to_utc] always formats in UTC.
    ///
    /// See [timdef_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/timdef_c.html).
    pub fn set_default_time_zone(&self, zone: impl TryIntoSpiceStr) -> Result<(), Error> {
        self.set_default(c"ZONE", &zone.into_spice_str()?)?;
        Ok(())
    }

    /// Control whether [Self::parse_utc_seconds] rejects out-of-range components.
    ///
    /// By default, CSPICE normalizes dates such as `1993 FEB 35` to `1993 MAR 07`.
    /// Pass `true` to reject such dates or `false` to restore permissive parsing.
    ///
    /// See [tparch_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/tparch_c.html).
    pub fn set_time_component_checks(&self, enabled: bool) {
        let setting = if enabled { c"YES" } else { c"NO" };
        unsafe { tparch_c(setting.as_spice_ptr()) };
        get_last_error().expect("valid TPARCH setting");
    }

    /// Set the first year of the 100-year window used by [Self::string_to_et]
    /// and [Self::parse_utc_seconds] to expand abbreviated years.
    /// N0067 defaults to 1969 through 2068 and ignores non-positive values.
    /// With a start year of 1980, `75` expands to 2075 and `80` expands to 1980.
    ///
    /// It does not change how [Self::et_to_string] displays years.
    ///
    /// See [tsetyr_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/tsetyr_c.html).
    pub fn set_year_expansion_start(&self, year: SpiceInt) {
        unsafe { tsetyr_c(year) };
        get_last_error().expect("TSETYR is error free");
    }
}

#[cfg(test)]
mod tests {
    use crate::tests::cspice_with_test_data;
    use crate::time::calendar::{Gregorian, Julian};
    use crate::time::system::{Tdb, Utc};
    use crate::time::TimeParseError;
    use crate::{CSpice, Error};

    #[test]
    fn time_defaults() -> Result<(), Error> {
        let spice = CSpice::acquire();
        spice.time().set_default_calendar::<Julian>();
        assert_eq!(spice.time().default_calendar().as_c_str(), c"JULIAN");
        spice.time().set_default_calendar::<Gregorian>();

        spice.time().set_default_time_zone("PST")?;
        assert_eq!(spice.time().default_time_zone().as_deref(), Some(c"UTC-8"));
        assert_eq!(spice.time().default_time_system(), None);
        assert!(spice.time().set_default_time_zone("invalid").is_err());
        spice.time().set_default_time_system::<Tdb>();
        assert_eq!(spice.time().default_time_system().as_deref(), Some(c"TDB"));
        assert_eq!(spice.time().default_time_zone(), None);
        spice.time().set_default_time_system::<Utc>();
        Ok(())
    }

    #[test]
    fn time_component_checks() -> Result<(), TimeParseError> {
        let spice = CSpice::acquire();
        let date = "1993 FEB 35";
        spice.time().set_time_component_checks(true);
        let strict = spice.time().parse_utc_seconds(date);
        spice.time().set_time_component_checks(false);
        assert!(matches!(strict, Err(TimeParseError::InvalidTime(_))));
        assert_eq!(
            spice.time().parse_utc_seconds(date)?,
            spice.time().parse_utc_seconds("1993 MAR 07")?
        );
        Ok(())
    }

    #[test]
    fn abbreviated_years() -> Result<(), Error> {
        let spice = cspice_with_test_data();
        spice.time().set_year_expansion_start(1980);
        let expanded = spice.time().string_to_et("75 JAN 01 UTC");
        spice.time().set_year_expansion_start(1969);
        assert_eq!(expanded?, spice.time().string_to_et("2075 JAN 01 UTC")?);
        assert_eq!(
            spice.time().string_to_et("75 JAN 01 UTC")?,
            spice.time().string_to_et("1975 JAN 01 UTC")?
        );
        Ok(())
    }
}
