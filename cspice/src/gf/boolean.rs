//! Searches for intervals during which a geometric condition is true.

use super::GfOps;
use crate::error::get_last_error;
use crate::observation::OccultationShape;
use crate::string::{CStrExt, TryIntoSpiceStr};
use crate::vector::Vector3D;
use crate::window::Window;
use crate::{AberrationCorrection, Error};
use cspice_sys::{gfoclt_c, gfrfov_c, gftfov_c, SpiceDouble};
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

/// Stellar aberration correction for a ray. Rays have no light-time correction.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum RayAberrationCorrection {
    /// No correction.
    NONE,
    /// Reception.
    S,
    /// Transmission.
    XS,
}

impl RayAberrationCorrection {
    pub(crate) fn as_c_str(&self) -> &'static CStr {
        match self {
            Self::NONE => c"NONE",
            Self::S => c"S",
            Self::XS => c"XS",
        }
    }
}

/// Target model for an instrument field-of-view search.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum FovTargetShape {
    Point,
    Ellipsoid,
}

impl FovTargetShape {
    pub(crate) fn as_c_str(&self) -> &'static CStr {
        match self {
            Self::Point => c"POINT",
            Self::Ellipsoid => c"ELLIPSOID",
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

    /// Search for intervals when a ray from the observer lies in the instrument's
    /// field of view. Express `direction` in `direction_frame`.
    ///
    /// Supply `step_size` in TDB seconds, shorter than the events and gaps to detect.
    ///
    /// See [gfrfov_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gfrfov_c.html).
    #[allow(clippy::too_many_arguments)]
    pub fn ray_in_fov_search(
        &self,
        instrument: impl TryIntoSpiceStr,
        mut direction: Vector3D,
        direction_frame: impl TryIntoSpiceStr,
        aberration_correction: RayAberrationCorrection,
        observing_body: impl TryIntoSpiceStr,
        step_size: SpiceDouble,
        confine: &mut Window,
        output: &mut Window,
    ) -> Result<(), Error> {
        unsafe {
            gfrfov_c(
                instrument.into_spice_str()?.as_spice_ptr(),
                direction.as_mut_ptr(),
                direction_frame.into_spice_str()?.as_spice_ptr(),
                aberration_correction.as_c_str().as_spice_ptr(),
                observing_body.into_spice_str()?.as_spice_ptr(),
                step_size,
                confine.as_mut_cell(),
                output.as_mut_cell(),
            );
        }
        get_last_error().map_err(Error::Spice)
    }

    /// Search for intervals when any part of the target lies in the instrument's
    /// field of view as seen from the observer.
    ///
    /// Use the target's body-fixed frame for an ellipsoid and an empty frame name
    /// for a point. Supply `step_size` in TDB seconds, shorter than the events and gaps to detect.
    ///
    /// See [gftfov_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gftfov_c.html).
    #[allow(clippy::too_many_arguments)]
    pub fn target_in_fov_search(
        &self,
        instrument: impl TryIntoSpiceStr,
        target: impl TryIntoSpiceStr,
        target_shape: FovTargetShape,
        target_frame: impl TryIntoSpiceStr,
        aberration_correction: AberrationCorrection,
        observing_body: impl TryIntoSpiceStr,
        step_size: SpiceDouble,
        confine: &mut Window,
        output: &mut Window,
    ) -> Result<(), Error> {
        unsafe {
            gftfov_c(
                instrument.into_spice_str()?.as_spice_ptr(),
                target.into_spice_str()?.as_spice_ptr(),
                target_shape.as_c_str().as_spice_ptr(),
                target_frame.into_spice_str()?.as_spice_ptr(),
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
    use googletest::prelude::{assert_that, near};

    #[test]
    fn inertial_ray_in_rotating_fov() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let mut confine = spice.windows().from_intervals(&[[0.0, 86400.0]])?;
        let mut result = Window::new(2);
        spice.gf().ray_in_fov_search(
            "TEST_CAMERA",
            Vector3D([1.0, 0.0, 0.0]),
            "J2000",
            RayAberrationCorrection::NONE,
            "EARTH",
            600.0,
            &mut confine,
            &mut result,
        )?;
        assert_eq!(result.cardinality(), 1);
        for et in result.as_slice()[0] {
            let rotation = spice
                .frames()
                .position_transform("J2000", "IAU_EARTH", Et::new(et))?;
            // The ray and boresight are the positive X axes of their respective frames.
            assert_that!(rotation[0][0].acos(), near(30.0_f64.to_radians(), 1e-9));
        }
        Ok(())
    }

    #[test]
    fn moon_in_rotating_fov() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let mut confine = spice.windows().from_intervals(&[[-43200.0, 43200.0]])?;
        for (shape, frame) in [
            (FovTargetShape::Point, ""),
            (FovTargetShape::Ellipsoid, "IAU_MOON"),
        ] {
            let mut result = Window::new(2);
            spice.gf().target_in_fov_search(
                "TEST_CAMERA",
                "MOON",
                shape,
                frame,
                AberrationCorrection::NONE,
                "EARTH",
                600.0,
                &mut confine,
                &mut result,
            )?;
            assert_eq!(result.cardinality(), 1);
            for et in result.as_slice()[0] {
                let (moon, _) = spice.spk().easy_position(
                    301,
                    Et::new(et),
                    "IAU_EARTH",
                    AberrationCorrection::NONE,
                    399,
                )?;
                let radius = match shape {
                    FovTargetShape::Point => 0.0,
                    FovTargetShape::Ellipsoid => {
                        let distance = spice.coordinates().rect_to_latitudinal(moon).radius;
                        (1737.4 / distance).asin()
                    }
                };
                let angle = spice
                    .vectors()
                    .separation_angle(&Vector3D([1.0, 0.0, 0.0]), &moon.into());
                assert_that!(angle, near(30.0_f64.to_radians() + radius, 1e-9));
            }
        }
        Ok(())
    }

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
