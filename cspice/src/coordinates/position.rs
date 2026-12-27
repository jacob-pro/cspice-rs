//! Position conversions between coordinate systems.
use super::{
    AzEl, CoordinateOps, Geodetic, Latitudinal, Planetographic, RaDec, Rectangular, Spheroid,
};
use crate::error::get_last_error;
use crate::string::{CStrExt, TryIntoSpiceStr};
use crate::{Error, SpiceError};
use cspice_sys::{
    azlrec_c, georec_c, latrec_c, pgrrec_c, radrec_c, recazl_c, recgeo_c, reclat_c, recpgr_c,
    recrad_c, srfrec_c, SpiceBoolean, SpiceDouble, SpiceInt,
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

    /// Convert a body-fixed position to geodetic coordinates on the reference spheroid.
    ///
    /// See [recgeo_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/recgeo_c.html).
    pub fn rect_to_geodetic(
        &self,
        rect: Rectangular,
        spheroid: Spheroid,
    ) -> Result<Geodetic, SpiceError> {
        let mut rect: [SpiceDouble; 3] = rect.into();
        let mut geo = Geodetic::default();
        unsafe {
            recgeo_c(
                rect.as_mut_ptr(),
                spheroid.equatorial_radius,
                spheroid.flattening,
                &mut geo.longitude,
                &mut geo.latitude,
                &mut geo.altitude,
            )
        };
        get_last_error()?;
        Ok(geo)
    }

    /// Convert geodetic coordinates to a body-fixed position in the units of the equatorial radius.
    ///
    /// See [georec_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/georec_c.html).
    pub fn geodetic_to_rect(
        &self,
        geodetic: Geodetic,
        spheroid: Spheroid,
    ) -> Result<Rectangular, SpiceError> {
        let mut rect = [0.0; 3];
        unsafe {
            georec_c(
                geodetic.longitude,
                geodetic.latitude,
                geodetic.altitude,
                spheroid.equatorial_radius,
                spheroid.flattening,
                rect.as_mut_ptr(),
            )
        };
        get_last_error()?;
        Ok(rect.into())
    }

    /// Convert a body-fixed position to planetographic coordinates.
    /// CSPICE uses the body name or decimal ID and kernel data to determine longitude direction.
    ///
    /// See [recpgr_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/recpgr_c.html).
    pub fn rect_to_planetographic(
        &self,
        body: impl TryIntoSpiceStr,
        rect: Rectangular,
        spheroid: Spheroid,
    ) -> Result<Planetographic, Error> {
        let mut rect: [SpiceDouble; 3] = rect.into();
        let mut pgr = Planetographic::default();
        unsafe {
            recpgr_c(
                body.into_spice_str()?.as_spice_ptr(),
                rect.as_mut_ptr(),
                spheroid.equatorial_radius,
                spheroid.flattening,
                &mut pgr.longitude,
                &mut pgr.latitude,
                &mut pgr.altitude,
            )
        };
        get_last_error()?;
        Ok(pgr)
    }

    /// Convert planetographic coordinates to a body-fixed position.
    /// CSPICE uses the body name or decimal ID and kernel data to determine longitude direction.
    ///
    /// See [pgrrec_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/pgrrec_c.html).
    pub fn planetographic_to_rect(
        &self,
        body: impl TryIntoSpiceStr,
        planetographic: Planetographic,
        spheroid: Spheroid,
    ) -> Result<Rectangular, Error> {
        let mut rect = [0.0; 3];
        unsafe {
            pgrrec_c(
                body.into_spice_str()?.as_spice_ptr(),
                planetographic.longitude,
                planetographic.latitude,
                planetographic.altitude,
                spheroid.equatorial_radius,
                spheroid.flattening,
                rect.as_mut_ptr(),
            )
        };
        get_last_error()?;
        Ok(rect.into())
    }

    /// Locate a point on the body's triaxial ellipsoid using planetocentric angles in radians.
    /// Longitude increases from +X toward +Y. The kernel pool supplies the body's three radii.
    ///
    /// See [srfrec_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/srfrec_c.html).
    pub fn surface_to_rect(
        &self,
        body: SpiceInt,
        longitude: SpiceDouble,
        latitude: SpiceDouble,
    ) -> Result<Rectangular, SpiceError> {
        let mut rect = [0.0; 3];
        unsafe { srfrec_c(body, longitude, latitude, rect.as_mut_ptr()) };
        get_last_error()?;
        Ok(rect.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::cspice_with_test_kernels;
    use crate::CSpice;
    use googletest::prelude::*;

    #[test]
    fn mars_planetographic_coordinates() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let mut values = [0.0; 3];
        let radii = spice.bodies().constants(499, "RADII", &mut values)?;
        let mars = Spheroid {
            equatorial_radius: radii[0],
            flattening: (radii[0] - radii[2]) / radii[0],
        };

        // NAIF pgrrec_c example, with west-positive longitude.
        let point = Planetographic {
            longitude: 90.0_f64.to_radians(),
            latitude: 45.0_f64.to_radians(),
            altitude: 300.0,
        };
        let rect = spice
            .coordinates()
            .planetographic_to_rect("MARS", point, mars)?;
        assert_that!(rect.x, near(0.0, 1e-9));
        assert_that!(rect.y, near(-2620.678914818178, 1e-9));
        assert_that!(rect.z, near(2592.408908856967, 1e-9));

        let result = spice
            .coordinates()
            .rect_to_planetographic("499", rect, mars)?;
        assert_that!(result.longitude, near(point.longitude, 1e-12));
        assert_that!(result.latitude, near(point.latitude, 1e-12));
        assert_that!(result.altitude, near(point.altitude, 1e-9));
        Ok(())
    }

    #[test]
    fn ellipsoid_surface_positions() -> Result<(), SpiceError> {
        let spice = cspice_with_test_kernels();
        // NAIF srfrec_c angles with Earth radii from pck00011.tpc.
        let earth = spice.coordinates().surface_to_rect(
            399,
            100.0_f64.to_radians(),
            (-35.0_f64).to_radians(),
        )?;
        assert_that!(earth.x, near(-906.249195, 1e-6));
        assert_that!(earth.y, near(5139.594582, 1e-6));
        assert_that!(earth.z, near(-3654.299896, 1e-6));

        let phobos = spice
            .coordinates()
            .surface_to_rect(401, std::f64::consts::FRAC_PI_2, 0.0)?;
        assert_that!(phobos.y, near(11.4, 1e-12));
        Ok(())
    }

    #[test]
    fn earth_geodetic_coordinates() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let mut values = [0.0; 3];
        let radii = spice.bodies().constants(399, "RADII", &mut values)?;
        let earth = Spheroid {
            equatorial_radius: radii[0],
            flattening: (radii[0] - radii[2]) / radii[0],
        };

        // NAIF georec_c and recgeo_c examples, in degrees and kilometres.
        let surface = Geodetic {
            longitude: 118.0_f64.to_radians(),
            latitude: 30.0_f64.to_radians(),
            altitude: 0.0,
        };
        let rect = spice.coordinates().geodetic_to_rect(surface, earth)?;
        assert_that!(rect.x, near(-2595.359123, 1e-6));
        assert_that!(rect.y, near(4881.160589, 1e-6));
        assert_that!(rect.z, near(3170.373523, 1e-6));

        // Earth's default planetographic longitude increases eastward.
        let pgr = spice
            .coordinates()
            .rect_to_planetographic("EARTH", rect, earth)?;
        assert_that!(pgr.longitude, near(surface.longitude, 1e-12));

        let point = Rectangular::from([-2541.748162, 4780.333036, 3360.428190]);
        let geo = spice.coordinates().rect_to_geodetic(point, earth)?;
        assert_that!(geo.longitude.to_degrees(), near(118.0, 1e-6));
        assert_that!(geo.latitude.to_degrees(), near(31.999957, 1e-6));
        assert_that!(geo.altitude, near(0.001916, 1e-6));

        let result = spice.coordinates().geodetic_to_rect(geo, earth)?;
        assert_that!(result.x, near(point.x, 1e-9));
        assert_that!(result.y, near(point.y, 1e-9));
        assert_that!(result.z, near(point.z, 1e-9));
        Ok(())
    }

    #[test]
    fn invalid_spheroid_parameters() {
        let spice = CSpice::acquire();
        let invalid_radius = Spheroid {
            equatorial_radius: 0.0,
            flattening: 0.0,
        };
        let error = spice
            .coordinates()
            .rect_to_geodetic(Rectangular::default(), invalid_radius)
            .unwrap_err();
        assert_eq!(error.short_message, "SPICE(VALUEOUTOFRANGE)");

        let invalid_flattening = Spheroid {
            equatorial_radius: 1.0,
            flattening: 1.0,
        };
        let error = spice
            .coordinates()
            .geodetic_to_rect(Geodetic::default(), invalid_flattening)
            .unwrap_err();
        assert_eq!(error.short_message, "SPICE(VALUEOUTOFRANGE)");
    }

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
