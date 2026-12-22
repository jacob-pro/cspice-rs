//! Geometry Finder functions.

use crate::error::get_last_error;
use crate::string::StaticSpiceStr;
use crate::string::{static_spice_str, IntoSpiceStr};
use crate::window::Window;
use crate::{AberrationCorrection, Error};
use cspice_sys::{gfsep_c, SpiceChar, SpiceDouble, SpiceInt};
use std::marker::PhantomData;

#[derive(Copy, Clone, Debug)]
pub enum Shape {
    Sphere,
    Point,
}

impl Shape {
    pub(crate) unsafe fn as_spice_char(&self) -> *mut SpiceChar {
        match &self {
            Shape::Sphere => static_spice_str!("SPHERE"),
            Shape::Point => static_spice_str!("POINT"),
        }
        .as_mut_ptr()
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
    pub(crate) unsafe fn as_spice_char(&self) -> *mut SpiceChar {
        match &self {
            RelationalOperator::GT => static_spice_str!(">"),
            RelationalOperator::EQ => static_spice_str!("="),
            RelationalOperator::LT => static_spice_str!("<"),
            RelationalOperator::AbsMax => static_spice_str!("ABSMAX"),
            RelationalOperator::AbsMin => static_spice_str!("ABSMIN"),
            RelationalOperator::LocalMax => static_spice_str!("LOCMAX"),
            RelationalOperator::LocalMin => static_spice_str!("LOCMIN"),
        }
        .as_mut_ptr()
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
        body1: impl IntoSpiceStr,
        shape1: Shape,
        frame1: impl IntoSpiceStr,
        body2: impl IntoSpiceStr,
        shape2: Shape,
        frame2: impl IntoSpiceStr,
        aberration_correction: AberrationCorrection,
        observing_body: impl IntoSpiceStr,
        relational_operator: RelationalOperator,
        refval: SpiceDouble,
        adjust: SpiceDouble,
        step_size: SpiceDouble,
        intervals: usize,
        confine: &mut Window,
        output: &mut Window,
    ) -> Result<(), Error> {
        unsafe {
            gfsep_c(
                body1.into_spice_str().as_mut_ptr(),
                shape1.as_spice_char(),
                frame1.into_spice_str().as_mut_ptr(),
                body2.into_spice_str().as_mut_ptr(),
                shape2.as_spice_char(),
                frame2.into_spice_str().as_mut_ptr(),
                aberration_correction.as_spice_char(),
                observing_body.into_spice_str().as_mut_ptr(),
                relational_operator.as_spice_char(),
                refval,
                adjust,
                step_size,
                intervals as SpiceInt,
                confine.as_mut_cell(),
                output.as_mut_cell(),
            );
        };
        get_last_error()
    }
}
