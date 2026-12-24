//! Integer sets for SPICE object, frame and surface IDs.
use crate::cell::Cell;
use crate::error::get_last_error;
use crate::SpiceError;
use cspice_sys::{elemi_c, SpiceBoolean, SpiceInt, SPICETRUE};
use std::marker::PhantomData;

/// A fixed-capacity collection of distinct integers in ascending order.
pub struct Set(Cell<SpiceInt>);

impl Set {
    /// Create an empty set with room for `capacity` distinct integers.
    pub fn new(capacity: usize) -> Self {
        Self(Cell::new_int(capacity))
    }

    /// Return the maximum number of elements this set can hold.
    pub fn capacity(&self) -> usize {
        self.0.capacity()
    }

    /// Return the current number of elements.
    pub fn cardinality(&self) -> usize {
        self.0.cardinality()
    }

    /// Return whether the set has no elements.
    pub fn is_empty(&self) -> bool {
        self.cardinality() == 0
    }

    /// Borrow the elements in ascending order.
    pub fn as_slice(&self) -> &[SpiceInt] {
        self.0.as_slice()
    }
}

/// Integer set operations available through [`crate::CSpice::sets`].
pub struct SetOps(pub(crate) PhantomData<*mut ()>);

impl SetOps {
    /// Return whether `item` is in the set.
    ///
    /// See [elemi_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/elemi_c.html).
    pub fn contains(&self, set: &mut Set, item: SpiceInt) -> bool {
        let found = unsafe { elemi_c(item, set.0.as_mut_cell()) };
        get_last_error().expect("expected a valid integer set");
        found == SPICETRUE as SpiceBoolean
    }

    /// Remove all elements without changing capacity.
    pub fn clear(&self, set: &mut Set) {
        // SAFETY: This operation is borrowed from the current thread’s CSpice handle.
        unsafe { set.0.clear() }
    }

    /// Replace the contents of `dest` with those of `source`, reusing its storage.
    ///
    /// # Panics
    ///
    /// Panics before modifying `dest` if it cannot hold all elements in `source`.
    #[track_caller]
    pub fn copy(&self, source: &mut Set, dest: &mut Set) -> Result<(), SpiceError> {
        // SAFETY: This operation is borrowed from the current thread’s CSpice handle.
        unsafe { source.0.copy(&mut dest.0) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CSpice;

    fn populated_set(_spice: &CSpice, ids: &[SpiceInt]) -> Result<Set, SpiceError> {
        let mut set = Set::new(ids.len());
        for &id in ids {
            unsafe { cspice_sys::insrti_c(id, set.0.as_mut_cell()) };
            get_last_error()?;
        }
        Ok(set)
    }

    #[test]
    fn read_set_contents() -> Result<(), SpiceError> {
        let spice = CSpice::acquire();
        let mut set = populated_set(&spice, &[399, -82, 301, 301])?;
        assert_eq!(set.cardinality(), 3);
        assert!(spice.sets().contains(&mut set, 301));
        assert!(!spice.sets().contains(&mut set, 499));
        assert_eq!(set.as_slice(), &[-82, 301, 399]);
        Ok(())
    }

    #[test]
    fn copy_and_clear_preserve_capacity() -> Result<(), SpiceError> {
        let spice = CSpice::acquire();
        let mut source = populated_set(&spice, &[1, 2])?;
        let mut dest = populated_set(&spice, &[3])?;
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            spice.sets().copy(&mut source, &mut dest)
        }));
        assert!(result.is_err());
        assert_eq!(dest.as_slice(), &[3]);

        spice.sets().copy(&mut dest, &mut source)?;
        spice.sets().clear(&mut dest);
        assert!(dest.is_empty());
        assert!(!spice.sets().contains(&mut dest, 3));
        assert_eq!(source.capacity(), 2);
        assert_eq!(dest.capacity(), 1);
        assert_eq!(source.as_slice(), &[3]);
        Ok(())
    }
}
