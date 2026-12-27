//! Position conversions between coordinate systems.
use super::{AzEl, CoordinateOps, Latitudinal, RaDec, Rectangular};
use cspice_sys::{
    azlrec_c, latrec_c, radrec_c, recazl_c, reclat_c, recrad_c, SpiceBoolean, SpiceDouble,
};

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

    /// Convert range, right ascension and declination to rectangular coordinates.
    /// Both angles are in radians.
    ///
    /// See [radrec_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/radrec_c.html).
    pub fn radec_to_rect(&self, radec: RaDec) -> Rectangular {
        let mut rect = [0.0; 3];
        unsafe { radrec_c(radec.range, radec.ra, radec.dec, rect.as_mut_ptr()) };
        rect.into()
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

    /// Convert radius, longitude and latitude to rectangular coordinates.
    /// Both angles are in radians.
    ///
    /// See [latrec_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/latrec_c.html).
    pub fn latitudinal_to_rect(&self, lat: Latitudinal) -> Rectangular {
        let mut rect = [0.0; 3];
        unsafe { latrec_c(lat.radius, lat.longitude, lat.latitude, rect.as_mut_ptr()) };
        rect.into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CSpice;
    use googletest::prelude::*;

    #[test]
    fn rectangular_to_angular_coordinates() {
        let spice = CSpice::acquire();
        let rect = Rectangular::from([0.0, -1.0, 1.0]);
        let radec = spice.coordinates().rect_to_radec(rect);
        let lat = spice.coordinates().rect_to_latitudinal(rect);
        assert_that!(radec.range, near(2.0_f64.sqrt(), EPSILON));
        assert_that!(radec.ra, near(270.0_f64.to_radians(), EPSILON));
        assert_that!(radec.dec, near(45.0_f64.to_radians(), EPSILON));
        assert_that!(lat.radius, near(radec.range, EPSILON));
        assert_that!(lat.longitude, near((-90.0_f64).to_radians(), EPSILON));
        assert_that!(lat.latitude, near(radec.dec, EPSILON));
    }

    #[test]
    fn angular_coordinates_round_trip() {
        let spice = CSpice::acquire();
        for xyz in [[1.0, -2.0, -3.0], [0.0, 0.0, 2.0], [0.0; 3]] {
            let rect = Rectangular::from(xyz);
            let radec = spice.coordinates().rect_to_radec(rect);
            let lat = spice.coordinates().rect_to_latitudinal(rect);
            for result in [
                spice.coordinates().radec_to_rect(radec),
                spice.coordinates().latitudinal_to_rect(lat),
            ] {
                assert_that!(result.x, near(rect.x, 1e-12));
                assert_that!(result.y, near(rect.y, 1e-12));
                assert_that!(result.z, near(rect.z, 1e-12));
            }
        }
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
            assert_that!(rect.x, near(test[0], EPSILON));
            assert_that!(rect.y, near(test[1], EPSILON));
            assert_that!(rect.z, near(test[2], EPSILON));
            let azel_ = spice.coordinates().rect_to_azel(
                rect,
                azimuth_counterclockwise,
                elevation_positive_z,
            );
            assert_that!(azel_.range, near(test[3], EPSILON));
            assert_that!(azel_.az, near(test[4].to_radians(), EPSILON));
            assert_that!(azel_.el, near(test[5].to_radians(), EPSILON));
        }
    }
}
