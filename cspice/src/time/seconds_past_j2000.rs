use super::system::TimeSystem;
use cspice_sys::SpiceDouble;
use std::fmt::{Display, Formatter};
use std::marker::PhantomData;

/// Seconds past noon on 1 January 2000 in system `S`.
///
/// For [UTC](super::system::Utc), each calendar day counts as 86,400 seconds.
/// A positive leap second shares its value with the first second of the next
/// day. Use [Et](super::Et) for elapsed time across leap seconds.
///
/// For GPS this uses the J2000 origin, not the GPS week epoch.
#[repr(transparent)]
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct SecondsPastJ2000<S: TimeSystem> {
    pub value: SpiceDouble,
    system: PhantomData<S>,
}

impl<S: TimeSystem> SecondsPastJ2000<S> {
    pub const fn new(value: SpiceDouble) -> Self {
        Self {
            value,
            system: PhantomData,
        }
    }
}

impl<S: TimeSystem> From<SpiceDouble> for SecondsPastJ2000<S> {
    fn from(value: SpiceDouble) -> Self {
        Self::new(value)
    }
}

impl<S: TimeSystem> From<SecondsPastJ2000<S>> for SpiceDouble {
    fn from(seconds: SecondsPastJ2000<S>) -> Self {
        seconds.value
    }
}

impl<S: TimeSystem> Display for SecondsPastJ2000<S> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {} s past J2000", S::name(), self.value)
    }
}
