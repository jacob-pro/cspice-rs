use super::system::{TimeSystem, UniformTimeSystem};
use cspice_sys::SpiceDouble;
use std::cmp::Ordering;
use std::fmt::{Display, Formatter};
use std::marker::PhantomData;
use std::ops::{Add, AddAssign, Sub, SubAssign};

/// Seconds past noon on 1 January 2000 in system `S`.
///
/// Epochs in the same system can be compared. For [uniform systems](UniformTimeSystem),
/// add or subtract seconds to shift an epoch, or subtract two epochs to get
/// their signed difference in seconds.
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

impl<S: TimeSystem + PartialEq> PartialOrd for SecondsPastJ2000<S> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        self.value.partial_cmp(&other.value)
    }
}

impl<S: UniformTimeSystem> Add<SpiceDouble> for SecondsPastJ2000<S> {
    type Output = Self;

    fn add(self, seconds: SpiceDouble) -> Self {
        Self::new(self.value + seconds)
    }
}

impl<S: UniformTimeSystem> Sub<SpiceDouble> for SecondsPastJ2000<S> {
    type Output = Self;

    fn sub(self, seconds: SpiceDouble) -> Self {
        Self::new(self.value - seconds)
    }
}

impl<S: UniformTimeSystem> Sub for SecondsPastJ2000<S> {
    type Output = SpiceDouble;

    fn sub(self, other: Self) -> SpiceDouble {
        self.value - other.value
    }
}

impl<S: UniformTimeSystem> AddAssign<SpiceDouble> for SecondsPastJ2000<S> {
    fn add_assign(&mut self, seconds: SpiceDouble) {
        self.value += seconds;
    }
}

impl<S: UniformTimeSystem> SubAssign<SpiceDouble> for SecondsPastJ2000<S> {
    fn sub_assign(&mut self, seconds: SpiceDouble) {
        self.value -= seconds;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::time::system::{Gps, Tai, Tdb, Tdt, Utc};
    use crate::time::Et;
    use googletest::prelude::*;
    use static_assertions::assert_not_impl_any;

    assert_not_impl_any!(Et: Add<Et>, Sub<SecondsPastJ2000<Tai>>, PartialOrd<SecondsPastJ2000<Tai>>);
    assert_not_impl_any!(SecondsPastJ2000<Utc>:
        Add<f64>, Sub<f64>, Sub<SecondsPastJ2000<Utc>>, AddAssign<f64>, SubAssign<f64>
    );

    #[test]
    fn utc_ordering() {
        assert!(SecondsPastJ2000::<Utc>::new(-0.5) < SecondsPastJ2000::new(0.0));
    }

    #[test]
    fn uniform_arithmetic_and_ordering() {
        check_arithmetic::<Tdb>();
        check_arithmetic::<Tdt>();
        check_arithmetic::<Tai>();
        check_arithmetic::<Gps>();
    }

    fn check_arithmetic<S: UniformTimeSystem + PartialEq + std::fmt::Debug>() {
        let start = SecondsPastJ2000::<S>::new(-0.5);
        let mut end = start + 1.25;
        assert!(end > start);
        assert_eq!(end - 1.25, start);
        assert_that!(start - end, eq(-1.25));

        end += 2.0;
        end -= 0.25;
        assert_that!(end - start, eq(3.0));
    }
}
