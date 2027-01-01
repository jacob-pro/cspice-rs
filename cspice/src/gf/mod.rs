//! Geometry Finder functions.
//!
//! Use a specialised method such as [`GfOps::distance_search`] for a fixed-step
//! search. For progress, cancellation or custom sampling, pass [`SearchOptions`]
//! to [`GfOps::event_search`], [`GfOps::ray_in_fov_event_search`],
//! [`GfOps::target_in_fov_event_search`] or [`GfOps::occultation_event_search`].
//!
//! For a condition or scalar quantity defined by a Rust closure, use
//! [`GfOps::user_defined_boolean_search`] or [`GfOps::user_defined_scalar_search`].
//! These two CSPICE routines do not poll an interrupt flag.

use crate::error::get_last_error;
use crate::SpiceError;
use cspice_sys::{gfstol_c, SpiceDouble, SpiceInt};
use std::ffi::CStr;
use std::marker::PhantomData;

mod boolean;
mod callbacks;
mod event;
mod scalar;
mod user_defined;

pub use boolean::{FovTargetShape, OccultationType, RayAberrationCorrection};
pub use callbacks::{
    Refinement, SearchInterrupt, SearchOptions, SearchOutcome, SearchProgress, SearchStep,
};
pub use event::{CoordinateVector, GeometricQuantity};
pub use scalar::IlluminationAngle;
pub use user_defined::Decreasing;

/// Default GF convergence tolerance in TDB seconds (`SPICE_GF_CNVTOL` in SpiceGF.h).
pub const DEFAULT_CONVERGENCE_TOLERANCE: SpiceDouble = cspice_sys::SPICE_GF_CNVTOL;

/// Relationship to test in a scalar Geometry Finder search.
///
/// Reference values and adjustments use the same units as the quantity.
/// For absolute extrema, `adjust` must be non-negative. Use zero to find the extremum itself.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Relation {
    GreaterThan(SpiceDouble),
    EqualTo(SpiceDouble),
    LessThan(SpiceDouble),
    /// Find values within `adjust` of the absolute maximum.
    AbsMax {
        adjust: SpiceDouble,
    },
    /// Find values within `adjust` of the absolute minimum.
    AbsMin {
        adjust: SpiceDouble,
    },
    LocalMax,
    LocalMin,
}

impl Relation {
    fn spice_args(self) -> (&'static CStr, SpiceDouble, SpiceDouble) {
        match self {
            Self::GreaterThan(value) => (c">", value, 0.0),
            Self::EqualTo(value) => (c"=", value, 0.0),
            Self::LessThan(value) => (c"<", value, 0.0),
            Self::AbsMax { adjust } => (c"ABSMAX", 0.0, adjust),
            Self::AbsMin { adjust } => (c"ABSMIN", 0.0, adjust),
            Self::LocalMax => (c"LOCMAX", 0.0, 0.0),
            Self::LocalMin => (c"LOCMIN", 0.0, 0.0),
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
///
/// # Panics
///
/// Starting a search from a Geometry Finder callback panics because CSPICE
/// shares search state. Unwinding resumes after CSPICE returns to Rust.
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
