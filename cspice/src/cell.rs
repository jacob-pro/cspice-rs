//! Functions for working with SPICE Cells.
use crate::error::get_last_error;
use cspice_sys::{
    _SpiceDataType_SPICE_DP, _SpiceDataType_SPICE_INT, copy_c, scard_c, SpiceBoolean, SpiceDouble,
    SpiceInt, SPICEFALSE, SPICETRUE, SPICE_CELL_CTRLSZ,
};
use std::slice;

/// The destination has insufficient capacity for the copy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("destination is too small to hold the source contents")]
pub struct DestinationTooSmall;

/// A Rust wrapper around a SpiceCell and its data.
pub struct Cell<T> {
    cell: cspice_sys::SpiceCell,
    _data: Vec<T>,
}

impl<T> Cell<T> {
    /// Access the internal CSPICE Cell structure.
    pub fn as_mut_cell(&mut self) -> *mut cspice_sys::SpiceCell {
        &mut self.cell
    }

    /// Borrow the current elements, excluding unused capacity.
    pub fn as_slice(&self) -> &[T] {
        // SAFETY: data points past the control area into the initialized, fixed
        // allocation owned by self. Cardinality bounds the active elements, and
        // mutation through Rust or CSPICE requires an exclusive borrow.
        // Borrow through CSPICE's pointer to avoid potentially invalidating it by indexing _data.
        unsafe { slice::from_raw_parts(self.cell.data.cast(), self.cardinality()) }
    }

    /// Return the maximum number of elements this cell can hold.
    pub fn capacity(&self) -> usize {
        self.cell.size as usize
    }

    /// Return the current number of elements in this cell.
    pub fn cardinality(&self) -> usize {
        self.cell.card as usize
    }

    /// Clear the cell without changing its capacity.
    ///
    /// # Safety
    ///
    /// The caller must hold a live [`crate::CSpice`] handle on this thread.
    pub unsafe fn clear(&mut self) {
        unsafe { scard_c(0, self.as_mut_cell()) };
        get_last_error().expect("zero is always a valid cell cardinality");
    }

    /// Copy the elements of this cell into `dest`, reusing its storage.
    ///
    /// See [copy_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/copy_c.html).
    ///
    /// # Errors
    ///
    /// Returns [`DestinationTooSmall`] without modifying `dest` if the copy would exceed its capacity.
    ///
    /// # Safety
    ///
    /// The caller must hold a live [`crate::CSpice`] handle on this thread.
    pub unsafe fn copy(&mut self, dest: &mut Self) -> Result<(), DestinationTooSmall> {
        // CSPICE can partially overwrite the destination before reporting overflow.
        if dest.capacity() < self.cardinality() {
            return Err(DestinationTooSmall);
        }
        unsafe { copy_c(self.as_mut_cell(), dest.as_mut_cell()) };
        get_last_error().expect("a same-type copy with sufficient capacity should succeed");
        Ok(())
    }
}

fn checked_size(size: usize) -> SpiceInt {
    assert!(
        size < SpiceInt::MAX as usize - SPICE_CELL_CTRLSZ as usize,
        "cell capacity too large"
    );
    size as SpiceInt
}

impl Cell<SpiceDouble> {
    /// Creates a SPICEDOUBLE_CELL
    ///
    /// See [Declaring and Initializing Cells](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/req/cells.html#Declaring%20and%20Initializing%20Cells)
    pub fn new_double(size: usize, values: &[SpiceDouble]) -> Self {
        let capacity = checked_size(size);
        let start = SPICE_CELL_CTRLSZ as usize;
        let mut data = vec![0.0; start + size];
        data[start..start + values.len()].copy_from_slice(values);
        let base = data.as_mut_ptr();
        let cell = cspice_sys::SpiceCell {
            dtype: _SpiceDataType_SPICE_DP,
            length: 0,
            size: capacity,
            card: values.len() as SpiceInt,
            isSet: values.is_empty() as SpiceBoolean,
            adjust: SPICEFALSE as SpiceBoolean,
            init: SPICEFALSE as SpiceBoolean,
            base: base.cast(),
            data: base.wrapping_add(start).cast(),
        };
        Self { cell, _data: data }
    }
}

impl Cell<SpiceInt> {
    /// Creates a SPICEINT_CELL
    ///
    /// See [Declaring and Initializing Cells](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/req/cells.html#Declaring%20and%20Initializing%20Cells)
    pub fn new_int(size: usize) -> Self {
        let capacity = checked_size(size);
        let mut data = vec![0; SPICE_CELL_CTRLSZ as usize + size];
        let base = data.as_mut_ptr();
        let cell = cspice_sys::SpiceCell {
            dtype: _SpiceDataType_SPICE_INT,
            length: 0,
            size: capacity,
            card: 0,
            isSet: SPICETRUE as SpiceBoolean,
            adjust: SPICEFALSE as SpiceBoolean,
            init: SPICEFALSE as SpiceBoolean,
            base: base.cast(),
            data: base.wrapping_add(SPICE_CELL_CTRLSZ as usize).cast(),
        };
        Self { cell, _data: data }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "cell capacity too large")]
    fn oversized_capacity_is_rejected_before_allocation() {
        Cell::new_int(SpiceInt::MAX as usize + 1);
    }

    #[test]
    fn zero_capacity_accessors() {
        assert!(Cell::new_int(0).as_slice().is_empty());
        assert!(Cell::new_double(0, &[]).as_slice().is_empty());
    }
}
