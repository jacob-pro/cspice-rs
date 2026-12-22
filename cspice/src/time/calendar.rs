//! The calendars supported by SPICE.

use std::ffi::CStr;

mod sealed {
    pub trait Sealed {}
    impl Sealed for super::Mixed {}
    impl Sealed for super::Gregorian {}
    impl Sealed for super::Julian {}
}

/// A built-in SPICE calendar. This trait is sealed.
///
/// See [Calendars in timout_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/timout_c.html).
pub trait Calendar: sealed::Sealed {
    fn short_name() -> &'static str;
    fn name() -> &'static CStr;
}

/// Uses the Julian calendar for dates prior to Oct 5, 1582, and the Gregorian calendar for dates
/// after Oct 15, 1582.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Mixed;

/// The Gregorian calendar. Dates before the Gregorian calendar's inception in 1582 are defined via
/// extrapolation.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Gregorian;

/// The Julian calendar.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Julian;

impl Calendar for Mixed {
    fn short_name() -> &'static str {
        "MCAL"
    }

    fn name() -> &'static CStr {
        c"MIXED"
    }
}

impl Calendar for Gregorian {
    fn short_name() -> &'static str {
        "GCAL"
    }

    fn name() -> &'static CStr {
        c"GREGORIAN"
    }
}

impl Calendar for Julian {
    fn short_name() -> &'static str {
        "JCAL"
    }

    fn name() -> &'static CStr {
        c"JULIAN"
    }
}
