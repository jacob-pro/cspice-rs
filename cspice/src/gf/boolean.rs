//! Searches for intervals during which a geometric condition is true.

use super::GfOps;
use crate::error::get_last_error;
use crate::observation::OccultationShape;
use crate::string::{CStrExt, TryIntoSpiceStr};
use crate::window::Window;
use crate::{AberrationCorrection, Error};
use cspice_sys::{gfoclt_c, SpiceDouble};
use std::ffi::CStr;

/// How the front body obscures the back body as seen by the observer.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum OccultationType {
    /// The back body is completely hidden.
    Full,
    /// The front body blocks part of the back body without covering its limb.
    Annular,
    /// The front body blocks part of the back body's limb.
    Partial,
    /// Any of the three occultation types.
    Any,
}

impl OccultationType {
    pub(crate) fn as_c_str(&self) -> &'static CStr {
        match self {
            Self::Full => c"FULL",
            Self::Annular => c"ANNULAR",
            Self::Partial => c"PARTIAL",
            Self::Any => c"ANY",
        }
    }
}

impl GfOps {
    /// Search for intervals when `front` occults `back` as seen by the observer.
    ///
    /// Use two ellipsoids or pair a point with an ellipsoid or DSK model.
    /// For a point, use [`OccultationType::Any`] and an empty frame name.
    /// Supply `step_size` in TDB seconds, shorter than the events and gaps to detect.
    ///
    /// See [gfoclt_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gfoclt_c.html).
    #[allow(clippy::too_many_arguments)]
    pub fn occultation_search(
        &self,
        occultation_type: OccultationType,
        front: impl TryIntoSpiceStr,
        front_shape: &OccultationShape,
        front_frame: impl TryIntoSpiceStr,
        back: impl TryIntoSpiceStr,
        back_shape: &OccultationShape,
        back_frame: impl TryIntoSpiceStr,
        aberration_correction: AberrationCorrection,
        observing_body: impl TryIntoSpiceStr,
        step_size: SpiceDouble,
        confine: &mut Window,
        output: &mut Window,
    ) -> Result<(), Error> {
        unsafe {
            gfoclt_c(
                occultation_type.as_c_str().as_spice_ptr(),
                front.into_spice_str()?.as_spice_ptr(),
                front_shape.as_c_str().as_spice_ptr(),
                front_frame.into_spice_str()?.as_spice_ptr(),
                back.into_spice_str()?.as_spice_ptr(),
                back_shape.as_c_str().as_spice_ptr(),
                back_frame.into_spice_str()?.as_spice_ptr(),
                aberration_correction.as_c_str().as_spice_ptr(),
                observing_body.into_spice_str()?.as_spice_ptr(),
                step_size,
                confine.as_mut_cell(),
                output.as_mut_cell(),
            );
        }
        get_last_error().map_err(Error::Spice)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::observation::Occultation;
    use crate::tests::cspice_with_test_kernels;
    use crate::time::Et;

    #[test]
    fn partial_solar_eclipse() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let mut confine = spice
            .windows()
            .from_intervals(&[[61_620_000.0, 61_650_000.0]])?;
        let mut result = Window::new(10);
        spice.gf().occultation_search(
            OccultationType::Partial,
            "MOON",
            &OccultationShape::ELLIPSOID,
            "IAU_MOON",
            "SUN",
            &OccultationShape::ELLIPSOID,
            "IAU_SUN",
            AberrationCorrection::LT,
            "EARTH",
            60.0,
            &mut confine,
            &mut result,
        )?;
        assert_eq!(result.cardinality(), 1);
        let [start, end] = result.as_slice()[0];
        for (et, expected) in [
            (start - 1.0, Occultation::None),
            ((start + end) / 2.0, Occultation::PartialSecond),
            (end + 1.0, Occultation::None),
        ] {
            let event = spice.observation().occultation(
                "MOON",
                &OccultationShape::ELLIPSOID,
                "IAU_MOON",
                "SUN",
                &OccultationShape::ELLIPSOID,
                "IAU_SUN",
                AberrationCorrection::LT,
                "EARTH",
                Et::new(et),
            )?;
            assert_eq!(event, expected);
        }
        Ok(())
    }
}
