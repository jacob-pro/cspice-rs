//! Position and velocity representations and conversions between coordinate systems.
use super::{
    AzEl, CoordinateOps, Cylindrical, Geodetic, Latitudinal, Planetographic, Rectangular, Spherical,
};
use crate::error::get_last_error;
use crate::string::{CStrExt, TryIntoSpiceStr};
use crate::vector::Vector3D;
use crate::{Error, SpiceError};
use cspice_sys::{xfmsta_c, SpiceDouble};
use std::ffi::CStr;

// CSPICE stores three position components followed by their rates in the same order.
pub(crate) trait StateArray: Sized {
    const SYSTEM: &'static CStr;

    fn from_array(state: [SpiceDouble; 6]) -> Self;
    fn into_array(self) -> [SpiceDouble; 6];
}

/// A state supported by [`CoordinateOps::transform_state_with_body`]. This trait is sealed.
#[allow(private_bounds)]
pub trait CoordinateState: StateArray {}

impl<T: StateArray> CoordinateState for T {}

/// A state that [`CoordinateOps::transform_state`] can convert without a body.
pub trait BodyIndependentState: CoordinateState {}

impl BodyIndependentState for RectangularState {}
impl BodyIndependentState for CylindricalState {}
impl BodyIndependentState for LatitudinalState {}
impl BodyIndependentState for SphericalState {}

/// A rectangular state vector consisting of position and velocity.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct RectangularState {
    pub position: Rectangular,
    pub velocity: Vector3D,
}

impl StateArray for RectangularState {
    const SYSTEM: &'static CStr = c"RECTANGULAR";

    fn from_array([x, y, z, vx, vy, vz]: [SpiceDouble; 6]) -> Self {
        Self {
            position: Rectangular::new(x, y, z),
            velocity: Vector3D([vx, vy, vz]),
        }
    }

    fn into_array(self) -> [SpiceDouble; 6] {
        let Rectangular { x, y, z } = self.position;
        let Vector3D([vx, vy, vz]) = self.velocity;
        [x, y, z, vx, vy, vz]
    }
}

/// Cylindrical position and its time derivatives. Angular rates are in radians per second.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct CylindricalState {
    pub position: Cylindrical,
    pub radius_rate: SpiceDouble,
    pub longitude_rate: SpiceDouble,
    pub z_rate: SpiceDouble,
}

/// Latitudinal position and its time derivatives. Angular rates are in radians per second.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct LatitudinalState {
    pub position: Latitudinal,
    pub radius_rate: SpiceDouble,
    pub longitude_rate: SpiceDouble,
    pub latitude_rate: SpiceDouble,
}

/// Spherical position and its time derivatives. Angular rates are in radians per second.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct SphericalState {
    pub position: Spherical,
    pub radius_rate: SpiceDouble,
    pub colatitude_rate: SpiceDouble,
    pub longitude_rate: SpiceDouble,
}

/// Geodetic position and its time derivatives. Angular rates are in radians per second.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct GeodeticState {
    pub position: Geodetic,
    pub longitude_rate: SpiceDouble,
    pub latitude_rate: SpiceDouble,
    pub altitude_rate: SpiceDouble,
}

/// Planetographic position and its time derivatives. Angular rates are in radians per second.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct PlanetographicState {
    pub position: Planetographic,
    pub longitude_rate: SpiceDouble,
    pub latitude_rate: SpiceDouble,
    pub altitude_rate: SpiceDouble,
}

/// Local range (km), angles (radians), and their rates per second.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct AzElState {
    pub position: AzEl,
    pub range_rate: SpiceDouble,
    pub azimuth_rate: SpiceDouble,
    pub elevation_rate: SpiceDouble,
}

// Keep both array conversions in sync with CSPICE's component order.
macro_rules! state_arrays {
    ($state:ident, $position:ident, $system:literal, [$($field:ident),+], [$($rate:ident),+]) => {
        impl StateArray for $state {
            const SYSTEM: &'static CStr = $system;

            fn from_array([$($field,)+ $($rate),+]: [SpiceDouble; 6]) -> Self {
                Self {
                    position: $position { $($field),+ },
                    $($rate),+
                }
            }

            fn into_array(self) -> [SpiceDouble; 6] {
                [$(self.position.$field,)+ $(self.$rate),+]
            }
        }
    };
}

state_arrays!(
    CylindricalState,
    Cylindrical,
    c"CYLINDRICAL",
    [radius, longitude, z],
    [radius_rate, longitude_rate, z_rate]
);
state_arrays!(
    LatitudinalState,
    Latitudinal,
    c"LATITUDINAL",
    [radius, longitude, latitude],
    [radius_rate, longitude_rate, latitude_rate]
);
state_arrays!(
    SphericalState,
    Spherical,
    c"SPHERICAL",
    [radius, colatitude, longitude],
    [radius_rate, colatitude_rate, longitude_rate]
);
state_arrays!(
    GeodeticState,
    Geodetic,
    c"GEODETIC",
    [longitude, latitude, altitude],
    [longitude_rate, latitude_rate, altitude_rate]
);
state_arrays!(
    PlanetographicState,
    Planetographic,
    c"PLANETOGRAPHIC",
    [longitude, latitude, altitude],
    [longitude_rate, latitude_rate, altitude_rate]
);

impl CoordinateOps {
    /// Convert position and rates within the same reference frame. Angles are in radians.
    ///
    /// If either state is geodetic or planetographic, use [`Self::transform_state_with_body`].
    ///
    /// See [xfmsta_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/xfmsta_c.html).
    ///
    /// ```
    /// use cspice::coordinates::{LatitudinalState, Rectangular, RectangularState};
    /// use cspice::vector::Vector3D;
    /// let spice = cspice::CSpice::acquire();
    /// let rect = RectangularState {
    ///     position: Rectangular::new(7000.0, 0.0, 0.0),
    ///     velocity: Vector3D([0.0, 7.5, 0.0]),
    /// };
    /// let lat = spice.coordinates().transform_state::<LatitudinalState>(rect)?;
    /// # Ok::<(), cspice::SpiceError>(())
    /// ```
    pub fn transform_state<T: BodyIndependentState>(
        &self,
        state: impl BodyIndependentState,
    ) -> Result<T, SpiceError> {
        // CSPICE accepts a blank body when unused but rejects an empty C string.
        self.transform_state_impl(state, c" ")
    }

    /// Convert position and rates within the same reference frame using a body name or decimal ID.
    ///
    /// For geodetic or planetographic conversions, load the body's PCK and use the same
    /// distance units as its radii, normally kilometres. Angles are in radians.
    ///
    /// See [xfmsta_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/xfmsta_c.html).
    pub fn transform_state_with_body<T: CoordinateState>(
        &self,
        state: impl CoordinateState,
        body: impl TryIntoSpiceStr,
    ) -> Result<T, Error> {
        Ok(self.transform_state_impl(state, &body.into_spice_str()?)?)
    }

    fn transform_state_impl<S: CoordinateState, T: CoordinateState>(
        &self,
        state: S,
        body: &CStr,
    ) -> Result<T, SpiceError> {
        let mut input = state.into_array();
        let mut output = [0.0; 6];
        unsafe {
            xfmsta_c(
                input.as_mut_ptr(),
                S::SYSTEM.as_spice_ptr(),
                T::SYSTEM.as_spice_ptr(),
                body.as_spice_ptr(),
                output.as_mut_ptr(),
            )
        };
        get_last_error()?;
        Ok(T::from_array(output))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::cspice_with_test_kernels;
    use crate::CSpice;
    use googletest::prelude::*;
    use std::f64::consts::FRAC_PI_2;

    #[test]
    fn position_and_rates_round_trip() -> Result<(), SpiceError> {
        let spice = CSpice::acquire();
        let input = [3.0, 4.0, 0.0, -4.0, 3.0, 2.0];
        let rect = RectangularState::from_array(input);
        let cyl: CylindricalState = spice.coordinates().transform_state(rect)?;
        assert_that!(cyl.position.radius, near(5.0, 1e-12));
        assert_that!(cyl.radius_rate, near(0.0, 1e-12));
        assert_that!(cyl.longitude_rate, near(1.0, 1e-12));
        assert_that!(cyl.z_rate, near(2.0, 1e-12));

        let lat: LatitudinalState = spice.coordinates().transform_state(cyl)?;
        assert_that!(lat.latitude_rate, near(0.4, 1e-12));
        let sph: SphericalState = spice.coordinates().transform_state(lat)?;
        assert_that!(sph.position.colatitude, near(FRAC_PI_2, 1e-12));
        assert_that!(sph.colatitude_rate, near(-0.4, 1e-12));
        assert_that!(sph.longitude_rate, near(1.0, 1e-12));

        let result: RectangularState = spice.coordinates().transform_state(sph)?;
        for (actual, expected) in result.into_array().into_iter().zip(input) {
            assert_that!(actual, near(expected, 1e-12));
        }
        Ok(())
    }

    #[test]
    fn mars_longitude_and_rate() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let input = [0.0, 3500.0, 0.0, -3.5, 0.0, 1.0];
        let rect = RectangularState::from_array(input);
        let geo: GeodeticState = spice
            .coordinates()
            .transform_state_with_body(rect, "MARS")?;
        assert_that!(geo.position.longitude, near(FRAC_PI_2, 1e-12));
        assert_that!(geo.position.altitude, near(103.81, 1e-9));
        assert_that!(geo.longitude_rate, near(0.001, 1e-12));

        let pgr: PlanetographicState =
            spice.coordinates().transform_state_with_body(geo, c"499")?;
        assert_that!(pgr.position.longitude, near(3.0 * FRAC_PI_2, 1e-12));
        assert_that!(pgr.longitude_rate, near(-0.001, 1e-12));

        let result: RectangularState =
            spice.coordinates().transform_state_with_body(pgr, "MARS")?;
        for (actual, expected) in result.into_array().into_iter().zip(input) {
            assert_that!(actual, near(expected, 1e-9));
        }
        Ok(())
    }
}
