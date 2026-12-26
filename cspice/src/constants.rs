//! CSPICE exposes these values through C functions, which Rust cannot call in
//! constant expressions. Defining them here makes them available at compile time
//! and avoids runtime FFI calls. Unit tests verify that each value matches the
//! corresponding function in the linked CSPICE library.

/// Speed of light in a vacuum, in kilometres per second.
///
/// Equivalent to [clight_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/clight_c.html).
pub const SPEED_OF_LIGHT: f64 = 299_792.458;

/// Julian date of the Besselian epoch B1900.
///
/// Equivalent to [b1900_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/b1900_c.html).
pub const B1900: f64 = 2_415_020.313_52;

/// Julian date of the Besselian epoch B1950.
///
/// Equivalent to [b1950_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/b1950_c.html).
pub const B1950: f64 = 2_433_282.423_459_05;

/// Julian date of the epoch J1900.
///
/// Equivalent to [j1900_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/j1900_c.html).
pub const J1900: f64 = 2_415_020.0;

/// Julian date of the epoch J1950.
///
/// Equivalent to [j1950_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/j1950_c.html).
pub const J1950: f64 = 2_433_282.5;

/// Julian date of the epoch J2000.
///
/// Equivalent to [j2000_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/j2000_c.html).
pub const J2000: f64 = 2_451_545.0;

/// Julian date of the epoch J2100.
///
/// Equivalent to [j2100_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/j2100_c.html).
pub const J2100: f64 = 2_488_070.0;

/// Number of seconds in a day.
///
/// Equivalent to [spd_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spd_c.html).
pub const SECONDS_PER_DAY: f64 = 86_400.0;

/// Number of seconds in a Julian year.
///
/// Equivalent to [jyear_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/jyear_c.html).
pub const SECONDS_PER_JULIAN_YEAR: f64 = 31_557_600.0;

/// Number of seconds in a tropical year as defined by SPICE.
///
/// Equivalent to [tyear_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/tyear_c.html).
pub const SECONDS_PER_TROPICAL_YEAR: f64 = 31_556_925.974_7;

#[cfg(test)]
mod tests {
    use super::*;
    use cspice_sys::SpiceInt;
    use std::f64::consts::{FRAC_PI_2, PI, TAU};

    #[test]
    fn physical_and_time_constants_match_cspice() {
        let _spice = crate::CSpice::acquire();
        unsafe {
            assert_eq!(SPEED_OF_LIGHT, cspice_sys::clight_c());
            assert_eq!(B1900, cspice_sys::b1900_c());
            assert_eq!(B1950, cspice_sys::b1950_c());
            assert_eq!(J1900, cspice_sys::j1900_c());
            assert_eq!(J1950, cspice_sys::j1950_c());
            assert_eq!(J2000, cspice_sys::j2000_c());
            assert_eq!(J2100, cspice_sys::j2100_c());
            assert_eq!(SECONDS_PER_DAY, cspice_sys::spd_c());
            assert_eq!(SECONDS_PER_JULIAN_YEAR, cspice_sys::jyear_c());
            assert_eq!(SECONDS_PER_TROPICAL_YEAR, cspice_sys::tyear_c());
        }
    }

    #[test]
    fn standard_library_constants_match_cspice() {
        let _spice = crate::CSpice::acquire();
        unsafe {
            assert_eq!(PI, cspice_sys::pi_c());
            assert_eq!(FRAC_PI_2, cspice_sys::halfpi_c());
            assert_eq!(TAU, cspice_sys::twopi_c());
            assert_eq!(180.0 / PI, cspice_sys::dpr_c());
            assert_eq!(PI / 180.0, cspice_sys::rpd_c());
            assert_eq!(f64::MIN, cspice_sys::dpmin_c());
            assert_eq!(f64::MAX, cspice_sys::dpmax_c());
            assert_eq!(SpiceInt::MIN, cspice_sys::intmin_c());
            assert_eq!(SpiceInt::MAX, cspice_sys::intmax_c());
        }
    }
}
