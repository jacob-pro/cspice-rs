use super::{check_method_len, Dsk, MethodTooLong, ObservationOps};
use crate::common::{as_bool, SpiceArray};
use crate::coordinates::{LongitudeLatitude, Rectangular};
use crate::error::get_last_error;
use crate::string::{CStrExt, TryIntoSpiceStr};
use crate::time::Et;
use crate::vector::Vector3D;
use crate::{AberrationCorrection, Error};
use cspice_sys::{
    latsrf_c, sincpt_c, srfnrm_c, subpnt_c, subslr_c, tangpt_c, SpiceDouble, SpiceInt,
};
use std::borrow::Cow;
use std::ffi::{CStr, CString};

/// Target surface for observation geometry calculations.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SurfaceMethod(Cow<'static, CStr>);

impl SurfaceMethod {
    /// Use the target's reference ellipsoid.
    pub const ELLIPSOID: Self = Self(Cow::Borrowed(c"ELLIPSOID"));

    /// Use the selected DSK surfaces.
    pub fn dsk(dsk: Dsk) -> Self {
        Self(dsk.0)
    }

    pub(crate) fn as_c_str(&self) -> &CStr {
        &self.0
    }
}

/// Method for finding a sub-observer or sub-solar point.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubPointMethod(Cow<'static, CStr>);

impl SubPointMethod {
    /// Find the nearest point on the ellipsoid to the observer or Sun.
    pub const NEAR_POINT_ELLIPSOID: Self = Self(Cow::Borrowed(c"NEAR POINT/ELLIPSOID"));

    /// Intersect the ray toward the target center with the ellipsoid.
    pub const INTERCEPT_ELLIPSOID: Self = Self(Cow::Borrowed(c"INTERCEPT/ELLIPSOID"));

    /// Intersect the ray toward the nearest point on the reference ellipsoid
    /// with the selected DSK surfaces.
    ///
    /// Returns [MethodTooLong] if the complete method exceeds 500 bytes.
    pub fn nadir_dsk(dsk: Dsk) -> Result<Self, MethodTooLong> {
        Self::dsk(c"NADIR/DSK/UNPRIORITIZED", b"NADIR/", dsk)
    }

    /// Intersect the ray toward the target center with the selected DSK surfaces.
    ///
    /// Returns [MethodTooLong] if the complete method exceeds 500 bytes.
    pub fn intercept_dsk(dsk: Dsk) -> Result<Self, MethodTooLong> {
        Self::dsk(c"INTERCEPT/DSK/UNPRIORITIZED", b"INTERCEPT/", dsk)
    }

    fn dsk(all: &'static CStr, prefix: &[u8], dsk: Dsk) -> Result<Self, MethodTooLong> {
        match dsk.0 {
            Cow::Borrowed(_) => Ok(Self(Cow::Borrowed(all))),
            Cow::Owned(selection) => {
                check_method_len(prefix.len() + selection.as_bytes().len())?;
                let method = [prefix, selection.as_bytes()].concat();
                Ok(Self(Cow::Owned(CString::new(method).unwrap())))
            }
        }
    }

    pub(crate) fn as_c_str(&self) -> &CStr {
        &self.0
    }
}

/// Location at which to evaluate aberration corrections for a tangent point.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum TangentPointCorrectionLocus {
    TangentPoint,
    SurfacePoint,
}

impl TangentPointCorrectionLocus {
    pub(crate) fn as_c_str(&self) -> &'static CStr {
        match self {
            Self::TangentPoint => c"TANGENT POINT",
            Self::SurfacePoint => c"SURFACE POINT",
        }
    }
}

/// A surface position and its observation geometry in the target-fixed frame.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct SurfacePoint {
    /// Position relative to the target center in km.
    pub point: Rectangular,
    /// Epoch at which the target-fixed frame is evaluated.
    pub target_epoch: Et,
    /// Vector from the observer to the surface point in km.
    pub surface_vector: Vector3D,
}

impl SurfacePoint {
    fn new(point: [SpiceDouble; 3], epoch: SpiceDouble, surface_vector: Vector3D) -> Self {
        Self {
            point: Rectangular::from_array(point),
            target_epoch: Et::new(epoch),
            surface_vector,
        }
    }
}

/// Closest approach of a ray to the target ellipsoid.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct TangentPoint {
    /// Position on the ray in the target-fixed frame in km.
    pub tangent_point: Rectangular,
    /// Distance above the ellipsoid in km, zero for an intercept.
    pub altitude: SpiceDouble,
    /// Distance from the observer to the tangent point in km.
    pub range: SpiceDouble,
    /// Nearest point on the ellipsoid to the tangent point.
    pub surface_point: SurfacePoint,
}

// N0067 indexes three-component arrays using signed SpiceInt offsets.
pub(super) fn point_count(len: usize) -> SpiceInt {
    assert!(
        len <= (SpiceInt::MAX / 3) as usize,
        "too many surface points"
    );
    len as SpiceInt
}

impl ObservationOps {
    /// Find the sub-observer point at the observation epoch.
    ///
    /// See [subpnt_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/subpnt_c.html).
    pub fn sub_observer_point(
        &self,
        method: &SubPointMethod,
        target: impl TryIntoSpiceStr,
        et: Et,
        fixed_frame: impl TryIntoSpiceStr,
        aberration_correction: AberrationCorrection,
        observing_body: impl TryIntoSpiceStr,
    ) -> Result<SurfacePoint, Error> {
        let mut point = [0.0; 3];
        let mut epoch = 0.0;
        let mut vector = Vector3D::default();
        unsafe {
            subpnt_c(
                method.as_c_str().as_spice_ptr(),
                target.into_spice_str()?.as_spice_ptr(),
                et.value,
                fixed_frame.into_spice_str()?.as_spice_ptr(),
                aberration_correction.as_c_str().as_spice_ptr(),
                observing_body.into_spice_str()?.as_spice_ptr(),
                point.as_mut_ptr(),
                &mut epoch,
                vector.as_mut_ptr(),
            );
        }
        get_last_error()?;
        Ok(SurfacePoint::new(point, epoch, vector))
    }

    /// Find the sub-solar point at the observation epoch.
    ///
    /// See [subslr_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/subslr_c.html).
    pub fn sub_solar_point(
        &self,
        method: &SubPointMethod,
        target: impl TryIntoSpiceStr,
        et: Et,
        fixed_frame: impl TryIntoSpiceStr,
        aberration_correction: AberrationCorrection,
        observing_body: impl TryIntoSpiceStr,
    ) -> Result<SurfacePoint, Error> {
        let mut point = [0.0; 3];
        let mut epoch = 0.0;
        let mut vector = Vector3D::default();
        unsafe {
            subslr_c(
                method.as_c_str().as_spice_ptr(),
                target.into_spice_str()?.as_spice_ptr(),
                et.value,
                fixed_frame.into_spice_str()?.as_spice_ptr(),
                aberration_correction.as_c_str().as_spice_ptr(),
                observing_body.into_spice_str()?.as_spice_ptr(),
                point.as_mut_ptr(),
                &mut epoch,
                vector.as_mut_ptr(),
            );
        }
        get_last_error()?;
        Ok(SurfacePoint::new(point, epoch, vector))
    }

    /// Find the first intercept of a ray from the observer, or return `None` if it misses.
    ///
    /// See [sincpt_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/sincpt_c.html).
    #[allow(clippy::too_many_arguments)]
    pub fn surface_intercept(
        &self,
        method: &SurfaceMethod,
        target: impl TryIntoSpiceStr,
        et: Et,
        fixed_frame: impl TryIntoSpiceStr,
        aberration_correction: AberrationCorrection,
        observing_body: impl TryIntoSpiceStr,
        direction_frame: impl TryIntoSpiceStr,
        mut direction: Vector3D,
    ) -> Result<Option<SurfacePoint>, Error> {
        let mut point = [0.0; 3];
        let mut epoch = 0.0;
        let mut vector = Vector3D::default();
        let mut found = 0;
        unsafe {
            sincpt_c(
                method.as_c_str().as_spice_ptr(),
                target.into_spice_str()?.as_spice_ptr(),
                et.value,
                fixed_frame.into_spice_str()?.as_spice_ptr(),
                aberration_correction.as_c_str().as_spice_ptr(),
                observing_body.into_spice_str()?.as_spice_ptr(),
                direction_frame.into_spice_str()?.as_spice_ptr(),
                direction.as_mut_ptr(),
                point.as_mut_ptr(),
                &mut epoch,
                vector.as_mut_ptr(),
                &mut found,
            );
        }
        get_last_error()?;
        Ok(as_bool(found).then(|| SurfacePoint::new(point, epoch, vector)))
    }

    /// Find the point on a ray nearest the target ellipsoid. If the ray
    /// intersects the ellipsoid, return the first intercept at zero altitude.
    ///
    /// See [tangpt_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/tangpt_c.html).
    #[allow(clippy::too_many_arguments)]
    pub fn tangent_point(
        &self,
        target: impl TryIntoSpiceStr,
        et: Et,
        fixed_frame: impl TryIntoSpiceStr,
        aberration_correction: AberrationCorrection,
        correction_locus: TangentPointCorrectionLocus,
        observing_body: impl TryIntoSpiceStr,
        direction_frame: impl TryIntoSpiceStr,
        mut direction: Vector3D,
    ) -> Result<TangentPoint, Error> {
        let mut tangent = [0.0; 3];
        let mut altitude = 0.0;
        let mut range = 0.0;
        let mut point = [0.0; 3];
        let mut epoch = 0.0;
        let mut vector = Vector3D::default();
        unsafe {
            tangpt_c(
                c"ELLIPSOID".as_spice_ptr(),
                target.into_spice_str()?.as_spice_ptr(),
                et.value,
                fixed_frame.into_spice_str()?.as_spice_ptr(),
                aberration_correction.as_c_str().as_spice_ptr(),
                correction_locus.as_c_str().as_spice_ptr(),
                observing_body.into_spice_str()?.as_spice_ptr(),
                direction_frame.into_spice_str()?.as_spice_ptr(),
                direction.as_mut_ptr(),
                tangent.as_mut_ptr(),
                &mut altitude,
                &mut range,
                point.as_mut_ptr(),
                &mut epoch,
                vector.as_mut_ptr(),
            );
        }
        get_last_error()?;
        Ok(TangentPoint {
            tangent_point: Rectangular::from_array(tangent),
            altitude,
            range,
            surface_point: SurfacePoint::new(point, epoch, vector),
        })
    }

    /// Return target-fixed surface positions in km for longitude/latitude pairs in radians.
    /// Results follow the input order.
    ///
    /// # Panics
    /// Panics if the number of points exceeds `SpiceInt::MAX / 3`.
    ///
    /// See [latsrf_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/latsrf_c.html).
    pub fn surface_points(
        &self,
        method: &SurfaceMethod,
        target: impl TryIntoSpiceStr,
        et: Et,
        fixed_frame: impl TryIntoSpiceStr,
        coordinates: &[LongitudeLatitude],
    ) -> Result<Vec<Rectangular>, Error> {
        let count = point_count(coordinates.len());
        let mut points = vec![Rectangular::default(); count as usize];
        // SAFETY: LongitudeLatitude and Rectangular match two and three doubles per row.
        // CSPICE reads the input and writes one output row per input.
        unsafe {
            latsrf_c(
                method.as_c_str().as_spice_ptr(),
                target.into_spice_str()?.as_spice_ptr(),
                et.value,
                fixed_frame.into_spice_str()?.as_spice_ptr(),
                count,
                LongitudeLatitude::slice_ptr(coordinates),
                Rectangular::slice_mut_ptr(&mut points),
            );
        }
        get_last_error()?;
        Ok(points)
    }

    /// Return outward unit normals for target-fixed surface positions in km.
    /// Results follow the input order.
    ///
    /// # Panics
    /// Panics if the number of points exceeds `SpiceInt::MAX / 3`.
    ///
    /// See [srfnrm_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/srfnrm_c.html).
    pub fn surface_normals(
        &self,
        method: &SurfaceMethod,
        target: impl TryIntoSpiceStr,
        et: Et,
        fixed_frame: impl TryIntoSpiceStr,
        points: &[Rectangular],
    ) -> Result<Vec<Vector3D>, Error> {
        let count = point_count(points.len());
        let mut normals = vec![Vector3D::default(); count as usize];
        // SAFETY: Rectangular and Vector3D match three doubles per row.
        // CSPICE reads the input and writes one output row per input.
        unsafe {
            srfnrm_c(
                method.as_c_str().as_spice_ptr(),
                target.into_spice_str()?.as_spice_ptr(),
                et.value,
                fixed_frame.into_spice_str()?.as_spice_ptr(),
                count,
                Rectangular::slice_ptr(points),
                Vector3D::slice_mut_ptr(&mut normals),
            );
        }
        get_last_error()?;
        Ok(normals)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::cspice_with_test_kernels;
    use googletest::prelude::{assert_that, near};

    const BENNU_SURFACE: SpiceInt = 312_600_021;

    #[test]
    fn earth_sub_points_from_moon() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let observer = spice.observation().sub_observer_point(
            &SubPointMethod::NEAR_POINT_ELLIPSOID,
            "EARTH",
            Et::new(0.0),
            "IAU_EARTH",
            AberrationCorrection::LT_S,
            "MOON",
        )?;
        assert_that!(observer.point.x, near(3347.59238409632, 1e-7));
        assert_that!(observer.target_epoch.value, near(-1.32126316402954, 1e-10));
        assert_that!(observer.surface_vector[1], near(328749.909165329, 1e-6));

        let solar = spice.observation().sub_solar_point(
            &SubPointMethod::INTERCEPT_ELLIPSOID,
            "EARTH",
            Et::new(0.0),
            "IAU_EARTH",
            AberrationCorrection::NONE,
            "MOON",
        )?;
        assert_that!(solar.point.z, near(-2494.26297292312, 1e-7));
        assert_that!(solar.surface_vector[0], near(-205305.755993108, 1e-6));
        Ok(())
    }

    #[test]
    fn bennu_sub_points() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let et = spice.time().string_to_et("2019 JAN 01 02:00:00 TDB")?;
        let observer = spice.observation().sub_observer_point(
            &SubPointMethod::nadir_dsk(Dsk::surfaces(&[BENNU_SURFACE]).unwrap()).unwrap(),
            "BENNU",
            et,
            "IAU_BENNU",
            AberrationCorrection::NONE,
            "EARTH",
        )?;
        assert_that!(observer.point.y, near(0.250229527826414, 1e-6));
        let hit = spice
            .observation()
            .surface_intercept(
                &SurfaceMethod::dsk(Dsk::ALL),
                "BENNU",
                et,
                "IAU_BENNU",
                AberrationCorrection::NONE,
                "EARTH",
                "IAU_BENNU",
                observer.surface_vector,
            )?
            .unwrap();
        assert_that!(hit.point.y, near(observer.point.y, 1e-6));
        let solar = spice.observation().sub_solar_point(
            &SubPointMethod::intercept_dsk(Dsk::ALL).unwrap(),
            "BENNU",
            et,
            "IAU_BENNU",
            AberrationCorrection::NONE,
            "EARTH",
        )?;
        assert_that!(solar.point.x, near(0.212009241461246, 1e-6));
        Ok(())
    }

    #[test]
    fn bennu_intercept_filters_loaded_surfaces() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let et = spice.time().string_to_et("2019 JAN 01 02:00:00 TDB")?;
        // The frame kernel names the older model, but only the newer DSK is loaded.
        let older = spice
            .bodies()
            .surface_id_by_body_name("BENNU", "ORX_BENNU_03170MM_SPC_V020")?
            .unwrap();
        let intercept = |ids: &[SpiceInt]| {
            spice.observation().sub_observer_point(
                &SubPointMethod::intercept_dsk(Dsk::surfaces(ids).unwrap()).unwrap(),
                "BENNU",
                et,
                "IAU_BENNU",
                AberrationCorrection::NONE,
                "EARTH",
            )
        };
        let error = intercept(&[older]).unwrap_err();
        assert_eq!(
            error.as_spice_error().unwrap().short_message,
            "SPICE(DSKDATANOTFOUND)"
        );
        let hit = intercept(&[older, BENNU_SURFACE])?;
        assert_that!(hit.point.y, near(0.252610239762845, 1e-6));
        Ok(())
    }

    #[test]
    fn ray_to_earth_center() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let et = Et::new(0.0);
        let (direction, _) =
            spice
                .spk()
                .position("EARTH", et, "J2000", AberrationCorrection::NONE, "MOON")?;
        let hit = spice
            .observation()
            .surface_intercept(
                &SurfaceMethod::ELLIPSOID,
                "EARTH",
                et,
                "IAU_EARTH",
                AberrationCorrection::NONE,
                "MOON",
                "J2000",
                direction.into(),
            )?
            .unwrap();
        let tangent = spice.observation().tangent_point(
            "EARTH",
            et,
            "IAU_EARTH",
            AberrationCorrection::NONE,
            TangentPointCorrectionLocus::SurfacePoint,
            "MOON",
            "J2000",
            direction.into(),
        )?;
        assert_that!(tangent.altitude, near(0.0, 1e-10));
        assert_that!(tangent.tangent_point.x, near(hit.point.x, 1e-7));
        assert_that!(
            tangent.surface_point.surface_vector[2],
            near(hit.surface_vector[2], 1e-7)
        );
        Ok(())
    }

    #[test]
    fn ray_missing_earth() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let et = Et::new(0.0);
        let direction = Vector3D([1.0, 0.0, 0.0]);
        let hit = spice.observation().surface_intercept(
            &SurfaceMethod::ELLIPSOID,
            "EARTH",
            et,
            "IAU_EARTH",
            AberrationCorrection::NONE,
            "MOON",
            "J2000",
            direction,
        )?;
        assert!(hit.is_none());
        let tangent = spice.observation().tangent_point(
            "EARTH",
            et,
            "IAU_EARTH",
            AberrationCorrection::NONE,
            TangentPointCorrectionLocus::TangentPoint,
            "MOON",
            "J2000",
            direction,
        )?;
        assert_that!(tangent.altitude, near(270985.071807837, 1e-6));
        assert_that!(tangent.range, near(291608.384885988, 1e-6));
        assert_that!(tangent.surface_point.point.z, near(-1739.00389436988, 1e-7));
        Ok(())
    }

    #[test]
    fn zero_direction_is_an_error() {
        let spice = cspice_with_test_kernels();
        let error = spice
            .observation()
            .surface_intercept(
                &SurfaceMethod::ELLIPSOID,
                "EARTH",
                Et::new(0.0),
                "IAU_EARTH",
                AberrationCorrection::NONE,
                "MOON",
                "J2000",
                Vector3D::default(),
            )
            .unwrap_err();
        assert_eq!(
            error.as_spice_error().unwrap().short_message,
            "SPICE(ZEROVECTOR)"
        );
    }

    #[test]
    fn bennu_surface_points_and_normals() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let et = spice.time().string_to_et("2019 JAN 01 TDB")?;
        let method = SurfaceMethod::dsk(Dsk::surfaces(&[BENNU_SURFACE]).unwrap());
        let points = spice.observation().surface_points(
            &method,
            "BENNU",
            et,
            "IAU_BENNU",
            &[
                LongitudeLatitude {
                    longitude: 1.0,
                    latitude: 0.0,
                },
                LongitudeLatitude {
                    longitude: 2.0,
                    latitude: 0.5,
                },
            ],
        )?;
        assert_that!(points[0].x, near(0.140661805995819, 1e-10));
        assert_that!(points[1].z, near(0.11523735478469, 1e-10));
        let normals =
            spice
                .observation()
                .surface_normals(&method, "BENNU", et, "IAU_BENNU", &points)?;
        assert_that!(normals[0][1], near(0.71060893049323, 1e-10));
        assert_that!(normals[1][2], near(0.610421241427688, 1e-10));
        Ok(())
    }
}
