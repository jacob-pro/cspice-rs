//! Functions for converting between different types of coordinates.
use cspice_sys::SpiceDouble;
use std::marker::PhantomData;

mod jacobian;
mod position;
mod state;

pub use jacobian::Jacobian;
pub(crate) use state::StateArray;
pub use state::{
    AzElState, BodyIndependentState, CoordinateState, CylindricalState, GeodeticState,
    LatitudinalState, PlanetographicState, RectangularState, SphericalState,
};

/// Rectangular coordinates
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Rectangular {
    pub x: SpiceDouble,
    pub y: SpiceDouble,
    pub z: SpiceDouble,
}

impl Rectangular {
    /// Construct a position from its Cartesian components.
    pub const fn new(x: SpiceDouble, y: SpiceDouble, z: SpiceDouble) -> Self {
        // X, Y, Z have a conventional order so positional arguments are unambiguous.
        Self { x, y, z }
    }

    pub(crate) fn from_array([x, y, z]: [SpiceDouble; 3]) -> Self {
        Self::new(x, y, z)
    }

    pub(crate) fn into_array(self) -> [SpiceDouble; 3] {
        [self.x, self.y, self.z]
    }
}

/// Range, azimuth, and elevation
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct AzEl {
    pub range: SpiceDouble,
    pub az: SpiceDouble,
    pub el: SpiceDouble,
}

/// Range, right ascension, and declination.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct RaDec {
    pub range: SpiceDouble,
    pub ra: SpiceDouble,
    pub dec: SpiceDouble,
}

/// Latitudinal coordinates.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Latitudinal {
    pub radius: SpiceDouble,
    pub longitude: SpiceDouble,
    pub latitude: SpiceDouble,
}

/// Spherical coordinates with colatitude measured from the positive Z-axis.
/// Both angles are in radians.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Spherical {
    pub radius: SpiceDouble,
    pub colatitude: SpiceDouble,
    pub longitude: SpiceDouble,
}

/// Cylindrical coordinates with radius measured from the Z-axis,
/// longitude in radians and signed height above the XY plane.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Cylindrical {
    pub radius: SpiceDouble,
    pub longitude: SpiceDouble,
    pub z: SpiceDouble,
}

/// Geodetic longitude and latitude in radians, with altitude measured along
/// the surface normal in the same units as the spheroid's equatorial radius.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Geodetic {
    pub longitude: SpiceDouble,
    pub latitude: SpiceDouble,
    pub altitude: SpiceDouble,
}

/// Planetographic longitude and latitude in radians, with altitude in the
/// units of the equatorial radius. The body's longitude convention determines
/// whether longitude increases eastward or westward.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Planetographic {
    pub longitude: SpiceDouble,
    pub latitude: SpiceDouble,
    pub altitude: SpiceDouble,
}

/// Reference spheroid with a positive equatorial radius and flattening less than one.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Spheroid {
    pub equatorial_radius: SpiceDouble,
    /// Flattening coefficient `(equatorial_radius - polar_radius) / equatorial_radius`.
    pub flattening: SpiceDouble,
}

/// Coordinate conversions available through [`crate::CSpice::coordinates`].
pub struct CoordinateOps(pub(crate) PhantomData<*mut ()>);
