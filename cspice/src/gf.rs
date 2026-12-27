//! Geometry Finder functions.

use crate::error::get_last_error;
use crate::string::{CStrExt, TryIntoSpiceStr};
use crate::window::Window;
use crate::{AberrationCorrection, Error};
use cspice_sys::{gfsep_c, SpiceDouble, SpiceInt};
use std::ffi::CStr;
use std::marker::PhantomData;

#[derive(Copy, Clone, Debug)]
pub enum Shape {
    Sphere,
    Point,
}

impl Shape {
    pub(crate) fn as_c_str(&self) -> &'static CStr {
        match self {
            Self::Sphere => c"SPHERE",
            Self::Point => c"POINT",
        }
    }
}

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

/// Geometry Finder operations available through [`crate::CSpice::gf`].
pub struct GfOps(pub(crate) PhantomData<*mut ()>);

impl GfOps {
    /// Determine time intervals when the angular separation between the position vectors of two target
    /// bodies relative to an observer satisfies a numerical relationship.
    ///
    /// See [gfsep_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gfsep_c.html)
    #[allow(clippy::too_many_arguments)]
    pub fn separation_search(
        &self,
        body1: impl TryIntoSpiceStr,
        shape1: Shape,
        frame1: impl TryIntoSpiceStr,
        body2: impl TryIntoSpiceStr,
        shape2: Shape,
        frame2: impl TryIntoSpiceStr,
        aberration_correction: AberrationCorrection,
        observing_body: impl TryIntoSpiceStr,
        relational_operator: RelationalOperator,
        refval: SpiceDouble,
        adjust: SpiceDouble,
        step_size: SpiceDouble,
        intervals: SpiceInt,
        confine: &mut Window,
        output: &mut Window,
    ) -> Result<(), Error> {
        unsafe {
            gfsep_c(
                body1.into_spice_str()?.as_spice_ptr(),
                shape1.as_c_str().as_spice_ptr(),
                frame1.into_spice_str()?.as_spice_ptr(),
                body2.into_spice_str()?.as_spice_ptr(),
                shape2.as_c_str().as_spice_ptr(),
                frame2.into_spice_str()?.as_spice_ptr(),
                aberration_correction.as_c_str().as_spice_ptr(),
                observing_body.into_spice_str()?.as_spice_ptr(),
                relational_operator.as_c_str().as_spice_ptr(),
                refval,
                adjust,
                step_size,
                intervals as SpiceInt,
                confine.as_mut_cell(),
                output.as_mut_cell(),
            );
        };
        get_last_error().map_err(Error::Spice)
    }
}
