//! The time systems supported by SPICE.
use std::borrow::Cow;

mod sealed {
    pub trait Sealed {}
    impl Sealed for super::Tdt {}
    impl Sealed for super::Tdb {}
    impl Sealed for super::Utc {}
}

/// See [SPICE Time Subsystem](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/req/time.html).
pub trait System: Default + sealed::Sealed {
    fn system_name() -> &'static str;
    fn meta_marker(&self) -> Cow<'static, str>;
}

/// Terrestrial Dynamical Time (TDT).
///
/// Note: TDT and TT represent the same time system
#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
pub struct Tdt;

/// Barycentric Dynamical Time (TDB).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
pub struct Tdb;

/// An offset that cannot be represented by a CSPICE UTC time marker.
#[derive(Copy, Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum UtcError {
    #[error("CSPICE UTC offsets must be between -12:59 and +12:59")]
    OutOfRange,
    #[error("UTC offset minutes must be between 0 and 59")]
    InvalidMinutes,
}

/// Coordinated Universal Time with a fixed offset from −12:59 through +12:59.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
pub struct Utc {
    negative: bool,
    hours: u8,
    minutes: u8,
}

impl System for Tdt {
    fn system_name() -> &'static str {
        "TDT"
    }

    fn meta_marker(&self) -> Cow<'static, str> {
        "TDT".into()
    }
}

impl System for Tdb {
    fn system_name() -> &'static str {
        "TDB"
    }

    fn meta_marker(&self) -> Cow<'static, str> {
        "TDB".into()
    }
}

impl System for Utc {
    fn system_name() -> &'static str {
        "UTC"
    }

    fn meta_marker(&self) -> Cow<'static, str> {
        let sign = if self.negative { '-' } else { '+' };
        format!("UTC{sign}{}:{}", self.hours, self.minutes).into()
    }
}

impl Utc {
    /// Construct a UTC+hours:minutes offset.
    pub fn positive(hours: u8, minutes: u8) -> Result<Self, UtcError> {
        Self::from_parts(false, hours, minutes)
    }

    /// Construct a UTC-hours:minutes offset
    pub fn negative(hours: u8, minutes: u8) -> Result<Self, UtcError> {
        Self::from_parts(true, hours, minutes)
    }

    fn from_parts(negative: bool, hours: u8, minutes: u8) -> Result<Self, UtcError> {
        if hours > 12 {
            return Err(UtcError::OutOfRange);
        }
        if minutes >= 60 {
            return Err(UtcError::InvalidMinutes);
        }
        Ok(Self {
            negative,
            hours,
            minutes,
        })
    }

    pub fn is_negative(&self) -> bool {
        self.negative
    }

    /// Unsigned hour component of the offset.
    pub fn zone_hours(&self) -> u8 {
        self.hours
    }

    /// Unsigned minute component of the offset.
    pub fn zone_minutes(&self) -> u8 {
        self.minutes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utc_offset_boundaries() {
        for constructor in [Utc::positive, Utc::negative] {
            let utc = constructor(12, 59).unwrap();
            assert_eq!(utc.zone_hours(), 12);
            assert_eq!(utc.zone_minutes(), 59);
            assert_eq!(constructor(13, 0), Err(UtcError::OutOfRange));
            assert_eq!(constructor(0, 60), Err(UtcError::InvalidMinutes));
        }
    }

    #[test]
    fn utc_preserves_offset_sign() {
        let negative = Utc::negative(0, 30).unwrap();
        assert!(negative.is_negative());
        assert_eq!(negative.meta_marker(), "UTC-0:30");
        assert_eq!(Utc::positive(0, 30).unwrap().meta_marker(), "UTC+0:30");
        assert_eq!(Utc::positive(0, 0), Ok(Utc::default()));
    }
}
