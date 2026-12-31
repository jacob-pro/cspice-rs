//! Observation geometry at a specified epoch.

use crate::error::get_last_error;
use crate::string::{CStrExt, TryIntoSpiceStr};
use crate::time::Et;
use crate::{AberrationCorrection, Error};
use cspice_sys::{lspcn_c, occult_c, phaseq_c, trgsep_c, SpiceDouble, SpiceInt};
use std::borrow::Cow;
use std::ffi::{CStr, CString};
use std::fmt::Write;
use std::marker::PhantomData;

mod curves;
mod illumination;
mod surface;

pub use curves::{
    CurveMethod, EllipsoidTerminator, LimbCorrectionLocus, TerminatorCorrectionLocus,
    TerminatorMethod, TerminatorType,
};
pub use illumination::{Illumination, IlluminationWithFlags};
pub use surface::{
    SubPointMethod, SurfaceMethod, SurfacePoint, TangentPoint, TangentPointCorrectionLocus,
};

/// Target shape for angular separation calculations and searches.
#[derive(Copy, Clone, Debug)]
pub enum SeparationShape {
    Sphere,
    Point,
}

impl SeparationShape {
    pub(crate) fn as_c_str(&self) -> &'static CStr {
        match self {
            Self::Sphere => c"SPHERE",
            Self::Point => c"POINT",
        }
    }
}

// N0067 stores occultation shapes and cached surface methods in 500-byte buffers.
const MAX_METHOD_LEN: usize = 500;

/// A surface method exceeds CSPICE's 500-byte limit, including any prefixes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("surface method exceeds the {MAX_METHOD_LEN}-byte CSPICE limit")]
pub struct MethodTooLong;

fn check_method_len(len: usize) -> Result<(), MethodTooLong> {
    if len > MAX_METHOD_LEN {
        return Err(MethodTooLong);
    }
    Ok(())
}

/// DSK surfaces to use for a target, without prioritization.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dsk(Cow<'static, CStr>);

impl Dsk {
    /// Use all loaded surfaces for the target.
    pub const ALL: Self = Self(Cow::Borrowed(c"DSK/UNPRIORITIZED"));

    /// Restrict the model to the supplied surface IDs.
    ///
    /// Resolve surface names with [`crate::body::BodyOps::surface_id_by_body_name`].
    /// A name can resolve even when its DSK is absent. CSPICE uses the loaded
    /// surfaces matching any listed ID and reports an error if none match
    /// or the list is empty. The selection is formatted once and owns its data.
    ///
    /// Returns [MethodTooLong] if the formatted selection exceeds 500 bytes.
    pub fn surfaces(ids: &[SpiceInt]) -> Result<Self, MethodTooLong> {
        let mut method = String::from("DSK/UNPRIORITIZED/SURFACES=");
        for (i, id) in ids.iter().enumerate() {
            if i > 0 {
                method.push(',');
            }
            write!(method, "{id}").unwrap();
            check_method_len(method.len())?;
        }
        Ok(Self(Cow::Owned(
            CString::new(method).expect("numeric surface IDs contain no NUL"),
        )))
    }
}

/// Target model for an occultation calculation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OccultationShape(Cow<'static, CStr>);

impl OccultationShape {
    /// Model the target as a triaxial ellipsoid.
    pub const ELLIPSOID: Self = Self(Cow::Borrowed(c"ELLIPSOID"));

    /// Model the target as a point.
    pub const POINT: Self = Self(Cow::Borrowed(c"POINT"));

    /// Model the target using the selected DSK surfaces.
    pub fn dsk(dsk: Dsk) -> Self {
        Self(dsk.0)
    }

    pub(crate) fn as_c_str(&self) -> &CStr {
        &self.0
    }
}

/// Type of occultation. First and second identify the target being obscured.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Occultation {
    TotalFirst,
    AnnularFirst,
    PartialFirst,
    None,
    PartialSecond,
    AnnularSecond,
    TotalSecond,
}

/// Observation geometry available through [`crate::CSpice::observation`].
pub struct ObservationOps(pub(crate) PhantomData<*mut ()>);

impl ObservationOps {
    /// Return the planetocentric solar longitude (L_s) in radians.
    ///
    /// See [lspcn_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/lspcn_c.html).
    pub fn solar_longitude(
        &self,
        body: impl TryIntoSpiceStr,
        et: Et,
        aberration_correction: AberrationCorrection,
    ) -> Result<SpiceDouble, Error> {
        let longitude = unsafe {
            lspcn_c(
                body.into_spice_str()?.as_spice_ptr(),
                et.value,
                aberration_correction.as_c_str().as_spice_ptr(),
            )
        };
        get_last_error()?;
        Ok(longitude)
    }

    /// Return the angle in radians at the target between the illuminating body and observer.
    ///
    /// See [phaseq_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/phaseq_c.html).
    pub fn phase_angle(
        &self,
        et: Et,
        target: impl TryIntoSpiceStr,
        illuminating_body: impl TryIntoSpiceStr,
        observing_body: impl TryIntoSpiceStr,
        aberration_correction: AberrationCorrection,
    ) -> Result<SpiceDouble, Error> {
        let phase = unsafe {
            phaseq_c(
                et.value,
                target.into_spice_str()?.as_spice_ptr(),
                illuminating_body.into_spice_str()?.as_spice_ptr(),
                observing_body.into_spice_str()?.as_spice_ptr(),
                aberration_correction.as_c_str().as_spice_ptr(),
            )
        };
        get_last_error()?;
        Ok(phase)
    }

    /// Return the apparent angular separation of two targets in radians.
    /// Spherical targets contribute their angular radii, so overlap gives a negative separation.
    ///
    /// See [trgsep_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/trgsep_c.html).
    #[allow(clippy::too_many_arguments)]
    pub fn target_separation(
        &self,
        et: Et,
        target1: impl TryIntoSpiceStr,
        shape1: SeparationShape,
        frame1: impl TryIntoSpiceStr,
        target2: impl TryIntoSpiceStr,
        shape2: SeparationShape,
        frame2: impl TryIntoSpiceStr,
        observing_body: impl TryIntoSpiceStr,
        aberration_correction: AberrationCorrection,
    ) -> Result<SpiceDouble, Error> {
        let separation = unsafe {
            trgsep_c(
                et.value,
                target1.into_spice_str()?.as_spice_ptr(),
                shape1.as_c_str().as_spice_ptr(),
                frame1.into_spice_str()?.as_spice_ptr(),
                target2.into_spice_str()?.as_spice_ptr(),
                shape2.as_c_str().as_spice_ptr(),
                frame2.into_spice_str()?.as_spice_ptr(),
                observing_body.into_spice_str()?.as_spice_ptr(),
                aberration_correction.as_c_str().as_spice_ptr(),
            )
        };
        get_last_error()?;
        Ok(separation)
    }

    /// Determine whether one target occults the other as seen by the observer.
    /// Use two ellipsoids or pair a point with an ellipsoid or DSK model.
    ///
    /// See [occult_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/occult_c.html).
    #[allow(clippy::too_many_arguments)]
    pub fn occultation(
        &self,
        target1: impl TryIntoSpiceStr,
        shape1: &OccultationShape,
        frame1: impl TryIntoSpiceStr,
        target2: impl TryIntoSpiceStr,
        shape2: &OccultationShape,
        frame2: impl TryIntoSpiceStr,
        aberration_correction: AberrationCorrection,
        observing_body: impl TryIntoSpiceStr,
        et: Et,
    ) -> Result<Occultation, Error> {
        let mut code = 0;
        unsafe {
            occult_c(
                target1.into_spice_str()?.as_spice_ptr(),
                shape1.as_c_str().as_spice_ptr(),
                frame1.into_spice_str()?.as_spice_ptr(),
                target2.into_spice_str()?.as_spice_ptr(),
                shape2.as_c_str().as_spice_ptr(),
                frame2.into_spice_str()?.as_spice_ptr(),
                aberration_correction.as_c_str().as_spice_ptr(),
                observing_body.into_spice_str()?.as_spice_ptr(),
                et.value,
                &mut code,
            )
        };
        get_last_error()?;
        Ok(match code {
            -3 => Occultation::TotalFirst,
            -2 => Occultation::AnnularFirst,
            -1 => Occultation::PartialFirst,
            0 => Occultation::None,
            1 => Occultation::PartialSecond,
            2 => Occultation::AnnularSecond,
            3 => Occultation::TotalSecond,
            _ => unreachable!("unknown CSPICE occultation code {code}"),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::cspice_with_test_kernels;
    use googletest::prelude::{assert_that, near};

    #[test]
    fn dsk_method_length() {
        let mut ids = [100_000_000; 48];
        ids[47] = 123;
        let selection = Dsk::surfaces(&ids).unwrap();
        assert_eq!(selection.0.to_bytes().len(), 500);
        ids[47] = 1234;
        assert_eq!(Dsk::surfaces(&ids), Err(MethodTooLong));
    }

    #[test]
    fn dsk_method_prefixes_count_towards_limit() {
        let mut ids = [100_000_000; 47];
        ids[46] = 123;
        let selection = Dsk::surfaces(&ids).unwrap();
        assert!(SubPointMethod::intercept_dsk(selection.clone()).is_ok());
        let curve = CurveMethod::tangent(SurfaceMethod::dsk(selection));
        assert_eq!(TerminatorMethod::penumbral(curve), Err(MethodTooLong));

        ids[46] = 1234;
        let selection = Dsk::surfaces(&ids).unwrap();
        assert_eq!(SubPointMethod::intercept_dsk(selection), Err(MethodTooLong));
    }

    #[test]
    fn earth_solar_longitude() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let longitude = spice.observation().solar_longitude(
            "EARTH",
            Et::new(0.0),
            AberrationCorrection::LT_S,
        )?;
        assert_that!(longitude, near(4.893403228549627, 1e-12));
        Ok(())
    }

    #[test]
    fn lunar_phase_angle() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let phase = spice.observation().phase_angle(
            Et::new(0.0),
            "MOON",
            "SUN",
            "EARTH",
            AberrationCorrection::LT_S,
        )?;
        assert_that!(phase, near(2.140885302092071, 1e-12));
        Ok(())
    }

    #[test]
    fn separation_from_solar_limb_to_lunar_center() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let separation = spice.observation().target_separation(
            Et::new(0.0),
            "SUN",
            SeparationShape::Sphere,
            "IAU_SUN",
            "MOON",
            SeparationShape::Point,
            "IAU_MOON",
            "EARTH",
            AberrationCorrection::LT_S,
        )?;
        assert_that!(separation, near(0.993673330129144, 1e-12));
        Ok(())
    }

    #[test]
    fn bennu_dsk_occultation() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        const BENNU_SURFACE: SpiceInt = 312_600_021;
        let first = spice.time().string_to_et("2019 JAN 01 TDB")?;
        let second = spice.time().string_to_et("2019 JAN 02 TDB")?;
        let selected = OccultationShape::dsk(Dsk::surfaces(&[BENNU_SURFACE]).unwrap());
        for (shape, et, expected_error) in [
            (&selected, first, None),
            (&selected, second, None),
            (&OccultationShape::dsk(Dsk::ALL), first, None),
            (
                &OccultationShape::dsk(Dsk::surfaces(&[1, BENNU_SURFACE]).unwrap()),
                first,
                None,
            ),
            (
                &OccultationShape::dsk(Dsk::surfaces(&[1]).unwrap()),
                first,
                Some("SPICE(DSKDATANOTFOUND)"),
            ),
            (
                &OccultationShape::dsk(Dsk::surfaces(&[]).unwrap()),
                first,
                Some("SPICE(BADMETHODSYNTAX)"),
            ),
        ] {
            let event = spice.observation().occultation(
                "BENNU",
                shape,
                "IAU_BENNU",
                "SUN",
                &OccultationShape::POINT,
                "J2000",
                AberrationCorrection::NONE,
                "EARTH",
                et,
            );
            if let Some(message) = expected_error {
                assert_eq!(
                    event.unwrap_err().as_spice_error().unwrap().short_message,
                    message
                );
            } else {
                assert_eq!(event?, Occultation::None);
            }
        }
        Ok(())
    }

    #[test]
    fn solar_occultation() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        for (et, expected) in [
            (0.0, Occultation::None),
            (61_633_200.0, Occultation::PartialFirst),
        ] {
            let event = spice.observation().occultation(
                "SUN",
                &OccultationShape::ELLIPSOID,
                "IAU_SUN",
                "MOON",
                &OccultationShape::ELLIPSOID,
                "IAU_MOON",
                AberrationCorrection::LT,
                "EARTH",
                Et::new(et),
            )?;
            assert_eq!(event, expected);
        }
        Ok(())
    }
}
