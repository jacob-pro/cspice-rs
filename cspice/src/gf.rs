//! Geometry Finder functions.

use crate::coordinates::CoordinateComponent;
use crate::error::get_last_error;
use crate::string::{CStrExt, TryIntoSpiceStr};
use crate::vector::Vector3D;
use crate::window::Window;
use crate::{AberrationCorrection, Error};
use cspice_sys::{
    gfposc_c, gfsep_c, gfsntc_c, gfsubc_c, SpiceDouble, SpiceInt, SPICE_GF_NWMAX, SPICE_GF_NWSEP,
};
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
    use crate::coordinates::{Latitudinal, RaDec, Rectangular};
    use crate::tests::cspice_with_test_kernels;
    use crate::time::Et;
    use googletest::prelude::{assert_that, near};

    #[test]
    fn workspace_limits() {
        for (windows, limit) in [(SPICE_GF_NWSEP, 26_843_542), (SPICE_GF_NWMAX, 8_947_845)] {
            check_workspace(limit, windows);
            assert!(std::panic::catch_unwind(|| check_workspace(limit + 1, windows)).is_err());
        }
    }

    #[test]
    fn sun_moon_separation_search() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let mut confine = spice.windows().from_intervals(&[[0.0, 30.0 * 86400.0]])?;
        let mut result = Window::new(10);
        let right_angle = std::f64::consts::FRAC_PI_2;
        spice.gf().separation_search(
            "SUN",
            Shape::Point,
            "J2000",
            "MOON",
            Shape::Point,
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
