//! Functions for converting between different types of coordinates.
use cspice_sys::{azlrec_c, recazl_c, reclat_c, recrad_c, SpiceBoolean, SpiceDouble};
use derive_more::Into;
use std::marker::PhantomData;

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

/// Coordinate conversions available through [`crate::CSpice::coordinates`].
pub struct CoordinateOps(pub(crate) PhantomData<*mut ()>);

impl CoordinateOps {
    /// See [recazl_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/recazl_c.html)
    pub fn rect_to_azel(
        &self,
        rect: Rectangular,
        azimuth_counterclockwise: bool,
        elevation_positive_z: bool,
    ) -> AzEl {
        let mut rect: [SpiceDouble; 3] = rect.into();
        let mut az_el = AzEl::default();
        unsafe {
            recazl_c(
                rect.as_mut_ptr(),
                azimuth_counterclockwise as SpiceBoolean,
                elevation_positive_z as SpiceBoolean,
                &mut az_el.range,
                &mut az_el.az,
                &mut az_el.el,
            )
        };
        az_el
    }

    /// See [azlrec_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/azlrec_c.html)
    pub fn azel_to_rect(
        &self,
        azel: AzEl,
        azimuth_counterclockwise: bool,
        elevation_positive_z: bool,
    ) -> Rectangular {
        let mut rect = [0.0f64; 3];
        unsafe {
            azlrec_c(
                azel.range,
                azel.az,
                azel.el,
                azimuth_counterclockwise as SpiceBoolean,
                elevation_positive_z as SpiceBoolean,
                rect.as_mut_ptr(),
            )
        };
        rect.into()
    }

    /// See [recrad_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/recrad_c.html).
    pub fn rect_to_radec(&self, rect: Rectangular) -> RaDec {
        let mut rect: [SpiceDouble; 3] = rect.into();
        let mut ra_dec = RaDec::default();
        unsafe {
            recrad_c(
                rect.as_mut_ptr(),
                &mut ra_dec.range,
                &mut ra_dec.ra,
                &mut ra_dec.dec,
            )
        };
        ra_dec
    }

    /// See [reclat_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/reclat_c.html).
    pub fn rect_to_latitudinal(&self, rect: Rectangular) -> Latitudinal {
        let mut rect: [SpiceDouble; 3] = rect.into();
        let mut lat = Latitudinal::default();
        unsafe {
            reclat_c(
                rect.as_mut_ptr(),
                &mut lat.radius,
                &mut lat.longitude,
                &mut lat.latitude,
            )
        };
        lat
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CSpice;

    #[test]
    fn rectangular_to_angular_coordinates() {
        let spice = CSpice::acquire();
        let rect = Rectangular::from([0.0, -1.0, 1.0]);
        let radec = spice.coordinates().rect_to_radec(rect);
        let lat = spice.coordinates().rect_to_latitudinal(rect);
        assert!((radec.range - 2.0_f64.sqrt()).abs() < EPSILON);
        assert!((radec.ra - 270.0_f64.to_radians()).abs() < EPSILON);
        assert!((radec.dec - 45.0_f64.to_radians()).abs() < EPSILON);
        assert!((lat.radius - radec.range).abs() < EPSILON);
        assert!((lat.longitude - (-90.0_f64).to_radians()).abs() < EPSILON);
        assert!((lat.latitude - radec.dec).abs() < EPSILON);
    }

    const EPSILON: f64 = 1e-3;

    // Test data comes from NAIF website https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/recazl_c.html
    const TEST_DATA_F_F: [[SpiceDouble; 6]; 11] = [
        [0.000, 0.000, 0.000, 0.000, 0.000, 0.000],
        [1.000, 0.000, 0.000, 1.000, 0.000, 0.000],
        [0.000, 1.000, 0.000, 1.000, 270.000, 0.000],
        [0.000, 0.000, 1.000, 1.000, 0.000, -90.000],
        [-1.000, 0.000, 0.000, 1.000, 180.000, 0.000],
        [0.000, -1.000, 0.000, 1.000, 90.000, 0.000],
        [0.000, 0.000, -1.000, 1.000, 0.000, 90.000],
        [1.000, 1.000, 0.000, 1.414, 315.000, 0.000],
        [1.000, 0.000, 1.000, 1.414, 0.000, -45.000],
        [0.000, 1.000, 1.000, 1.414, 270.000, -45.000],
        [1.000, 1.000, 1.000, 1.732, 315.000, -35.264],
    ];

    const TEST_DATA_F_T: [[SpiceDouble; 6]; 11] = [
        [0.000, 0.000, 0.000, 0.000, 0.000, 0.000],
        [1.000, 0.000, 0.000, 1.000, 0.000, 0.000],
        [0.000, 1.000, 0.000, 1.000, 270.000, 0.000],
        [0.000, 0.000, 1.000, 1.000, 0.000, 90.000],
        [-1.000, 0.000, 0.000, 1.000, 180.000, 0.000],
        [0.000, -1.000, 0.000, 1.000, 90.000, 0.000],
        [0.000, 0.000, -1.000, 1.000, 0.000, -90.000],
        [1.000, 1.000, 0.000, 1.414, 315.000, 0.000],
        [1.000, 0.000, 1.000, 1.414, 0.000, 45.000],
        [0.000, 1.000, 1.000, 1.414, 270.000, 45.000],
        [1.000, 1.000, 1.000, 1.732, 315.000, 35.264],
    ];

    const TEST_DATA_T_F: [[SpiceDouble; 6]; 11] = [
        [0.000, 0.000, 0.000, 0.000, 0.000, 0.000],
        [1.000, 0.000, 0.000, 1.000, 0.000, 0.000],
        [0.000, 1.000, 0.000, 1.000, 90.000, 0.000],
        [0.000, 0.000, 1.000, 1.000, 0.000, -90.000],
        [-1.000, 0.000, 0.000, 1.000, 180.000, 0.000],
        [0.000, -1.000, 0.000, 1.000, 270.000, 0.000],
        [0.000, 0.000, -1.000, 1.000, 0.000, 90.000],
        [1.000, 1.000, 0.000, 1.414, 45.000, 0.000],
        [1.000, 0.000, 1.000, 1.414, 0.000, -45.000],
        [0.000, 1.000, 1.000, 1.414, 90.000, -45.000],
        [1.000, 1.000, 1.000, 1.732, 45.000, -35.264],
    ];

    const TEST_DATA_T_T: [[SpiceDouble; 6]; 11] = [
        [0.000, 0.000, 0.000, 0.000, 0.000, 0.000],
        [1.000, 0.000, 0.000, 1.000, 0.000, 0.000],
        [0.000, 1.000, 0.000, 1.000, 90.000, 0.000],
        [0.000, 0.000, 1.000, 1.000, 0.000, 90.000],
        [-1.000, 0.000, 0.000, 1.000, 180.000, 0.000],
        [0.000, -1.000, 0.000, 1.000, 270.000, 0.000],
        [0.000, 0.000, -1.000, 1.000, 0.000, -90.000],
        [1.000, 1.000, 0.000, 1.414, 45.000, 0.000],
        [1.000, 0.000, 1.000, 1.414, 0.000, 45.000],
        [0.000, 1.000, 1.000, 1.414, 90.000, 45.000],
        [1.000, 1.000, 1.000, 1.732, 45.000, 35.264],
    ];

    #[test]
    fn test_azel_rect_conversion() {
        azel_rect_conversion(&TEST_DATA_F_F, false, false);
        azel_rect_conversion(&TEST_DATA_F_T, false, true);
        azel_rect_conversion(&TEST_DATA_T_F, true, false);
        azel_rect_conversion(&TEST_DATA_T_T, true, true);
    }

    fn azel_rect_conversion(
        test_data: &[[f64; 6]; 11],
        azimuth_counterclockwise: bool,
        elevation_positive_z: bool,
    ) {
        let spice = CSpice::acquire();
        for test in test_data.iter() {
            let azel = AzEl {
                range: test[3],
                az: test[4].to_radians(),
                el: test[5].to_radians(),
            };
            let rect = spice.coordinates().azel_to_rect(
                azel,
                azimuth_counterclockwise,
                elevation_positive_z,
            );
            assert!((rect.x - test[0]).abs() < EPSILON);
            assert!((rect.y - test[1]).abs() < EPSILON);
            assert!((rect.z - test[2]).abs() < EPSILON);
            let azel_ = spice.coordinates().rect_to_azel(
                rect,
                azimuth_counterclockwise,
                elevation_positive_z,
            );
            assert!((azel_.range - test[3]).abs() < EPSILON);
            assert!((azel_.az - test[4].to_radians()).abs() < EPSILON);
            assert!((azel_.el - test[5].to_radians()).abs() < EPSILON);
        }
    }
}
