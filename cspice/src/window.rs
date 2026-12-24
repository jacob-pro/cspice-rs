//! Operations on SPICE windows.
//!
//! If a CSPICE operation returns an error, the contents of its output window
//! are unspecified. Use [`WindowOps::clear`] before reusing that window.
use crate::cell::Cell;
use crate::error::get_last_error;
use crate::string::CStrExt;
use crate::SpiceError;
use cspice_sys::{
    wncomd_c, wncond_c, wndifd_c, wnelmd_c, wnexpd_c, wnextd_c, wnfild_c, wnfltd_c, wnincd_c,
    wninsd_c, wnintd_c, wnreld_c, wnsumd_c, wnunid_c, wnvald_c, SpiceBoolean, SpiceChar,
    SpiceDouble, SPICETRUE,
};
use std::marker::PhantomData;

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
    /// Zero-based index of the first shortest interval, or `None` for an empty window.
    pub shortest_interval_index: Option<usize>,
    /// Zero-based index of the first longest interval, or `None` for an empty window.
    pub longest_interval_index: Option<usize>,
}

/// A closed interval represented as `[start, end]`, including both endpoints.
pub type Interval = [SpiceDouble; 2];

/// A collection of disjoint closed intervals. Use [WindowOps::from_interval]
/// or [WindowOps::from_intervals] to create a populated window.
pub struct Window(Cell<SpiceDouble>);

impl Window {
    /// Create an empty window with space for `capacity` intervals.
    pub fn new(capacity: usize) -> Self {
        let endpoints = capacity.checked_mul(2).expect("window capacity too large");
        Self(Cell::new_double(endpoints, &[]))
    }

    /// Return the maximum number of intervals this window can hold.
    pub fn capacity(&self) -> usize {
        self.0.capacity() / 2
    }

    /// Return the number of intervals in the window.
    pub fn cardinality(&self) -> usize {
        self.0.cardinality() / 2
    }

    /// Return whether the window contains no intervals.
    pub fn is_empty(&self) -> bool {
        self.cardinality() == 0
    }

    /// Borrow the intervals as sorted `[left, right]` pairs.
    pub fn as_slice(&self) -> &[Interval] {
        self.0.as_slice().as_chunks::<2>().0
    }

    /// Return the interval at a zero-based index, or `None` if out of bounds.
    pub fn get(&self, index: usize) -> Option<Interval> {
        self.as_slice().get(index).copied()
    }

    /// Iterate over the intervals in ascending order.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = Interval> + '_ {
        self.as_slice().iter().copied()
    }

    pub(crate) fn as_mut_cell(&mut self) -> *mut cspice_sys::SpiceCell {
        self.0.as_mut_cell()
    }
}

/// Window operations available through [`crate::CSpice::windows`].
pub struct WindowOps(pub(crate) PhantomData<*mut ()>);

impl WindowOps {
    /// Remove all intervals without changing the window's capacity.
    pub fn clear(&self, window: &mut Window) {
        // SAFETY: This operation is borrowed from the current thread’s CSpice handle.
        unsafe { window.0.clear() }
    }

    /// Replace the intervals in `dest` with those in `source`, reusing its storage.
    ///
    /// # Panics
    ///
    /// Panics before modifying `dest` if it cannot hold all intervals in `source`.
    #[track_caller]
    pub fn copy(&self, source: &mut Window, dest: &mut Window) -> Result<(), SpiceError> {
        // SAFETY: This operation is borrowed from the current thread’s CSpice handle.
        unsafe { source.0.copy(&mut dest.0) }
    }

    /// Determine the complement of a double precision window with respect to a specified interval.
    ///
    /// See [wncomd_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/wncomd_c.html).
    pub fn complement(
        &self,
        window: &mut Window,
        interval: Interval,
        output: &mut Window,
    ) -> Result<(), SpiceError> {
        let [left, right] = interval;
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
        interval: Interval,
    ) -> Result<bool, SpiceError> {
        let [left, right] = interval;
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
        interval: Interval,
    ) -> Result<(), SpiceError> {
        let [left, right] = interval;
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
        // CSPICE returns left endpoint offsets, or -1 for an empty window.
        let interval_index = |offset| usize::try_from(offset).ok().map(|i| i / 2);
        Ok(WindowSummary {
            total_measure_of_intervals: meas,
            average_measure: avg,
            standard_deviation: stddev,
            shortest_interval_index: interval_index(idxsml),
            longest_interval_index: interval_index(idxlon),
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

    /// Create a window containing the closed interval `[left, right]`.
    /// Equal endpoints represent a single instant. Reversed endpoints return an error.
    pub fn from_interval(&self, interval: Interval) -> Result<Window, SpiceError> {
        self.from_intervals(&[interval])
    }

    /// Create a window from `[left, right]` pairs in any order.
    /// Overlapping or touching intervals merge. The capacity remains the number
    /// of input pairs. Reversed endpoints return an error.
    ///
    /// ```
    /// # fn main() -> Result<(), cspice::SpiceError> {
    /// let spice = cspice::CSpice::acquire();
    /// let window = spice.windows().from_intervals(&[[2.0, 4.0], [1.0, 3.0]])?;
    /// assert_eq!(window.as_slice(), &[[1.0, 4.0]]);
    /// # Ok(())
    /// # }
    /// ```
    ///
    /// See [wnvald_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/wnvald_c.html).
    pub fn from_intervals(&self, intervals: &[Interval]) -> Result<Window, SpiceError> {
        let endpoints = intervals.as_flattened();
        let mut cell = Cell::new_double(endpoints.len(), endpoints);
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
    fn summary_uses_interval_indices() -> Result<(), SpiceError> {
        let spice = CSpice::acquire();
        let mut window = spice
            .windows()
            .from_intervals(&[[0.0, 2.0], [3.0, 4.0], [5.0, 8.0]])?;
        let summary = spice.windows().summarize(&mut window)?;
        assert_eq!(summary.shortest_interval_index, Some(1));
        assert_eq!(summary.longest_interval_index, Some(2));
        Ok(())
    }

    #[test]
    fn empty_window_summary_has_no_indices() -> Result<(), SpiceError> {
        let spice = CSpice::acquire();
        let summary = spice.windows().summarize(&mut Window::new(0))?;
        assert_eq!(summary.shortest_interval_index, None);
        assert_eq!(summary.longest_interval_index, None);
        Ok(())
    }

    #[test]
    fn from_interval_accepts_singletons_and_rejects_reversed_endpoints() -> Result<(), SpiceError> {
        let spice = CSpice::acquire();
        let window = spice.windows().from_interval([1.0, 1.0])?;
        assert_eq!(window.capacity(), 1);
        assert_eq!(window.get(0), Some([1.0, 1.0]));
        assert!(spice.windows().from_interval([2.0, 1.0]).is_err());
        Ok(())
    }

    #[test]
    fn from_intervals_accepts_empty_input() -> Result<(), SpiceError> {
        let spice = CSpice::acquire();
        let window = spice.windows().from_intervals(&[])?;
        assert_eq!(window.capacity(), 0);
        assert!(window.is_empty());
        assert_eq!(window.get(0), None);
        assert_eq!(window.iter().len(), 0);
        Ok(())
    }

    #[test]
    fn from_intervals_sorts_and_merges_touching_intervals() -> Result<(), SpiceError> {
        let spice = CSpice::acquire();
        let window = spice
            .windows()
            .from_intervals(&[[5.0, 6.0], [2.0, 4.0], [1.0, 2.0]])?;
        assert!(!window.is_empty());
        assert_eq!(window.cardinality(), 2);
        assert_eq!(window.as_slice(), &[[1.0, 4.0], [5.0, 6.0]]);
        assert_eq!(window.get(1), Some([5.0, 6.0]));
        assert_eq!(window.get(2), None);
        assert_eq!(window.iter().len(), 2);
        assert!(window.iter().eq([[1.0, 4.0], [5.0, 6.0]]));
        Ok(())
    }

    #[test]
    fn from_intervals_merges_overlaps_and_retains_capacity() -> Result<(), SpiceError> {
        let spice = CSpice::acquire();
        let mut window = spice
            .windows()
            .from_intervals(&[[2.0, 4.0], [1.0, 3.0], [2.0, 3.0]])?;
        assert_eq!(window.capacity(), 3);
        assert_eq!(window.get(0), Some([1.0, 4.0]));
        spice.windows().insert_interval(&mut window, [5.0, 6.0])?;
        spice.windows().insert_interval(&mut window, [7.0, 8.0])?;
        assert_eq!(window.cardinality(), 3);
        Ok(())
    }

    #[test]
    fn copy_and_clear_reuse_storage() -> Result<(), SpiceError> {
        let spice = CSpice::acquire();
        let mut source = spice.windows().from_interval([1.0, 2.0])?;
        let mut dest = Window::new(2);
        spice.windows().insert_interval(&mut dest, [3.0, 4.0])?;
        spice.windows().copy(&mut source, &mut dest)?;
        spice.windows().clear(&mut source);
        assert_eq!(source.capacity(), 1);
        assert!(source.as_slice().is_empty());
        assert_eq!(dest.capacity(), 2);
        assert_eq!(dest.cardinality(), 1);
        assert_eq!(dest.get(0), Some([1.0, 2.0]));
        Ok(())
    }

    #[test]
    fn undersized_copy_panics_without_modifying_destination() -> Result<(), SpiceError> {
        let spice = CSpice::acquire();
        let mut source = Window::new(2);
        spice.windows().insert_interval(&mut source, [1.0, 2.0])?;
        spice.windows().insert_interval(&mut source, [3.0, 4.0])?;
        let mut dest = Window::new(1);
        assert_eq!(dest.capacity(), 1);
        spice.windows().insert_interval(&mut dest, [5.0, 6.0])?;
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            spice.windows().copy(&mut source, &mut dest)
        }));
        assert!(result.is_err());
        assert_eq!(dest.cardinality(), 1);
        assert_eq!(dest.get(0), Some([5.0, 6.0]));
        Ok(())
    }

    #[test]
    fn interval_complement_and_containment() -> Result<(), SpiceError> {
        let spice = CSpice::acquire();
        let mut window = spice.windows().from_interval([1.0, 3.0])?;
        let mut gaps = Window::new(2);
        spice
            .windows()
            .complement(&mut window, [0.0, 4.0], &mut gaps)?;
        assert_eq!(gaps.as_slice(), &[[0.0, 1.0], [3.0, 4.0]]);
        for interval in gaps.iter() {
            assert!(!spice.windows().contains_interval(&mut window, interval)?);
        }
        assert!(spice.windows().contains_interval(&mut window, [1.0, 2.0])?);
        Ok(())
    }

    #[test]
    fn window_operations() -> Result<(), SpiceError> {
        let spice = CSpice::acquire();
        let mut window = Window::new(4);
        spice.windows().insert_interval(&mut window, [1.0, 2.0])?;
        assert_eq!(window.cardinality(), 1);
        assert_eq!(window.get(0), Some([1.0, 2.0]));
        Ok(())
    }
}
