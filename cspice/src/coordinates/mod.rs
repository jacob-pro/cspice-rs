//! Functions for converting between different types of coordinates.
use cspice_sys::SpiceDouble;
use derive_more::Into;
use std::marker::PhantomData;

mod position;
mod state;

pub use state::RectangularState;

/// Rectangular coordinates
#[repr(C)]
#[derive(Copy, Clone, Debug, Default, PartialEq, Into)]
pub struct Rectangular {
    pub x: SpiceDouble,
    pub y: SpiceDouble,
    pub z: SpiceDouble,
}

impl From<[SpiceDouble; 3]> for Rectangular {
    fn from(rect: [SpiceDouble; 3]) -> Self {
        Rectangular {
            x: rect[0],
            y: rect[1],
            z: rect[2],
        }
    }
}

impl From<Rectangular> for [SpiceDouble; 3] {
    fn from(rect: Rectangular) -> Self {
        [rect.x, rect.y, rect.z]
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
