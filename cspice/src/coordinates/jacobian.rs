//! Jacobian matrices for converting rates between coordinate systems.
use super::{
    AzEl, CoordinateOps, Cylindrical, Geodetic, Latitudinal, Planetographic, Rectangular,
    Spherical, Spheroid,
};
use crate::error::get_last_error;
use crate::string::{CStrExt, TryIntoSpiceStr};
use crate::{Error, SpiceError};
use cspice_sys::{
    dazldr_c, dcyldr_c, dgeodr_c, dlatdr_c, dpgrdr_c, drdazl_c, drdcyl_c, drdgeo_c, drdlat_c,
    drdpgr_c, drdsph_c, dsphdr_c, SpiceBoolean, SpiceDouble,
};
use derive_more::{Deref, DerefMut, From, Into};

/// Partial derivatives of output coordinates (rows) with respect to input coordinates
/// (columns), in the field order of the corresponding position types. Angles are in radians.
/// Multiplying by the input rate column gives the output rates at the supplied position.
#[derive(Copy, Clone, Debug, PartialEq, From, Into, Deref, DerefMut)]
pub struct Jacobian(pub [[SpiceDouble; 3]; 3]);

impl CoordinateOps {
    /// See [dazldr_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dazldr_c.html).
    pub fn rect_to_azel_jacobian(
        &self,
        rect: Rectangular,
        azimuth_counterclockwise: bool,
        elevation_positive_z: bool,
    ) -> Result<Jacobian, SpiceError> {
        let mut jacobian = Jacobian([[0.0; 3]; 3]);
        unsafe {
            dazldr_c(
                rect.x,
                rect.y,
                rect.z,
                azimuth_counterclockwise as SpiceBoolean,
                elevation_positive_z as SpiceBoolean,
                jacobian.as_mut_ptr(),
            )
        };
        get_last_error()?;
        Ok(jacobian)
    }

    /// See [drdazl_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/drdazl_c.html).
    pub fn azel_to_rect_jacobian(
        &self,
        azel: AzEl,
        azimuth_counterclockwise: bool,
        elevation_positive_z: bool,
    ) -> Result<Jacobian, SpiceError> {
        let mut jacobian = Jacobian([[0.0; 3]; 3]);
        unsafe {
            drdazl_c(
                azel.range,
                azel.az,
                azel.el,
                azimuth_counterclockwise as SpiceBoolean,
                elevation_positive_z as SpiceBoolean,
                jacobian.as_mut_ptr(),
            )
        };
        get_last_error()?;
        Ok(jacobian)
    }

    /// See [dlatdr_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dlatdr_c.html).
    pub fn rect_to_latitudinal_jacobian(&self, rect: Rectangular) -> Result<Jacobian, SpiceError> {
        let mut jacobian = Jacobian([[0.0; 3]; 3]);
        unsafe { dlatdr_c(rect.x, rect.y, rect.z, jacobian.as_mut_ptr()) };
        get_last_error()?;
        Ok(jacobian)
    }

    /// See [drdlat_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/drdlat_c.html).
    pub fn latitudinal_to_rect_jacobian(&self, lat: Latitudinal) -> Jacobian {
        let mut jacobian = Jacobian([[0.0; 3]; 3]);
        unsafe {
            drdlat_c(
                lat.radius,
                lat.longitude,
                lat.latitude,
                jacobian.as_mut_ptr(),
            )
        };
        jacobian
    }

    /// See [dsphdr_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dsphdr_c.html).
    pub fn rect_to_spherical_jacobian(&self, rect: Rectangular) -> Result<Jacobian, SpiceError> {
        let mut jacobian = Jacobian([[0.0; 3]; 3]);
        unsafe { dsphdr_c(rect.x, rect.y, rect.z, jacobian.as_mut_ptr()) };
        get_last_error()?;
        Ok(jacobian)
    }

    /// See [drdsph_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/drdsph_c.html).
    pub fn spherical_to_rect_jacobian(&self, sph: Spherical) -> Jacobian {
        let mut jacobian = Jacobian([[0.0; 3]; 3]);
        unsafe {
            drdsph_c(
                sph.radius,
                sph.colatitude,
                sph.longitude,
                jacobian.as_mut_ptr(),
            )
        };
        jacobian
    }

    /// See [dcyldr_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dcyldr_c.html).
    pub fn rect_to_cylindrical_jacobian(&self, rect: Rectangular) -> Result<Jacobian, SpiceError> {
        let mut jacobian = Jacobian([[0.0; 3]; 3]);
        unsafe { dcyldr_c(rect.x, rect.y, rect.z, jacobian.as_mut_ptr()) };
        get_last_error()?;
        Ok(jacobian)
    }

    /// See [drdcyl_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/drdcyl_c.html).
    pub fn cylindrical_to_rect_jacobian(&self, cyl: Cylindrical) -> Jacobian {
        let mut jacobian = Jacobian([[0.0; 3]; 3]);
        unsafe { drdcyl_c(cyl.radius, cyl.longitude, cyl.z, jacobian.as_mut_ptr()) };
        jacobian
    }

    /// See [dgeodr_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dgeodr_c.html).
    pub fn rect_to_geodetic_jacobian(
        &self,
        rect: Rectangular,
        spheroid: Spheroid,
    ) -> Result<Jacobian, SpiceError> {
        let mut jacobian = Jacobian([[0.0; 3]; 3]);
        unsafe {
            dgeodr_c(
                rect.x,
                rect.y,
                rect.z,
                spheroid.equatorial_radius,
                spheroid.flattening,
                jacobian.as_mut_ptr(),
            )
        };
        get_last_error()?;
        Ok(jacobian)
    }

    /// See [drdgeo_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/drdgeo_c.html).
    pub fn geodetic_to_rect_jacobian(
        &self,
        geodetic: Geodetic,
        spheroid: Spheroid,
    ) -> Result<Jacobian, SpiceError> {
        let mut jacobian = Jacobian([[0.0; 3]; 3]);
        unsafe {
            drdgeo_c(
                geodetic.longitude,
                geodetic.latitude,
                geodetic.altitude,
                spheroid.equatorial_radius,
                spheroid.flattening,
                jacobian.as_mut_ptr(),
            )
        };
        get_last_error()?;
        Ok(jacobian)
    }

    /// See [dpgrdr_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/dpgrdr_c.html).
    pub fn rect_to_planetographic_jacobian(
        &self,
        body: impl TryIntoSpiceStr,
        rect: Rectangular,
        spheroid: Spheroid,
    ) -> Result<Jacobian, Error> {
        let mut jacobian = Jacobian([[0.0; 3]; 3]);
        unsafe {
            dpgrdr_c(
                body.into_spice_str()?.as_spice_ptr(),
                rect.x,
                rect.y,
                rect.z,
                spheroid.equatorial_radius,
                spheroid.flattening,
                jacobian.as_mut_ptr(),
            )
        };
        get_last_error()?;
        Ok(jacobian)
    }

    /// See [drdpgr_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/drdpgr_c.html).
    pub fn planetographic_to_rect_jacobian(
        &self,
        body: impl TryIntoSpiceStr,
        planetographic: Planetographic,
        spheroid: Spheroid,
    ) -> Result<Jacobian, Error> {
        let mut jacobian = Jacobian([[0.0; 3]; 3]);
        unsafe {
            drdpgr_c(
                body.into_spice_str()?.as_spice_ptr(),
                planetographic.longitude,
                planetographic.latitude,
                planetographic.altitude,
                spheroid.equatorial_radius,
                spheroid.flattening,
                jacobian.as_mut_ptr(),
            )
        };
        get_last_error()?;
        Ok(jacobian)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::cspice_with_test_kernels;
    use crate::CSpice;
    use googletest::prelude::*;

    fn assert_inverse(forward: Jacobian, reverse: Jacobian) {
        for (i, row) in reverse.iter().enumerate() {
            for j in 0..3 {
                let product: f64 = (0..3).map(|k| row[k] * forward[k][j]).sum();
                let expected = if i == j { 1.0 } else { 0.0 };
                assert_that!(product, near(expected, 1e-12));
            }
        }
    }

    #[test]
    fn angular_jacobians() -> Result<(), SpiceError> {
        let spice = CSpice::acquire();
        let rect = Rectangular::new(3.0, 4.0, -2.0);
        let cyl = spice.coordinates().rect_to_cylindrical(rect);
        let forward = spice.coordinates().rect_to_cylindrical_jacobian(rect)?;
        // The first row gives the radius gradient, the second the longitude gradient.
        assert_that!(forward[0][1], near(0.8, 1e-12));
        assert_that!(forward[1][0], near(-0.16, 1e-12));
        assert_inverse(
            forward,
            spice.coordinates().cylindrical_to_rect_jacobian(cyl),
        );

        let lat = spice.coordinates().rect_to_latitudinal(rect);
        assert_inverse(
            spice.coordinates().rect_to_latitudinal_jacobian(rect)?,
            spice.coordinates().latitudinal_to_rect_jacobian(lat),
        );
        let sph = spice.coordinates().rect_to_spherical(rect);
        assert_inverse(
            spice.coordinates().rect_to_spherical_jacobian(rect)?,
            spice.coordinates().spherical_to_rect_jacobian(sph),
        );
        Ok(())
    }

    #[test]
    fn azel_conventions() -> Result<(), SpiceError> {
        let spice = CSpice::acquire();
        let rect = Rectangular::new(3.0, 4.0, 0.0);
        for (ccw, positive_z) in [(true, true), (true, false), (false, true), (false, false)] {
            let azel = spice.coordinates().rect_to_azel(rect, ccw, positive_z);
            let forward = spice
                .coordinates()
                .rect_to_azel_jacobian(rect, ccw, positive_z)?;
            assert_that!(forward[1][0], near(if ccw { -0.16 } else { 0.16 }, 1e-12));
            assert_that!(
                forward[2][2],
                near(if positive_z { 0.2 } else { -0.2 }, 1e-12)
            );
            assert_inverse(
                forward,
                spice
                    .coordinates()
                    .azel_to_rect_jacobian(azel, ccw, positive_z)?,
            );
        }
        Ok(())
    }

    #[test]
    fn mars_jacobians() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let mut values = [0.0; 3];
        let radii = spice.bodies().constants(499, "RADII", &mut values)?;
        let mars = Spheroid {
            equatorial_radius: radii[0],
            flattening: (radii[0] - radii[2]) / radii[0],
        };
        let rect = Rectangular::new(2100.0, 2800.0, 1200.0);
        let geo = spice.coordinates().rect_to_geodetic(rect, mars)?;
        let pgr = spice
            .coordinates()
            .rect_to_planetographic("MARS", rect, mars)?;
        let east = spice.coordinates().rect_to_geodetic_jacobian(rect, mars)?;
        let west = spice
            .coordinates()
            .rect_to_planetographic_jacobian("MARS", rect, mars)?;
        assert_that!(west[0][1], near(-east[0][1], 1e-12));
        assert_inverse(
            east,
            spice.coordinates().geodetic_to_rect_jacobian(geo, mars)?,
        );
        assert_inverse(
            west,
            spice
                .coordinates()
                .planetographic_to_rect_jacobian("499", pgr, mars)?,
        );
        Ok(())
    }

    #[test]
    fn undefined_jacobians() {
        let spice = CSpice::acquire();
        let pole = Rectangular::new(0.0, 0.0, 1.0);
        let error = spice
            .coordinates()
            .rect_to_latitudinal_jacobian(pole)
            .unwrap_err();
        assert_eq!(error.short_message, "SPICE(POINTONZAXIS)");

        let azel = AzEl {
            range: -1.0,
            ..AzEl::default()
        };
        let error = spice
            .coordinates()
            .azel_to_rect_jacobian(azel, true, true)
            .unwrap_err();
        assert_eq!(error.short_message, "SPICE(VALUEOUTOFRANGE)");
    }
}
