//! Functions for working with SPICE Cells.
use crate::error::get_last_error;
use crate::string::{CStrExt, TryIntoSpiceStr};
pub use crate::window::{Window, WindowSummary};
use crate::{Error, SpiceError};
use cspice_sys::{
    _SpiceDataType_SPICE_CHR, _SpiceDataType_SPICE_DP, _SpiceDataType_SPICE_INT, appndc_c,
    appndd_c, appndi_c, copy_c, scard_c, SpiceBoolean, SpiceChar, SpiceDouble, SpiceInt,
    SPICEFALSE, SPICETRUE, SPICE_CELL_CTRLSZ,
};
use std::ffi::c_void;
use std::marker::PhantomData;

/// A type that can be used in a SPICE Cell.
pub trait CellType {}

impl CellType for SpiceDouble {}
impl CellType for SpiceInt {}
impl CellType for SpiceChar {}

/// A Rust wrapper around a SpiceCell and its data.
pub struct Cell<T: CellType> {
    cell: cspice_sys::SpiceCell,
    #[allow(dead_code)]
    data: Vec<T>,
}
impl<T: CellType> Cell<T> {
    /// Access the internal CSPICE Cell structure.
    pub fn as_mut_cell(&mut self) -> *mut cspice_sys::SpiceCell {
        &mut self.cell
    }

    /// Return the maximum number of elements this cell can hold.
    pub fn capacity(&self) -> usize {
        self.cell.size as usize
    }

    /// Return the current number of elements in this cell.
    pub fn cardinality(&self) -> usize {
        self.cell.card as usize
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
    pub fn new_double(size: usize) -> Self {
        let capacity = checked_size(size);
        let mut data = vec![0.0; SPICE_CELL_CTRLSZ as usize + size];
        let cell = cspice_sys::SpiceCell {
            dtype: _SpiceDataType_SPICE_DP,
            length: 0,
            size: capacity,
            card: 0,
            isSet: SPICETRUE as SpiceBoolean,
            adjust: SPICEFALSE as SpiceBoolean,
            init: SPICEFALSE as SpiceBoolean,
            base: data.as_mut_ptr() as *mut c_void,
            data: data[SPICE_CELL_CTRLSZ as usize..].as_mut_ptr() as *mut c_void,
        };
        Self { cell, data }
    }
}

impl Cell<SpiceInt> {
    /// Creates a SPICEINT_CELL
    ///
    /// See [Declaring and Initializing Cells](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/req/cells.html#Declaring%20and%20Initializing%20Cells)
    pub fn new_int(size: usize) -> Self {
        let capacity = checked_size(size);
        let mut data = vec![0; SPICE_CELL_CTRLSZ as usize + size];
        let cell = cspice_sys::SpiceCell {
            dtype: _SpiceDataType_SPICE_INT,
            length: 0,
            size: capacity,
            card: 0,
            isSet: SPICETRUE as SpiceBoolean,
            adjust: SPICEFALSE as SpiceBoolean,
            init: SPICEFALSE as SpiceBoolean,
            base: data.as_mut_ptr() as *mut c_void,
            data: data[SPICE_CELL_CTRLSZ as usize..].as_mut_ptr() as *mut c_void,
        };
        Self { cell, data }
    }
}

impl Cell<SpiceChar> {
    /// Creates a SPICECHAR_CELL
    ///
    /// See [Character Cells](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/req/cells.html#Character%20Cells)
    pub fn new_char(size: usize, string_length: usize) -> Self {
        let capacity = checked_size(size);
        // Allow 1 byte for the nul terminator
        let length = string_length
            .checked_add(1)
            .expect("string length too long");
        let data_len = (SPICE_CELL_CTRLSZ as usize + size)
            .checked_mul(length)
            .filter(|&len| len <= SpiceInt::MAX as usize)
            .expect("character cell too large");
        let start_index = SPICE_CELL_CTRLSZ as usize * length;
        let mut data = vec![0; data_len];
        let cell = cspice_sys::SpiceCell {
            dtype: _SpiceDataType_SPICE_CHR,
            length: length as SpiceInt,
            size: capacity,
            card: 0,
            isSet: SPICETRUE as SpiceBoolean,
            adjust: SPICEFALSE as SpiceBoolean,
            init: SPICEFALSE as SpiceBoolean,
            base: data.as_mut_ptr() as *mut c_void,
            data: data[start_index..].as_mut_ptr() as *mut c_void,
        };
        Self { cell, data }
    }
}

/// Cell operations available through [`crate::CSpice::cells`].
pub struct CellOps(pub(crate) PhantomData<*mut ()>);

impl CellOps {
    /// Set the cardinality of a cell.
    ///
    /// See [scard_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/scard_c.html).
    pub fn set_cardinality<T: CellType>(
        &self,
        cell: &mut Cell<T>,
        cardinality: usize,
    ) -> Result<(), SpiceError> {
        // Let scard_c report INVALIDCARDINALITY for values outside the SpiceInt range.
        let cardinality = SpiceInt::try_from(cardinality).unwrap_or(-1);
        unsafe { scard_c(cardinality, cell.as_mut_cell()) };
        get_last_error()
    }

    /// Copy the contents of a SpiceCell of any data type to another cell of the same type.
    ///
    /// See [copy_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/copy_c.html).
    pub fn copy<T: CellType>(
        &self,
        cell: &mut Cell<T>,
        dest: &mut Cell<T>,
    ) -> Result<(), SpiceError> {
        unsafe { copy_c(cell.as_mut_cell(), dest.as_mut_cell()) };
        get_last_error()
    }

    /// Append an item to a double precision cell
    ///
    /// See [appndd_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/appndd_c.html)
    pub fn append_double(
        &self,
        cell: &mut Cell<SpiceDouble>,
        item: SpiceDouble,
    ) -> Result<(), SpiceError> {
        unsafe { appndd_c(item, cell.as_mut_cell()) };
        get_last_error()
    }

    /// Append an item to an integer cell
    ///
    /// See [appndi_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/appndi_c.html)
    pub fn append_int(&self, cell: &mut Cell<SpiceInt>, item: SpiceInt) -> Result<(), SpiceError> {
        unsafe { appndi_c(item, cell.as_mut_cell()) };
        get_last_error()
    }

    /// Append an item to a character cell
    ///
    /// See [appndc_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/appndc_c.html)
    pub fn append_char(
        &self,
        cell: &mut Cell<SpiceChar>,
        item: impl TryIntoSpiceStr,
    ) -> Result<(), Error> {
        unsafe { appndc_c(item.into_spice_str()?.as_spice_ptr(), cell.as_mut_cell()) };
        get_last_error().map_err(Error::Spice)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CSpice;

    #[test]
    #[should_panic(expected = "cell capacity too large")]
    fn oversized_capacity_is_rejected_before_allocation() {
        Cell::new_int(SpiceInt::MAX as usize + 1);
    }

    #[test]
    #[should_panic(expected = "character cell too large")]
    fn character_offsets_must_fit_spice_int() {
        Cell::new_char(65536, 65536);
    }

    #[cfg(target_pointer_width = "64")]
    #[test]
    fn oversized_cardinality_does_not_clear_cell() -> Result<(), Error> {
        let spice = CSpice::acquire();
        let mut cell = Cell::new_int(1);
        spice.cells().append_int(&mut cell, 42)?;

        let error = spice
            .cells()
            .set_cardinality(&mut cell, 1usize << SpiceInt::BITS)
            .unwrap_err();
        assert_eq!(error.short_message, "SPICE(INVALIDCARDINALITY)");
        assert_eq!(cell.cardinality(), 1);
        Ok(())
    }

    #[test]
    fn char_cell_operations() -> Result<(), Error> {
        let spice = CSpice::acquire();
        let mut empty = Cell::new_char(1, 0);
        spice.cells().append_char(&mut empty, "")?;
        assert_eq!(empty.cardinality(), 1);

        let mut cell = Cell::new_char(2, 8);
        let mut copy = Cell::new_char(2, 8);
        assert_eq!(cell.capacity(), 2);
        assert_eq!(cell.cardinality(), 0);

        spice.cells().append_char(&mut cell, "MERCURY1")?;
        spice.cells().append_char(&mut cell, "MERCURY2")?;
        assert_eq!(cell.cardinality(), 2);

        spice.cells().copy(&mut cell, &mut copy)?;
        spice.cells().set_cardinality(&mut cell, 0)?;
        assert_eq!(cell.cardinality(), 0);
        assert_eq!(copy.cardinality(), 2);
        assert!(copy
            .data
            .ends_with(&b"MERCURY1\0MERCURY2\0".map(|b| b as SpiceChar)));
        Ok(())
    }

    #[test]
    fn int_cell_operations() -> Result<(), Error> {
        let spice = CSpice::acquire();
        let mut cell = Cell::new_int(2);
        let mut copy = Cell::new_int(2);
        assert_eq!(cell.capacity(), 2);
        assert_eq!(cell.cardinality(), 0);

        spice.cells().append_int(&mut cell, -7)?;
        spice.cells().append_int(&mut cell, 12)?;
        assert_eq!(cell.cardinality(), 2);

        spice.cells().copy(&mut cell, &mut copy)?;
        spice.cells().set_cardinality(&mut cell, 0)?;
        assert_eq!(cell.cardinality(), 0);
        assert_eq!(copy.cardinality(), 2);
        assert!(copy.data.ends_with(&[-7, 12]));
        Ok(())
    }

    #[test]
    fn double_cell_operations() -> Result<(), Error> {
        let spice = CSpice::acquire();
        let mut cell = Cell::new_double(2);
        let mut copy = Cell::new_double(2);
        assert_eq!(cell.capacity(), 2);
        assert_eq!(cell.cardinality(), 0);

        spice.cells().append_double(&mut cell, -1.5)?;
        spice.cells().append_double(&mut cell, 2.25)?;
        assert_eq!(cell.cardinality(), 2);

        spice.cells().copy(&mut cell, &mut copy)?;
        spice.cells().set_cardinality(&mut cell, 0)?;
        assert_eq!(cell.cardinality(), 0);
        assert_eq!(copy.cardinality(), 2);
        assert!(copy.data.ends_with(&[-1.5, 2.25]));
        Ok(())
    }
}
