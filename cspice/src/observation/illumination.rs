use super::{assert_method_len, ObservationOps, SurfaceMethod};
use crate::common::as_bool;
use crate::coordinates::Rectangular;
use crate::error::get_last_error;
use crate::string::{CStrExt, TryIntoSpiceStr};
use crate::time::Et;
use crate::vector::Vector3D;
use crate::{AberrationCorrection, Error};
use cspice_sys::{illumf_c, illumg_c, SpiceDouble};

/// Illumination geometry at a target surface point. All angles are in radians.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Illumination {
    /// Epoch at which the target-fixed frame is evaluated.
    pub target_epoch: Et,
    /// Vector from the observer to the surface point in the target-fixed frame, in km.
    pub surface_vector: Vector3D,
    /// Angle between the directions to the illumination source and the observer.
    pub phase: SpiceDouble,
    /// Angle between the outward surface normal and the direction to the source.
    pub incidence: SpiceDouble,
    /// Angle between the outward surface normal and the direction to the observer.
    pub emission: SpiceDouble,
}

/// Illumination geometry including occultation and shadowing by the target surface.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct IlluminationWithFlags {
    pub illumination: Illumination,
    /// Whether the observer can see the point.
    pub visible: bool,
    /// Whether the point has an unobstructed view of the source's center.
    pub lit: bool,
}

impl ObservationOps {
    /// Compute the phase, incidence and emission angles.
    /// Supply the surface point in km relative to the target center in `fixed_frame`.
    /// Use `"SUN"` as the illuminating body for solar incidence.
    ///
    /// See [illumg_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/illumg_c.html).
    #[allow(clippy::too_many_arguments)]
    pub fn illumination_angles(
        &self,
        method: &SurfaceMethod,
        target: impl TryIntoSpiceStr,
        illuminating_body: impl TryIntoSpiceStr,
        et: Et,
        fixed_frame: impl TryIntoSpiceStr,
        aberration_correction: AberrationCorrection,
        observing_body: impl TryIntoSpiceStr,
        point: Rectangular,
    ) -> Result<Illumination, Error> {
        assert_method_len(method.as_c_str(), 80);
        let mut epoch = 0.0;
        let mut surface_vector = Vector3D::default();
        let mut phase = 0.0;
        let mut incidence = 0.0;
        let mut emission = 0.0;
        unsafe {
            illumg_c(
                method.as_c_str().as_spice_ptr(),
                target.into_spice_str()?.as_spice_ptr(),
                illuminating_body.into_spice_str()?.as_spice_ptr(),
                et.value,
                fixed_frame.into_spice_str()?.as_spice_ptr(),
                aberration_correction.as_c_str().as_spice_ptr(),
                observing_body.into_spice_str()?.as_spice_ptr(),
                point.into_array().as_mut_ptr(),
                &mut epoch,
                surface_vector.as_mut_ptr(),
                &mut phase,
                &mut incidence,
                &mut emission,
            );
        }
        get_last_error()?;
        Ok(Illumination {
            target_epoch: Et::new(epoch),
            surface_vector,
            phase,
            incidence,
            emission,
        })
    }

    /// Compute the phase, incidence and emission angles and determine visibility and illumination.
    /// Supply the surface point in km relative to the target center in `fixed_frame`.
    /// Use `"SUN"` as the illuminating body for solar incidence.
    ///
    /// See [illumf_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/illumf_c.html).
    #[allow(clippy::too_many_arguments)]
    pub fn illumination_angles_with_flags(
        &self,
        method: &SurfaceMethod,
        target: impl TryIntoSpiceStr,
        illuminating_body: impl TryIntoSpiceStr,
        et: Et,
        fixed_frame: impl TryIntoSpiceStr,
        aberration_correction: AberrationCorrection,
        observing_body: impl TryIntoSpiceStr,
        point: Rectangular,
    ) -> Result<IlluminationWithFlags, Error> {
        assert_method_len(method.as_c_str(), 500);
        let mut epoch = 0.0;
        let mut surface_vector = Vector3D::default();
        let mut phase = 0.0;
        let mut incidence = 0.0;
        let mut emission = 0.0;
        let mut visible = 0;
        let mut lit = 0;
        unsafe {
            illumf_c(
                method.as_c_str().as_spice_ptr(),
                target.into_spice_str()?.as_spice_ptr(),
                illuminating_body.into_spice_str()?.as_spice_ptr(),
                et.value,
                fixed_frame.into_spice_str()?.as_spice_ptr(),
                aberration_correction.as_c_str().as_spice_ptr(),
                observing_body.into_spice_str()?.as_spice_ptr(),
                point.into_array().as_mut_ptr(),
                &mut epoch,
                surface_vector.as_mut_ptr(),
                &mut phase,
                &mut incidence,
                &mut emission,
                &mut visible,
                &mut lit,
            );
        }
        get_last_error()?;
        Ok(IlluminationWithFlags {
            illumination: Illumination {
                target_epoch: Et::new(epoch),
                surface_vector,
                phase,
                incidence,
                emission,
            },
            visible: as_bool(visible),
            lit: as_bool(lit),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coordinates::LongitudeLatitude;
    use crate::observation::Dsk;
    use crate::tests::cspice_with_test_kernels;
    use googletest::prelude::{assert_that, near};

    #[test]
    fn lunar_illumination_of_earth() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let point = Rectangular::new(6378.1366, 0.0, 0.0);
        let angles = spice.observation().illumination_angles(
            &SurfaceMethod::ELLIPSOID,
            "EARTH",
            "MOON",
            Et::new(0.0),
            "IAU_EARTH",
            AberrationCorrection::LT_S,
            "SUN",
            point,
        )?;
        assert_that!(angles.target_epoch.value, near(-490.665711419092, 1e-9));
        assert_that!(angles.surface_vector[1], near(-7521333.09933219, 1e-5));
        assert_that!(angles.phase, near(1.01138160840453, 1e-11));
        assert_that!(angles.incidence, near(0.997943097545392, 1e-11));
        assert_that!(angles.emission, near(0.405649560185507, 1e-11));
        Ok(())
    }

    #[test]
    fn bennu_visibility_and_illumination() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let et = spice.time().string_to_et("2019 JAN 01 TDB")?;
        let method = SurfaceMethod::dsk(Dsk::surfaces(&[312_600_021]));
        let points = spice.observation().surface_points(
            &method,
            "BENNU",
            et,
            "IAU_BENNU",
            &[
                LongitudeLatitude::default(),
                LongitudeLatitude {
                    longitude: 2.0,
                    latitude: 0.5,
                },
            ],
        )?;
        for (point, visible, lit) in [(points[0], true, false), (points[1], false, true)] {
            let result = spice.observation().illumination_angles_with_flags(
                &method,
                "BENNU",
                "SUN",
                et,
                "IAU_BENNU",
                AberrationCorrection::NONE,
                "EARTH",
                point,
            )?;
            assert_eq!(result.visible, visible);
            assert_eq!(result.lit, lit);

            let angles = spice.observation().illumination_angles(
                &method,
                "BENNU",
                "SUN",
                et,
                "IAU_BENNU",
                AberrationCorrection::NONE,
                "EARTH",
                point,
            )?;
            assert_that!(result.illumination.phase, near(angles.phase, 1e-12));
            assert_that!(result.illumination.incidence, near(angles.incidence, 1e-12));
            assert_that!(result.illumination.emission, near(angles.emission, 1e-12));
        }
        Ok(())
    }
}
