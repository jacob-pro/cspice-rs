//! Geometry Finder functions.

use crate::error::get_last_error;
use crate::SpiceError;
use cspice_sys::{gfstol_c, SpiceDouble, SpiceInt};
use std::ffi::CStr;
use std::marker::PhantomData;

mod boolean;
mod scalar;

pub use boolean::{FovTargetShape, OccultationType, RayAberrationCorrection};
pub use scalar::IlluminationAngle;

/// Default GF convergence tolerance in TDB seconds (`SPICE_GF_CNVTOL` in SpiceGF.h).
pub const DEFAULT_CONVERGENCE_TOLERANCE: SpiceDouble = cspice_sys::SPICE_GF_CNVTOL;

#[derive(Copy, Clone, Debug)]
pub enum RelationalOperator {
    GT,
    EQ,
    LT,
    AbsMax,
    AbsMin,
    LocalMax,
    LocalMin,
}

impl RelationalOperator {
    pub(crate) fn as_c_str(&self) -> &'static CStr {
        match self {
            Self::GT => c">",
            Self::EQ => c"=",
            Self::LT => c"<",
            Self::AbsMax => c"ABSMAX",
            Self::AbsMin => c"ABSMIN",
            Self::LocalMax => c"LOCMAX",
            Self::LocalMin => c"LOCMIN",
        }
    }
}

/// Method for locating the sub-observer point on a target ellipsoid.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SubObserverMethod {
    /// The point on the ellipsoid nearest to the observer.
    NearPointEllipsoid,
    /// The intersection of the ellipsoid with the observer-to-center ray.
    InterceptEllipsoid,
}

impl SubObserverMethod {
    pub(crate) fn as_c_str(&self) -> &'static CStr {
        match self {
            Self::NearPointEllipsoid => c"NEAR POINT: ELLIPSOID",
            Self::InterceptEllipsoid => c"INTERCEPT: ELLIPSOID",
        }
    }
}

// N0067 stores two endpoints per interval and uses a SpiceInt byte count for allocation.
fn check_workspace(intervals: SpiceInt, windows: u32) {
    let max_endpoints = SpiceInt::MAX
        / (windows as SpiceInt * size_of::<SpiceDouble>() as SpiceInt)
        - cspice_sys::SPICE_CELL_CTRLSZ as SpiceInt;
    assert!(intervals <= max_endpoints / 2, "search workspace too large");
}

/// Geometry Finder operations available through [`crate::CSpice::gf`].
pub struct GfOps(pub(crate) PhantomData<*mut ()>);

impl GfOps {
    /// Set the time tolerance for refining GF search results, in TDB seconds.
    ///
    /// The tolerance must be positive. This process-wide setting persists across
    /// searches and handle acquisitions. Pass [`DEFAULT_CONVERGENCE_TOLERANCE`]
    /// to restore the default.
    ///
    /// See [gfstol_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gfstol_c.html).
    pub fn set_convergence_tolerance(&self, tolerance: SpiceDouble) -> Result<(), SpiceError> {
        unsafe { gfstol_c(tolerance) };
        get_last_error()
    }
}

#[cfg(test)]
mod tests {
    use super::{check_workspace, DEFAULT_CONVERGENCE_TOLERANCE};
    use crate::{CSpice, SpiceError};
    use cspice_sys::{SPICE_GF_NWMAX, SPICE_GF_NWSEP};

    #[test]
    fn convergence_tolerance() -> Result<(), SpiceError> {
        let spice = CSpice::acquire();
        let error = spice.gf().set_convergence_tolerance(0.0).unwrap_err();
        assert_eq!(error.short_message, "SPICE(INVALIDTOLERANCE)");
        spice.gf().set_convergence_tolerance(1e-5)?;
        spice
            .gf()
            .set_convergence_tolerance(DEFAULT_CONVERGENCE_TOLERANCE)
    }

    #[test]
    fn workspace_limits() {
        for (windows, limit) in [(SPICE_GF_NWSEP, 26_843_542), (SPICE_GF_NWMAX, 8_947_845)] {
            check_workspace(limit, windows);
            assert!(std::panic::catch_unwind(|| check_workspace(limit + 1, windows)).is_err());
        }
    }
}
