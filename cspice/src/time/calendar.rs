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
    /// Prefix this code with `::` (e.g. `::GCAL`) in [`et_to_string`](super::TimeOps::et_to_string) pictures.
    const SHORT_NAME: &'static str;

    /// Pass this name (e.g. `GREGORIAN`) to [`set_default_calendar`](super::TimeOps::set_default_calendar).
    const NAME: &'static CStr;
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
    const SHORT_NAME: &'static str = "MCAL";
    const NAME: &'static CStr = c"MIXED";
}

impl Calendar for Gregorian {
    const SHORT_NAME: &'static str = "GCAL";
    const NAME: &'static CStr = c"GREGORIAN";
}

impl Calendar for Julian {
    const SHORT_NAME: &'static str = "JCAL";
    const NAME: &'static CStr = c"JULIAN";
}
