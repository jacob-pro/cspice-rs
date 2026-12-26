//! The time systems supported by SPICE.
use std::borrow::Cow;
use std::ffi::CStr;

mod sealed {
    pub trait Sealed {}
    impl Sealed for super::Tdt {}
    impl Sealed for super::Tdb {}
    impl Sealed for super::Utc {}
    impl Sealed for super::Tai {}
    impl Sealed for super::Gps {}
}

/// A built-in [SPICE time system](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/req/time.html).
pub trait TimeSystem: Copy + Default + sealed::Sealed {
    /// SPICE time system identifier.
    const NAME: &'static CStr;

    /// The SPICE system label as a Rust string.
    fn name() -> &'static str {
        Self::NAME.to_str().unwrap()
    }
}

/// A time system supported by SPICE's time string parsing and formatting routines.
pub trait FormattableTimeSystem: TimeSystem {
    /// The TIMOUT marker without the leading `::`, including any UTC offset.
    fn meta_marker(&self) -> Cow<'static, str>;
}

/// A time system supported by SPICE's uniform time conversion routines.
pub trait UniformTimeSystem: TimeSystem {}

/// An input system for [super::TimeOps::delta_et]. This trait is sealed.
pub trait DeltaEtTimeSystem: TimeSystem {
    /// Epoch type accepted by DELTET.
    const EPOCH_TYPE: &'static CStr;
}

/// Terrestrial Dynamical Time (TDT), also known as Terrestrial Time (TT).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
pub struct Tdt;

/// International Atomic Time (TAI).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
pub struct Tai;

/// Global Positioning System time (GPS).
#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
pub struct Gps;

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

impl TimeSystem for Tdt {
    const NAME: &'static CStr = c"TDT";
}

impl TimeSystem for Tdb {
    const NAME: &'static CStr = c"TDB";
}

impl TimeSystem for Tai {
    const NAME: &'static CStr = c"TAI";
}

impl TimeSystem for Gps {
    const NAME: &'static CStr = c"GPS";
}

impl TimeSystem for Utc {
    const NAME: &'static CStr = c"UTC";
}

impl DeltaEtTimeSystem for Tdb {
    const EPOCH_TYPE: &'static CStr = c"ET";
}

impl DeltaEtTimeSystem for Utc {
    const EPOCH_TYPE: &'static CStr = c"UTC";
}

impl UniformTimeSystem for Tdt {}
impl UniformTimeSystem for Tdb {}
impl UniformTimeSystem for Tai {}
impl UniformTimeSystem for Gps {}

impl FormattableTimeSystem for Tdt {
    fn meta_marker(&self) -> Cow<'static, str> {
        Self::name().into()
    }
}

impl FormattableTimeSystem for Tdb {
    fn meta_marker(&self) -> Cow<'static, str> {
        Self::name().into()
    }
}

impl FormattableTimeSystem for Utc {
    fn meta_marker(&self) -> Cow<'static, str> {
        let sign = if self.negative { '-' } else { '+' };
        format!("{}{sign}{}:{}", Self::name(), self.hours, self.minutes).into()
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
    use static_assertions::assert_not_impl_any;

    assert_not_impl_any!(Utc: UniformTimeSystem);
    assert_not_impl_any!(Tdt: DeltaEtTimeSystem);
    assert_not_impl_any!(Tai: DeltaEtTimeSystem);
    assert_not_impl_any!(Gps: DeltaEtTimeSystem);
    assert_not_impl_any!(Tai: FormattableTimeSystem);
    assert_not_impl_any!(Gps: FormattableTimeSystem);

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
