//! Searches for scalar quantities satisfying a numerical relationship.

use super::{check_workspace, GfOps, RelationalOperator, SubObserverMethod};
use crate::coordinates::CoordinateComponent;
use crate::error::get_last_error;
use crate::observation::SeparationShape;
use crate::string::{CStrExt, TryIntoSpiceStr};
use crate::vector::Vector3D;
use crate::window::Window;
use crate::{AberrationCorrection, Error};
use cspice_sys::{
    gfdist_c, gfpa_c, gfposc_c, gfrr_c, gfsep_c, gfsntc_c, gfsubc_c, SpiceDouble, SpiceInt,
    SPICE_GF_NWDIST, SPICE_GF_NWMAX, SPICE_GF_NWPA, SPICE_GF_NWRR, SPICE_GF_NWSEP,
};

impl GfOps {
    /// Search for times when the distance between the target and observer
    /// satisfies a numerical relationship.
    ///
    /// Use kilometres for `refval` and `adjust`, and TDB seconds for `step_size`.
    /// `intervals` sizes the workspace independently of the output window capacity.
    ///
    /// See [gfdist_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gfdist_c.html).
    #[allow(clippy::too_many_arguments)]
    pub fn distance_search(
        &self,
        target: impl TryIntoSpiceStr,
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
        check_workspace(intervals, SPICE_GF_NWDIST);
        unsafe {
            gfdist_c(
                target.into_spice_str()?.as_spice_ptr(),
                aberration_correction.as_c_str().as_spice_ptr(),
                observing_body.into_spice_str()?.as_spice_ptr(),
                relational_operator.as_c_str().as_spice_ptr(),
                refval,
                adjust,
                step_size,
                intervals,
                confine.as_mut_cell(),
                output.as_mut_cell(),
            );
        }
        get_last_error().map_err(Error::Spice)
    }

    /// Search for times when the rate of change of target-observer distance
    /// satisfies a numerical relationship.
    ///
    /// Use kilometres per second for `refval` and `adjust`, and TDB seconds for `step_size`.
    /// `intervals` sizes the workspace independently of the output window capacity.
    ///
    /// See [gfrr_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gfrr_c.html).
    #[allow(clippy::too_many_arguments)]
    pub fn range_rate_search(
        &self,
        target: impl TryIntoSpiceStr,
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
        check_workspace(intervals, SPICE_GF_NWRR);
        unsafe {
            gfrr_c(
                target.into_spice_str()?.as_spice_ptr(),
                aberration_correction.as_c_str().as_spice_ptr(),
                observing_body.into_spice_str()?.as_spice_ptr(),
                relational_operator.as_c_str().as_spice_ptr(),
                refval,
                adjust,
                step_size,
                intervals,
                confine.as_mut_cell(),
                output.as_mut_cell(),
            );
        }
        get_last_error().map_err(Error::Spice)
    }

    /// Search for times when the angle at the target between the illuminating body and observer
    /// satisfies a numerical relationship.
    ///
    /// Use radians for `refval` and `adjust`, and TDB seconds for `step_size`.
    /// `intervals` sizes the workspace independently of the output window capacity.
    ///
    /// See [gfpa_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gfpa_c.html).
    #[allow(clippy::too_many_arguments)]
    pub fn phase_angle_search(
        &self,
        target: impl TryIntoSpiceStr,
        illuminating_body: impl TryIntoSpiceStr,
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
        check_workspace(intervals, SPICE_GF_NWPA);
        unsafe {
            gfpa_c(
                target.into_spice_str()?.as_spice_ptr(),
                illuminating_body.into_spice_str()?.as_spice_ptr(),
                aberration_correction.as_c_str().as_spice_ptr(),
                observing_body.into_spice_str()?.as_spice_ptr(),
                relational_operator.as_c_str().as_spice_ptr(),
                refval,
                adjust,
                step_size,
                intervals,
                confine.as_mut_cell(),
                output.as_mut_cell(),
            );
        }
        get_last_error().map_err(Error::Spice)
    }

    /// Determine time intervals when the angular separation between the position vectors of two target
    /// bodies relative to an observer satisfies a numerical relationship.
    ///
    /// See [gfsep_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gfsep_c.html)
    #[allow(clippy::too_many_arguments)]
    pub fn separation_search(
        &self,
        body1: impl TryIntoSpiceStr,
        shape1: SeparationShape,
        frame1: impl TryIntoSpiceStr,
        body2: impl TryIntoSpiceStr,
        shape2: SeparationShape,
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
        check_workspace(intervals, SPICE_GF_NWSEP);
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
                intervals,
                confine.as_mut_cell(),
                output.as_mut_cell(),
            );
        };
        get_last_error().map_err(Error::Spice)
    }

    /// Search for times when a component of the target position relative to the observer
    /// in `frame` satisfies a numerical relationship.
    ///
    /// Use radians for angles, kilometres for distances and TDB seconds for `step_size`.
    /// `intervals` sizes the workspace independently of the output window capacity.
    ///
    /// See [gfposc_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gfposc_c.html)
    #[allow(clippy::too_many_arguments)]
    pub fn position_coordinate_search(
        &self,
        target: impl TryIntoSpiceStr,
        frame: impl TryIntoSpiceStr,
        aberration_correction: AberrationCorrection,
        observing_body: impl TryIntoSpiceStr,
        coordinate: CoordinateComponent,
        relational_operator: RelationalOperator,
        refval: SpiceDouble,
        adjust: SpiceDouble,
        step_size: SpiceDouble,
        intervals: SpiceInt,
        confine: &mut Window,
        output: &mut Window,
    ) -> Result<(), Error> {
        check_workspace(intervals, SPICE_GF_NWMAX);
        unsafe {
            gfposc_c(
                target.into_spice_str()?.as_spice_ptr(),
                frame.into_spice_str()?.as_spice_ptr(),
                aberration_correction.as_c_str().as_spice_ptr(),
                observing_body.into_spice_str()?.as_spice_ptr(),
                coordinate.system.as_spice_ptr(),
                coordinate.component.as_spice_ptr(),
                relational_operator.as_c_str().as_spice_ptr(),
                refval,
                adjust,
                step_size,
                intervals,
                confine.as_mut_cell(),
                output.as_mut_cell(),
            );
        }
        get_last_error().map_err(Error::Spice)
    }

    /// Search for times when a coordinate of the sub-observer point on the target
    /// ellipsoid satisfies a numerical relationship in `fixed_frame`.
    ///
    /// Use radians for angles, kilometres for distances and TDB seconds for `step_size`.
    /// `intervals` sizes the workspace independently of the output window capacity.
    ///
    /// See [gfsubc_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gfsubc_c.html)
    #[allow(clippy::too_many_arguments)]
    pub fn sub_observer_coordinate_search(
        &self,
        target: impl TryIntoSpiceStr,
        fixed_frame: impl TryIntoSpiceStr,
        method: SubObserverMethod,
        aberration_correction: AberrationCorrection,
        observing_body: impl TryIntoSpiceStr,
        coordinate: CoordinateComponent,
        relational_operator: RelationalOperator,
        refval: SpiceDouble,
        adjust: SpiceDouble,
        step_size: SpiceDouble,
        intervals: SpiceInt,
        confine: &mut Window,
        output: &mut Window,
    ) -> Result<(), Error> {
        check_workspace(intervals, SPICE_GF_NWMAX);
        unsafe {
            gfsubc_c(
                target.into_spice_str()?.as_spice_ptr(),
                fixed_frame.into_spice_str()?.as_spice_ptr(),
                method.as_c_str().as_spice_ptr(),
                aberration_correction.as_c_str().as_spice_ptr(),
                observing_body.into_spice_str()?.as_spice_ptr(),
                coordinate.system.as_spice_ptr(),
                coordinate.component.as_spice_ptr(),
                relational_operator.as_c_str().as_spice_ptr(),
                refval,
                adjust,
                step_size,
                intervals,
                confine.as_mut_cell(),
                output.as_mut_cell(),
            );
        }
        get_last_error().map_err(Error::Spice)
    }

    /// Search for times when a coordinate of the ray intercept on the target ellipsoid
    /// satisfies a numerical relationship in `fixed_frame`. The ray starts at the observer
    /// and points along `direction` in `direction_frame`.
    ///
    /// Use radians for angles, kilometres for distances and TDB seconds for `step_size`.
    /// `intervals` sizes the workspace independently of the output window capacity.
    ///
    /// See [gfsntc_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gfsntc_c.html)
    #[allow(clippy::too_many_arguments)]
    pub fn surface_intercept_coordinate_search(
        &self,
        target: impl TryIntoSpiceStr,
        fixed_frame: impl TryIntoSpiceStr,
        aberration_correction: AberrationCorrection,
        observing_body: impl TryIntoSpiceStr,
        direction_frame: impl TryIntoSpiceStr,
        mut direction: Vector3D,
        coordinate: CoordinateComponent,
        relational_operator: RelationalOperator,
        refval: SpiceDouble,
        adjust: SpiceDouble,
        step_size: SpiceDouble,
        intervals: SpiceInt,
        confine: &mut Window,
        output: &mut Window,
    ) -> Result<(), Error> {
        check_workspace(intervals, SPICE_GF_NWMAX);
        unsafe {
            gfsntc_c(
                target.into_spice_str()?.as_spice_ptr(),
                fixed_frame.into_spice_str()?.as_spice_ptr(),
                c"ELLIPSOID".as_spice_ptr(),
                aberration_correction.as_c_str().as_spice_ptr(),
                observing_body.into_spice_str()?.as_spice_ptr(),
                direction_frame.into_spice_str()?.as_spice_ptr(),
                direction.as_mut_ptr(),
                coordinate.system.as_spice_ptr(),
                coordinate.component.as_spice_ptr(),
                relational_operator.as_c_str().as_spice_ptr(),
                refval,
                adjust,
                step_size,
                intervals,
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
    use crate::coordinates::{Latitudinal, LatitudinalState, RaDec, Rectangular};
    use crate::tests::cspice_with_test_kernels;
    use crate::time::Et;
    use googletest::prelude::{assert_that, near};

    #[test]
    fn lunar_distance_search() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let mut confine = spice.windows().from_intervals(&[[0.0, 28.0 * 86400.0]])?;
        let mut result = Window::new(10);
        spice.gf().distance_search(
            "MOON",
            AberrationCorrection::NONE,
            "EARTH",
            RelationalOperator::EQ,
            384_400.0,
            0.0,
            3600.0,
            100,
            &mut confine,
            &mut result,
        )?;
        assert_eq!(result.cardinality(), 2);
        for [et, _] in result.iter() {
            let (moon, _) = spice.spk().easy_position(
                301,
                Et::new(et),
                "J2000",
                AberrationCorrection::NONE,
                399,
            )?;
            let distance = spice.coordinates().rect_to_latitudinal(moon).radius;
            assert_that!(distance, near(384_400.0, 1e-6));
        }
        Ok(())
    }

    #[test]
    fn lunar_range_rate_search() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let mut confine = spice.windows().from_intervals(&[[0.0, 28.0 * 86400.0]])?;
        let mut result = Window::new(10);
        spice.gf().range_rate_search(
            "MOON",
            AberrationCorrection::NONE,
            "EARTH",
            RelationalOperator::EQ,
            0.0,
            0.0,
            3600.0,
            100,
            &mut confine,
            &mut result,
        )?;
        assert_eq!(result.cardinality(), 2);
        for [et, _] in result.iter() {
            let (moon, _) = spice
                .spk()
                .geometric_state(301, Et::new(et), "J2000", 399)?;
            let state = spice
                .coordinates()
                .transform_state::<LatitudinalState>(moon)?;
            assert_that!(state.radius_rate, near(0.0, 1e-10));
        }
        Ok(())
    }

    #[test]
    fn lunar_phase_angle_search() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let mut confine = spice.windows().from_intervals(&[[0.0, 30.0 * 86400.0]])?;
        let mut result = Window::new(10);
        spice.gf().phase_angle_search(
            "MOON",
            "SUN",
            AberrationCorrection::NONE,
            "EARTH",
            RelationalOperator::EQ,
            std::f64::consts::FRAC_PI_2,
            0.0,
            3600.0,
            100,
            &mut confine,
            &mut result,
        )?;
        assert_eq!(result.cardinality(), 2);
        for [et, _] in result.iter() {
            let phase = spice.observation().phase_angle(
                Et::new(et),
                "MOON",
                "SUN",
                "EARTH",
                AberrationCorrection::NONE,
            )?;
            assert_that!(phase, near(std::f64::consts::FRAC_PI_2, 1e-10));
        }
        Ok(())
    }

    #[test]
    fn sun_moon_separation_search() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let mut confine = spice.windows().from_intervals(&[[0.0, 30.0 * 86400.0]])?;
        let mut result = Window::new(10);
        let right_angle = std::f64::consts::FRAC_PI_2;
        spice.gf().separation_search(
            "SUN",
            SeparationShape::Point,
            "J2000",
            "MOON",
            SeparationShape::Point,
            "J2000",
            AberrationCorrection::NONE,
            "EARTH",
            RelationalOperator::EQ,
            right_angle,
            0.0,
            3600.0,
            100,
            &mut confine,
            &mut result,
        )?;
        assert_eq!(result.cardinality(), 2);
        for [et, _] in result.iter() {
            let position = |id| {
                spice
                    .spk()
                    .easy_position(id, Et::new(et), "J2000", AberrationCorrection::NONE, 399)
            };
            let (sun, _) = position(10)?;
            let (moon, _) = position(301)?;
            let angle = spice.vectors().separation_angle(&sun.into(), &moon.into());
            assert_that!(angle, near(right_angle, 1e-10));
        }
        Ok(())
    }

    #[test]
    fn lunar_declination_crossings() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let mut confine = spice.windows().from_intervals(&[[0.0, 28.0 * 86400.0]])?;
        let mut result = Window::new(10);
        spice.gf().position_coordinate_search(
            "MOON",
            "J2000",
            AberrationCorrection::NONE,
            "EARTH",
            RaDec::DEC,
            RelationalOperator::EQ,
            0.0,
            0.0,
            3600.0,
            100,
            &mut confine,
            &mut result,
        )?;
        assert_eq!(result.cardinality(), 2);
        for [et, _] in result.iter() {
            let (moon, _) = spice.spk().easy_position(
                301,
                Et::new(et),
                "J2000",
                AberrationCorrection::NONE,
                399,
            )?;
            assert_that!(
                spice.coordinates().rect_to_radec(moon).dec,
                near(0.0, 1e-10)
            );
        }
        Ok(())
    }

    #[test]
    fn sub_lunar_point_crosses_earth_yz_plane() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let mut confine = spice.windows().from_intervals(&[[0.0, 86400.0]])?;
        let mut result = Window::new(10);
        for method in [
            SubObserverMethod::NearPointEllipsoid,
            SubObserverMethod::InterceptEllipsoid,
        ] {
            spice.gf().sub_observer_coordinate_search(
                "EARTH",
                "IAU_EARTH",
                method,
                AberrationCorrection::NONE,
                "MOON",
                Rectangular::X,
                RelationalOperator::EQ,
                0.0,
                0.0,
                1800.0,
                100,
                &mut confine,
                &mut result,
            )?;
            assert_eq!(result.cardinality(), 2);
            for [et, _] in result.iter() {
                let (moon, _) = spice.spk().easy_position(
                    301,
                    Et::new(et),
                    "IAU_EARTH",
                    AberrationCorrection::NONE,
                    399,
                )?;
                assert_that!(moon.x, near(0.0, 1e-4));
            }
        }
        Ok(())
    }

    #[test]
    fn earth_intercept_latitude_at_j2000() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        // At J2000 the ray points through Earth's center, so its intercept
        // has the same planetocentric latitude as the Moon.
        let (earth, _) = spice.spk().easy_position(
            399,
            Et::new(0.0),
            "J2000",
            AberrationCorrection::NONE,
            301,
        )?;
        let (moon, _) = spice.spk().easy_position(
            301,
            Et::new(0.0),
            "IAU_EARTH",
            AberrationCorrection::NONE,
            399,
        )?;
        let latitude = spice.coordinates().rect_to_latitudinal(moon).latitude;
        let mut confine = spice.windows().from_intervals(&[[-600.0, 600.0]])?;
        let mut result = Window::new(10);
        spice.gf().surface_intercept_coordinate_search(
            "EARTH",
            "IAU_EARTH",
            AberrationCorrection::NONE,
            "MOON",
            "J2000",
            earth.into(),
            Latitudinal::LATITUDE,
            RelationalOperator::EQ,
            latitude,
            0.0,
            60.0,
            100,
            &mut confine,
            &mut result,
        )?;
        assert_eq!(result.cardinality(), 1);
        assert_that!(result.as_slice()[0][0], near(0.0, 1e-6));
        Ok(())
    }
}
