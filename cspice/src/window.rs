//! Operations on SPICE windows.
use crate::cell::Cell;
use crate::error::get_last_error;
use crate::string::CStrExt;
use crate::SpiceError;
use cspice_sys::{
    wncard_c, wncomd_c, wncond_c, wndifd_c, wnelmd_c, wnexpd_c, wnextd_c, wnfetd_c, wnfild_c,
    wnfltd_c, wnincd_c, wninsd_c, wnintd_c, wnreld_c, wnsumd_c, wnunid_c, wnvald_c, SpiceBoolean,
    SpiceChar, SpiceDouble, SpiceInt, SPICETRUE,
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
    pub shortest_interval_index: usize,
    pub longest_interval_index: usize,
}

pub type Window = Cell<SpiceDouble>;

/// Window operations available through [`crate::CSpice::windows`].
pub struct WindowOps(pub(crate) PhantomData<*mut ()>);

impl WindowOps {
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

    /// Form a valid double precision window from the contents of a window array.
    ///
    /// See [wnvald_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/wnvald_c.html).
    pub fn validate(&self, window: &mut Window, size: usize, n: usize) -> Result<(), SpiceError> {
        unsafe { wnvald_c(size as SpiceInt, n as SpiceInt, window.as_mut_cell()) };
        get_last_error()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CSpice;

    #[test]
    fn window_operations() -> Result<(), SpiceError> {
        let spice = CSpice::acquire();
        let ops = spice.windows();
        let mut window = Window::new_double(4);
        ops.insert_interval(&mut window, 1.0, 2.0)?;
        assert_eq!(ops.cardinality(&mut window)?, 1);
        assert_eq!(ops.interval(&mut window, 0)?, (1.0, 2.0));
        Ok(())
    }
}
