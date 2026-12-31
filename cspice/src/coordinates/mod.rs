//! Functions for converting between different types of coordinates.
use crate::common::SpiceArray;
use cspice_sys::SpiceDouble;
use derive_more::Constructor;
use std::marker::PhantomData;

mod component;
mod jacobian;
mod position;
mod state;

pub use component::CoordinateComponent;
pub use jacobian::Jacobian;
pub(crate) use state::StateArray;
pub use state::{
    AzElState, BodyIndependentState, CoordinateState, CylindricalState, GeodeticState,
    LatitudinalState, PlanetographicState, RectangularState, SphericalState,
};

/// Rectangular coordinates in Cartesian (x, y, z) order.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Constructor)]
#[allow(clippy::redundant_field_names)] // Constructor generates `x: x`, etc.
pub struct Rectangular {
    pub x: SpiceDouble,
    pub y: SpiceDouble,
    pub z: SpiceDouble,
}

// SAFETY: Three consecutive doubles in Cartesian order.
unsafe impl SpiceArray<3> for Rectangular {}

impl Rectangular {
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

/// Planetocentric longitude and latitude in radians, without a radius.
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct LongitudeLatitude {
    pub longitude: SpiceDouble,
    pub latitude: SpiceDouble,
}

// SAFETY: Two consecutive doubles in longitude, latitude order.
unsafe impl SpiceArray<2> for LongitudeLatitude {}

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

impl Spheroid {
    /// Creates a spheroid from positive equatorial and polar radii in the same units.
    ///
    /// See the definition of flattening `f` in [georec_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/georec_c.html#Detailed_Input).
    pub const fn from_radii(equatorial_radius: SpiceDouble, polar_radius: SpiceDouble) -> Self {
        Self {
            equatorial_radius,
            flattening: (equatorial_radius - polar_radius) / equatorial_radius,
        }
    }
}

/// Coordinate conversions available through [`crate::CSpice::coordinates`].
pub struct CoordinateOps(pub(crate) PhantomData<*mut ()>);
