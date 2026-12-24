//! Operations on SPICE windows.
use crate::cell::{Cell, CellOps};
use crate::error::get_last_error;
use crate::string::CStrExt;
use crate::SpiceError;
use cspice_sys::{
    wncard_c, wncomd_c, wncond_c, wndifd_c, wnelmd_c, wnexpd_c, wnextd_c, wnfetd_c, wnfild_c,
    wnfltd_c, wnincd_c, wninsd_c, wnintd_c, wnreld_c, wnsumd_c, wnunid_c, wnvald_c, SpiceBoolean,
    SpiceChar, SpiceDouble, SpiceInt, SPICETRUE,
};

/// Relation to test between two windows with [WindowOps::compare].
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum ComparisonOperator {
    EQ,
    NE,
    LEQ,
    LT,
    GEQ,
    GT,
}

impl ComparisonOperator {
    pub(crate) unsafe fn as_spice_char(&self) -> *mut SpiceChar {
        match &self {
            ComparisonOperator::EQ => c"=",
            ComparisonOperator::NE => c"<>",
            ComparisonOperator::LEQ => c"<=",
            ComparisonOperator::LT => c"<",
            ComparisonOperator::GEQ => c">=",
            ComparisonOperator::GT => c">",
        }
        .as_spice_ptr()
    }
}

/// Which endpoint to extract from each interval in a window.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Endpoint {
    Left,
    Right,
}

impl Endpoint {
    pub fn as_spice_char(&self) -> SpiceChar {
        (match &self {
            Endpoint::Left => 'L',
            Endpoint::Right => 'R',
        }) as SpiceChar
    }
}

/// Summary of a double precision window.
///
/// Returned from [WindowOps::summarize()]
#[derive(Debug, Clone, PartialEq)]
pub struct WindowSummary {
    pub total_measure_of_intervals: SpiceDouble,
    pub average_measure: SpiceDouble,
    pub standard_deviation: SpiceDouble,
    pub shortest_interval_index: usize,
    pub longest_interval_index: usize,
}

/// A collection of disjoint intervals. Use [WindowOps::validate] to turn
/// a double cell containing endpoint pairs into a window.
pub struct Window(Cell<SpiceDouble>);

impl Window {
    /// Create an empty window with space for `capacity` intervals.
    pub fn new(capacity: usize) -> Self {
        let endpoints = capacity.checked_mul(2).expect("window capacity too large");
        Self(Cell::new_double(endpoints))
    }

    /// Return the maximum number of intervals this window can hold.
    pub fn capacity(&self) -> usize {
        self.0.capacity() / 2
    }

    pub(crate) fn as_mut_cell(&mut self) -> *mut cspice_sys::SpiceCell {
        self.0.as_mut_cell()
    }
}

/// Window operations available through [`crate::CSpice::windows`].
pub struct WindowOps(pub(crate) CellOps);

impl WindowOps {
    /// Remove all intervals without changing the window's capacity.
    pub fn clear(&self, window: &mut Window) -> Result<(), SpiceError> {
        self.0.set_cardinality(&mut window.0, 0)
    }

    /// Replace the intervals in `dest` with those in `source`, reusing its storage.
    pub fn copy(&self, source: &mut Window, dest: &mut Window) -> Result<(), SpiceError> {
        if let Err(error) = self.0.copy(&mut source.0, &mut dest.0) {
            // CSPICE may have copied a partial interval before reporting overflow.
            self.clear(dest)?;
            return Err(error);
        }
        Ok(())
    }

    /// Return the cardinality (number of intervals) of a double precision window.
    ///
    /// See [wncard_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/wncard_c.html).
    pub fn cardinality(&self, window: &mut Window) -> Result<SpiceInt, SpiceError> {
        let out = unsafe { wncard_c(window.as_mut_cell()) };
        get_last_error()?;
        Ok(out)
    }

    /// Determine the complement of a double precision window with respect to a specified interval.
    ///
    /// See [wncomd_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/wncomd_c.html).
    pub fn complement(
        &self,
        window: &mut Window,
        left: SpiceDouble,
        right: SpiceDouble,
        output: &mut Window,
    ) -> Result<(), SpiceError> {
        unsafe { wncomd_c(left, right, window.as_mut_cell(), output.as_mut_cell()) };
        get_last_error()
    }

    /// Contract each of the intervals of a double precision window.
    ///
    /// See [wncond_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/wncond_c.html).
    pub fn contract(
        &self,
        window: &mut Window,
        left: SpiceDouble,
        right: SpiceDouble,
    ) -> Result<(), SpiceError> {
        unsafe { wncond_c(left, right, window.as_mut_cell()) };
        get_last_error()
    }

    /// Place the difference of two double precision windows into a third window.
    ///
    /// See [wndifd_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/wndifd_c.html).
    pub fn difference(
        &self,
        window: &mut Window,
        other: &mut Window,
        output: &mut Window,
    ) -> Result<(), SpiceError> {
        unsafe {
            wndifd_c(
                window.as_mut_cell(),
                other.as_mut_cell(),
                output.as_mut_cell(),
            );
        };
        get_last_error()
    }

    /// Determine whether a point is an element of a double precision window
    ///
    /// See [wnelmd_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/wnelmd_c.html).
    pub fn contains_element(
        &self,
        window: &mut Window,
        point: SpiceDouble,
    ) -> Result<bool, SpiceError> {
        let out = unsafe { wnelmd_c(point, window.as_mut_cell()) };
        get_last_error()?;
        Ok(out == SPICETRUE as SpiceBoolean)
    }

    /// Expand each of the intervals of a double precision window
    ///
    /// See [wnexpd_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/wnexpd_c.html).
    pub fn expand(
        &self,
        window: &mut Window,
        left: SpiceDouble,
        right: SpiceDouble,
    ) -> Result<(), SpiceError> {
        unsafe { wnexpd_c(left, right, window.as_mut_cell()) };
        get_last_error()
    }

    /// Extract the left or right endpoints from a double precision window.
    ///
    /// See [wnextd_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/wnextd_c.html).
    pub fn extract(&self, window: &mut Window, endpoint: Endpoint) -> Result<(), SpiceError> {
        unsafe { wnextd_c(endpoint.as_spice_char(), window.as_mut_cell()) };
        get_last_error()
    }

    /// Fetch a particular interval from a double precision window.
    ///
    /// See [wnfetd_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/wnfetd_c.html).
    pub fn interval(
        &self,
        window: &mut Window,
        n: usize,
    ) -> Result<(SpiceDouble, SpiceDouble), SpiceError> {
        let (mut left, mut right) = (0.0, 0.0);
        unsafe {
            wnfetd_c(window.as_mut_cell(), n as SpiceInt, &mut left, &mut right);
        };
        get_last_error()?;
        Ok((left, right))
    }

    /// Fill small gaps between adjacent intervals of a double precision window.
    ///
    /// See [wnfild_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/wnfild_c.html).
    pub fn fill(&self, window: &mut Window, small_gap: SpiceDouble) -> Result<(), SpiceError> {
        unsafe { wnfild_c(small_gap, window.as_mut_cell()) };
        get_last_error()
    }

    /// Filter (remove) small intervals from a double precision window.
    ///
    /// See [wnfltd_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/wnfltd_c.html).
    pub fn filter(
        &self,
        window: &mut Window,
        small_interval: SpiceDouble,
    ) -> Result<(), SpiceError> {
        unsafe {
            wnfltd_c(small_interval, window.as_mut_cell());
        };
        get_last_error()
    }

    /// Determine whether an interval is included in a double precision window.
    ///
    /// See [wnincd_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/wnincd_c.html).
    pub fn contains_interval(
        &self,
        window: &mut Window,
        left: SpiceDouble,
        right: SpiceDouble,
    ) -> Result<bool, SpiceError> {
        let out = unsafe { wnincd_c(left, right, window.as_mut_cell()) };
        get_last_error()?;
        Ok(out == SPICETRUE as SpiceBoolean)
    }

    /// Insert an interval into a double precision window.
    ///
    /// See [wninsd_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/wninsd_c.html).
    pub fn insert_interval(
        &self,
        window: &mut Window,
        left: SpiceDouble,
        right: SpiceDouble,
    ) -> Result<(), SpiceError> {
        unsafe { wninsd_c(left, right, window.as_mut_cell()) };
        get_last_error()
    }

    /// Place the intersection of two double precision windows into a third window.
    ///
    /// See [wnintd_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/wnintd_c.html).
    pub fn intersect(
        &self,
        window: &mut Window,
        other: &mut Window,
        output: &mut Window,
    ) -> Result<(), SpiceError> {
        unsafe {
            wnintd_c(
                window.as_mut_cell(),
                other.as_mut_cell(),
                output.as_mut_cell(),
            )
        };
        get_last_error()
    }

    /// Compare two double precision windows.
    ///
    /// See [wnreld_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/wnreld_c.html).
    pub fn compare(
        &self,
        window: &mut Window,
        comparison_op: ComparisonOperator,
        other: &mut Window,
    ) -> Result<bool, SpiceError> {
        let out = unsafe {
            wnreld_c(
                window.as_mut_cell(),
                comparison_op.as_spice_char(),
                other.as_mut_cell(),
            )
        };
        get_last_error()?;
        Ok(out == SPICETRUE as SpiceBoolean)
    }

    /// Summarize the contents of a double precision window.
    ///
    /// See [wnsumd_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/wnsumd_c.html).
    pub fn summarize(&self, window: &mut Window) -> Result<WindowSummary, SpiceError> {
        let (mut meas, mut avg, mut stddev) = (0.0, 0.0, 0.0);
        let (mut idxsml, mut idxlon) = (0, 0);
        unsafe {
            wnsumd_c(
                window.as_mut_cell(),
                &mut meas,
                &mut avg,
                &mut stddev,
                &mut idxsml,
                &mut idxlon,
            )
        };
        get_last_error()?;
        Ok(WindowSummary {
            total_measure_of_intervals: meas,
            average_measure: avg,
            standard_deviation: stddev,
            shortest_interval_index: idxsml as usize,
            longest_interval_index: idxlon as usize,
        })
    }

    /// Place the union of two double precision windows into a third window.
    ///
    /// See [wnunid_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/wnunid_c.html).
    pub fn union(
        &self,
        window: &mut Window,
        other: &mut Window,
        output: &mut Window,
    ) -> Result<(), SpiceError> {
        unsafe {
            wnunid_c(
                window.as_mut_cell(),
                other.as_mut_cell(),
                output.as_mut_cell(),
            )
        };
        get_last_error()
    }

    /// Consume a double cell of consecutive endpoint pairs, sorting intervals
    /// and merging overlaps. An unmatched endpoint or reversed pair is an error.
    ///
    /// See [wnvald_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/wnvald_c.html).
    pub fn validate(&self, mut cell: Cell<SpiceDouble>) -> Result<Window, SpiceError> {
        let raw = cell.as_mut_cell();
        unsafe { wnvald_c((*raw).size, (*raw).card, raw) };
        get_last_error()?;
        Ok(Window(cell))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CSpice;

    #[test]
    fn validate_rejects_unpaired_endpoints() -> Result<(), SpiceError> {
        let spice = CSpice::acquire();
        let mut cell = Cell::new_double(2);
        spice.cells().append_double(&mut cell, 1.0)?;
        assert!(spice.windows().validate(cell).is_err());
        Ok(())
    }

    #[test]
    fn validate_merges_intervals_and_retains_capacity() -> Result<(), SpiceError> {
        let spice = CSpice::acquire();
        let mut cell = Cell::new_double(6);
        for endpoint in [2.0, 4.0, 1.0, 3.0] {
            spice.cells().append_double(&mut cell, endpoint)?;
        }
        let mut window = spice.windows().validate(cell)?;
        assert_eq!(window.capacity(), 3);
        assert_eq!(spice.windows().interval(&mut window, 0)?, (1.0, 4.0));
        spice.windows().insert_interval(&mut window, 5.0, 6.0)?;
        spice.windows().insert_interval(&mut window, 7.0, 8.0)?;
        assert_eq!(spice.windows().cardinality(&mut window)?, 3);
        Ok(())
    }

    #[test]
    fn copy_and_clear_reuse_storage() -> Result<(), SpiceError> {
        let spice = CSpice::acquire();
        let mut source = Window::new(1);
        let mut dest = Window::new(2);
        spice.windows().insert_interval(&mut source, 1.0, 2.0)?;
        spice.windows().insert_interval(&mut dest, 3.0, 4.0)?;
        spice.windows().copy(&mut source, &mut dest)?;
        spice.windows().clear(&mut source)?;
        assert_eq!(source.capacity(), 1);
        assert_eq!(spice.windows().cardinality(&mut source)?, 0);
        assert_eq!(dest.capacity(), 2);
        assert_eq!(spice.windows().cardinality(&mut dest)?, 1);
        assert_eq!(spice.windows().interval(&mut dest, 0)?, (1.0, 2.0));
        Ok(())
    }

    #[test]
    fn failed_copy_leaves_destination_empty_and_reusable() -> Result<(), SpiceError> {
        let spice = CSpice::acquire();
        let mut source = Window::new(2);
        spice.windows().insert_interval(&mut source, 1.0, 2.0)?;
        spice.windows().insert_interval(&mut source, 3.0, 4.0)?;
        let mut dest = spice.windows().validate(Cell::new_double(3))?;
        assert_eq!(dest.capacity(), 1);
        assert!(spice.windows().copy(&mut source, &mut dest).is_err());
        assert_eq!(spice.windows().cardinality(&mut dest)?, 0);
        spice.windows().insert_interval(&mut dest, 5.0, 6.0)?;
        assert_eq!(spice.windows().interval(&mut dest, 0)?, (5.0, 6.0));
        Ok(())
    }

    #[test]
    fn window_operations() -> Result<(), SpiceError> {
        let spice = CSpice::acquire();
        let mut window = Window::new(4);
        spice.windows().insert_interval(&mut window, 1.0, 2.0)?;
        assert_eq!(spice.windows().cardinality(&mut window)?, 1);
        assert_eq!(spice.windows().interval(&mut window, 0)?, (1.0, 2.0));
        Ok(())
    }
}
