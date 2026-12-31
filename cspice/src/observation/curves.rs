use super::{
    check_method_len, surface::point_count, MethodTooLong, ObservationOps, SurfaceMethod,
    SurfacePoint,
};
use crate::common::SpiceArray;
use crate::coordinates::Rectangular;
use crate::error::get_last_error;
use crate::string::{CStrExt, TryIntoSpiceStr};
use crate::time::Et;
use crate::vector::Vector3D;
use crate::{AberrationCorrection, Error};
use cspice_sys::{edterm_c, limbpt_c, termpt_c, SpiceDouble, SpiceInt};
use std::ffi::{CStr, CString};

/// Limb or terminator curve construction method and target surface.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CurveMethod(CString);

impl CurveMethod {
    /// Find points of tangency on the target surface.
    pub fn tangent(surface: SurfaceMethod) -> Self {
        Self(prefixed(c"TANGENT", surface.as_c_str()))
    }

    /// Use the reference ellipsoid to guide the search. Requires the center correction locus.
    pub fn guided(surface: SurfaceMethod) -> Self {
        Self(prefixed(c"GUIDED", surface.as_c_str()))
    }
}

fn prefixed(prefix: &CStr, method: &CStr) -> CString {
    CString::new([prefix.to_bytes(), b"/", method.to_bytes()].concat()).unwrap()
}

/// Boundary of total shadow (umbral) or full illumination (penumbral).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum TerminatorType {
    Umbral,
    Penumbral,
}

impl TerminatorType {
    pub(crate) fn as_c_str(&self) -> &'static CStr {
        match self {
            Self::Umbral => c"UMBRAL",
            Self::Penumbral => c"PENUMBRAL",
        }
    }
}

/// Terminator type combined with a curve construction method.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TerminatorMethod(CString);

impl TerminatorMethod {
    /// Find the boundary of total shadow.
    ///
    /// Returns [MethodTooLong] if the complete method exceeds 500 bytes.
    pub fn umbral(curve: CurveMethod) -> Result<Self, MethodTooLong> {
        Self::new(TerminatorType::Umbral, curve)
    }

    /// Find the boundary of full illumination.
    ///
    /// Returns [MethodTooLong] if the complete method exceeds 500 bytes.
    pub fn penumbral(curve: CurveMethod) -> Result<Self, MethodTooLong> {
        Self::new(TerminatorType::Penumbral, curve)
    }

    fn new(kind: TerminatorType, curve: CurveMethod) -> Result<Self, MethodTooLong> {
        let method = prefixed(kind.as_c_str(), &curve.0);
        check_method_len(method.as_bytes().len())?;
        Ok(Self(method))
    }
}

/// Location at which to evaluate aberration corrections for limb points.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum LimbCorrectionLocus {
    Center,
    EllipsoidLimb,
}

impl LimbCorrectionLocus {
    pub(crate) fn as_c_str(&self) -> &'static CStr {
        match self {
            Self::Center => c"CENTER",
            Self::EllipsoidLimb => c"ELLIPSOID LIMB",
        }
    }
}

/// Location at which to evaluate aberration corrections for terminator points.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum TerminatorCorrectionLocus {
    Center,
    EllipsoidTerminator,
}

impl TerminatorCorrectionLocus {
    pub(crate) fn as_c_str(&self) -> &'static CStr {
        match self {
            Self::Center => c"CENTER",
            Self::EllipsoidTerminator => c"ELLIPSOID TERMINATOR",
        }
    }
}

/// Terminator on a target ellipsoid, expressed in the target-fixed frame.
#[derive(Clone, Debug, PartialEq)]
pub struct EllipsoidTerminator {
    /// Epoch associated with the target center.
    pub target_epoch: Et,
    /// Observer position relative to the target center in km.
    pub observer_position: Rectangular,
    /// Terminator positions relative to the target center in km.
    pub points: Vec<Rectangular>,
}

// CSPICE packs the points from successive cuts into three parallel arrays.
struct CurveBuffers {
    counts: Vec<SpiceInt>,
    points: Vec<Rectangular>,
    epochs: Vec<SpiceDouble>,
    vectors: Vec<Vector3D>,
}

impl CurveBuffers {
    fn new(cuts: usize, capacity: usize) -> Self {
        Self {
            counts: vec![0; cuts],
            points: vec![Rectangular::default(); capacity],
            epochs: vec![0.0; capacity],
            vectors: vec![Vector3D::default(); capacity],
        }
    }

    fn into_cuts(self) -> Vec<Vec<SurfacePoint>> {
        let mut points = self
            .points
            .into_iter()
            .zip(self.epochs)
            .zip(self.vectors)
            .map(|((point, epoch), surface_vector)| SurfacePoint {
                point,
                target_epoch: Et::new(epoch),
                surface_vector,
            });
        self.counts
            .into_iter()
            .map(|n| points.by_ref().take(n as usize).collect())
            .collect()
    }
}

impl ObservationOps {
    /// Sample an ellipsoid's terminator using evenly spaced tangencies on the light source.
    ///
    /// # Panics
    /// Panics if the point count exceeds `SpiceInt::MAX / 3`.
    ///
    /// See [edterm_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/edterm_c.html).
    #[allow(clippy::too_many_arguments)]
    pub fn ellipsoid_terminator(
        &self,
        terminator_type: TerminatorType,
        illuminating_body: impl TryIntoSpiceStr,
        target: impl TryIntoSpiceStr,
        et: Et,
        fixed_frame: impl TryIntoSpiceStr,
        aberration_correction: AberrationCorrection,
        observing_body: impl TryIntoSpiceStr,
        number_of_points: usize,
    ) -> Result<EllipsoidTerminator, Error> {
        let count = point_count(number_of_points);
        let mut epoch = 0.0;
        let mut observer = [0.0; 3];
        let mut points = vec![Rectangular::default(); number_of_points];
        unsafe {
            edterm_c(
                terminator_type.as_c_str().as_spice_ptr(),
                illuminating_body.into_spice_str()?.as_spice_ptr(),
                target.into_spice_str()?.as_spice_ptr(),
                et.value,
                fixed_frame.into_spice_str()?.as_spice_ptr(),
                aberration_correction.as_c_str().as_spice_ptr(),
                observing_body.into_spice_str()?.as_spice_ptr(),
                count,
                &mut epoch,
                observer.as_mut_ptr(),
                Rectangular::slice_mut_ptr(&mut points),
            );
        }
        get_last_error()?;
        Ok(EllipsoidTerminator {
            target_epoch: Et::new(epoch),
            observer_position: Rectangular::from_array(observer),
            points,
        })
    }

    /// Find terminator points grouped by cutting half-plane, including empty cuts.
    ///
    /// The target-fixed reference vector defines the first cut about the source-target axis.
    /// Roll step, DSK search step and solution tolerance are in radians. `max_points`
    /// is the total capacity across all cuts and must be at least `cuts`.
    ///
    /// # Panics
    /// Panics if either count exceeds `SpiceInt::MAX / 3`.
    ///
    /// See [termpt_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/termpt_c.html).
    #[allow(clippy::too_many_arguments)]
    pub fn terminator_points(
        &self,
        method: &TerminatorMethod,
        illuminating_body: impl TryIntoSpiceStr,
        target: impl TryIntoSpiceStr,
        et: Et,
        fixed_frame: impl TryIntoSpiceStr,
        aberration_correction: AberrationCorrection,
        correction_locus: TerminatorCorrectionLocus,
        observing_body: impl TryIntoSpiceStr,
        mut reference_vector: Vector3D,
        roll_step: SpiceDouble,
        cuts: usize,
        search_step: SpiceDouble,
        solution_tolerance: SpiceDouble,
        max_points: usize,
    ) -> Result<Vec<Vec<SurfacePoint>>, Error> {
        let ncuts = point_count(cuts);
        let maxn = point_count(max_points);
        let mut output = CurveBuffers::new(cuts, max_points);
        unsafe {
            termpt_c(
                method.0.as_spice_ptr(),
                illuminating_body.into_spice_str()?.as_spice_ptr(),
                target.into_spice_str()?.as_spice_ptr(),
                et.value,
                fixed_frame.into_spice_str()?.as_spice_ptr(),
                aberration_correction.as_c_str().as_spice_ptr(),
                correction_locus.as_c_str().as_spice_ptr(),
                observing_body.into_spice_str()?.as_spice_ptr(),
                reference_vector.as_mut_ptr(),
                roll_step,
                ncuts,
                search_step,
                solution_tolerance,
                maxn,
                output.counts.as_mut_ptr(),
                Rectangular::slice_mut_ptr(&mut output.points),
                output.epochs.as_mut_ptr(),
                Vector3D::slice_mut_ptr(&mut output.vectors),
            );
        }
        get_last_error()?;
        Ok(output.into_cuts())
    }

    /// Find limb points grouped by cutting half-plane, including empty cuts.
    ///
    /// The target-fixed reference vector defines the first cut about the observer-target axis.
    /// Roll step, DSK search step and solution tolerance are in radians.
    ///
    /// # Safety
    /// The caller must ensure that `max_points` is at least `cuts` and covers the
    /// **total** number of points across all cuts. For ellipsoids and guided DSK
    /// searches, `max_points = cuts` suffices. Tangent DSK searches can return
    /// multiple points per cut. Only use them with a known upper bound.
    ///
    /// N0067 checks each cut against the original capacity without subtracting
    /// earlier points. An undersized buffer can cause an out-of-bounds write
    /// and undefined behavior before CSPICE returns.
    ///
    /// # Panics
    /// Panics if either count exceeds `SpiceInt::MAX / 3` or the complete
    /// method exceeds 500 bytes.
    ///
    /// See [limbpt_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/limbpt_c.html).
    #[allow(clippy::too_many_arguments)]
    pub unsafe fn limb_points(
        &self,
        method: &CurveMethod,
        target: impl TryIntoSpiceStr,
        et: Et,
        fixed_frame: impl TryIntoSpiceStr,
        aberration_correction: AberrationCorrection,
        correction_locus: LimbCorrectionLocus,
        observing_body: impl TryIntoSpiceStr,
        mut reference_vector: Vector3D,
        roll_step: SpiceDouble,
        cuts: usize,
        search_step: SpiceDouble,
        solution_tolerance: SpiceDouble,
        max_points: usize,
    ) -> Result<Vec<Vec<SurfacePoint>>, Error> {
        check_method_len(method.0.as_bytes().len()).expect("limb method exceeds 500 bytes");
        let ncuts = point_count(cuts);
        let maxn = point_count(max_points);
        let mut output = CurveBuffers::new(cuts, max_points);
        unsafe {
            limbpt_c(
                method.0.as_spice_ptr(),
                target.into_spice_str()?.as_spice_ptr(),
                et.value,
                fixed_frame.into_spice_str()?.as_spice_ptr(),
                aberration_correction.as_c_str().as_spice_ptr(),
                correction_locus.as_c_str().as_spice_ptr(),
                observing_body.into_spice_str()?.as_spice_ptr(),
                reference_vector.as_mut_ptr(),
                roll_step,
                ncuts,
                search_step,
                solution_tolerance,
                maxn,
                output.counts.as_mut_ptr(),
                Rectangular::slice_mut_ptr(&mut output.points),
                output.epochs.as_mut_ptr(),
                Vector3D::slice_mut_ptr(&mut output.vectors),
            );
        }
        get_last_error()?;
        Ok(output.into_cuts())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::observation::Dsk;
    use crate::tests::cspice_with_test_kernels;
    use googletest::prelude::{assert_that, near};
    use std::f64::consts::FRAC_PI_2;

    const NORTH: Vector3D = Vector3D([0.0, 0.0, 1.0]);

    #[test]
    fn multiple_points_in_a_cut() {
        let mut buffers = CurveBuffers::new(3, 6);
        buffers.counts.copy_from_slice(&[2, 0, 3]);
        buffers
            .epochs
            .copy_from_slice(&[1.0, 2.0, 3.0, 4.0, 5.0, 0.0]);
        let cuts = buffers.into_cuts();
        assert_eq!(cuts.iter().map(Vec::len).collect::<Vec<_>>(), [2, 0, 3]);
        assert_that!(cuts[2][0].target_epoch.value, near(3.0, 1e-12));
    }

    #[test]
    fn earth_ellipsoid_terminators() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        for (kind, x) in [
            (TerminatorType::Umbral, 2475.50022640832),
            (TerminatorType::Penumbral, -2474.99082468231),
        ] {
            let result = spice.observation().ellipsoid_terminator(
                kind,
                "SUN",
                "EARTH",
                Et::new(0.0),
                "IAU_EARTH",
                AberrationCorrection::LT,
                "MOON",
                4,
            )?;
            assert_eq!(result.points.len(), 4);
            assert_that!(result.target_epoch.value, near(-1.3425375787008, 1e-10));
            assert_that!(result.observer_position.x, near(211203.529781224, 1e-6));
            assert_that!(result.points[0].x, near(x, 1e-6));
        }
        Ok(())
    }

    #[test]
    fn earth_terminator_cuts() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let cuts = spice.observation().terminator_points(
            &TerminatorMethod::umbral(CurveMethod::tangent(SurfaceMethod::ELLIPSOID)).unwrap(),
            "SUN",
            "EARTH",
            Et::new(0.0),
            "IAU_EARTH",
            AberrationCorrection::LT,
            TerminatorCorrectionLocus::EllipsoidTerminator,
            "MOON",
            NORTH,
            FRAC_PI_2,
            4,
            4.0,
            1e-12,
            8,
        )?;
        assert_eq!(cuts.len(), 4);
        assert!(cuts.iter().all(|cut| cut.len() == 1));
        assert_that!(
            cuts[0][0].target_epoch.value,
            near(-1.34220608245593, 1e-10)
        );
        assert_that!(cuts[1][0].point.y, near(-6377.33910464114, 1e-6));
        assert_that!(cuts[2][0].surface_vector[0], near(-213733.223330071, 1e-6));
        Ok(())
    }

    #[test]
    fn bennu_guided_terminator_preserves_empty_cuts() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let et = spice.time().string_to_et("2019 JAN 01 02:00:00 TDB")?;
        let surface = SurfaceMethod::dsk(Dsk::surfaces(&[312_600_021]).unwrap());
        let cuts = spice.observation().terminator_points(
            &TerminatorMethod::penumbral(CurveMethod::guided(surface)).unwrap(),
            "SUN",
            "BENNU",
            et,
            "IAU_BENNU",
            AberrationCorrection::NONE,
            TerminatorCorrectionLocus::Center,
            "EARTH",
            NORTH,
            FRAC_PI_2,
            4,
            4.0,
            1e-12,
            4,
        )?;
        assert_eq!(cuts.iter().map(Vec::len).collect::<Vec<_>>(), [1, 0, 0, 1]);
        assert_that!(cuts[3][0].point.y, near(0.208959525320542, 1e-6));
        Ok(())
    }

    #[test]
    fn bennu_tangent_terminator_uses_selected_surfaces() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let et = spice.time().string_to_et("2019 JAN 01 02:00:00 TDB")?;
        let terminator = |ids: &[SpiceInt]| {
            let surface = SurfaceMethod::dsk(Dsk::surfaces(ids).unwrap());
            spice.observation().terminator_points(
                &TerminatorMethod::umbral(CurveMethod::tangent(surface)).unwrap(),
                "SUN",
                "BENNU",
                et,
                "IAU_BENNU",
                AberrationCorrection::NONE,
                TerminatorCorrectionLocus::Center,
                "EARTH",
                NORTH,
                FRAC_PI_2,
                4,
                4.0,
                1e-12,
                16,
            )
        };
        let error = terminator(&[203_170_020]).unwrap_err();
        assert_eq!(
            error.as_spice_error().unwrap().short_message,
            "SPICE(DSKDATANOTFOUND)"
        );
        let cuts = terminator(&[203_170_020, 312_600_021])?;
        assert_eq!(cuts.iter().map(Vec::len).collect::<Vec<_>>(), [1, 1, 1, 1]);
        assert_that!(cuts[0][0].point.z, near(0.250588888217106, 1e-6));
        assert_that!(cuts[2][0].point.z, near(-0.242000700392704, 1e-6));
        Ok(())
    }

    #[test]
    fn insufficient_terminator_capacity() {
        let spice = cspice_with_test_kernels();
        let error = spice
            .observation()
            .terminator_points(
                &TerminatorMethod::umbral(CurveMethod::tangent(SurfaceMethod::ELLIPSOID)).unwrap(),
                "SUN",
                "EARTH",
                Et::new(0.0),
                "IAU_EARTH",
                AberrationCorrection::NONE,
                TerminatorCorrectionLocus::Center,
                "MOON",
                NORTH,
                FRAC_PI_2,
                4,
                4.0,
                1e-12,
                3,
            )
            .unwrap_err();
        assert_eq!(
            error.as_spice_error().unwrap().short_message,
            "SPICE(INVALIDCOUNT)"
        );
    }

    #[test]
    fn earth_limb_cuts() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        // SAFETY: An ellipsoid yields one point per cut, and four slots cover four cuts.
        let cuts = unsafe {
            spice.observation().limb_points(
                &CurveMethod::tangent(SurfaceMethod::ELLIPSOID),
                "EARTH",
                Et::new(0.0),
                "IAU_EARTH",
                AberrationCorrection::LT,
                LimbCorrectionLocus::EllipsoidLimb,
                "MOON",
                NORTH,
                FRAC_PI_2,
                4,
                4.0,
                1e-12,
                4,
            )?
        };
        assert_eq!(cuts.len(), 4);
        assert!(cuts.iter().all(|cut| cut.len() == 1));
        assert_that!(
            cuts[0][0].target_epoch.value,
            near(-1.34234145638782, 1e-10)
        );
        assert_that!(cuts[1][0].point.y, near(-3491.87036593736, 1e-6));
        assert_that!(cuts[2][0].surface_vector[0], near(-211797.008679736, 1e-6));
        Ok(())
    }

    #[test]
    fn bennu_guided_limb_preserves_empty_cuts() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let et = spice.time().string_to_et("2019 JAN 01 02:00:00 TDB")?;
        let surface = SurfaceMethod::dsk(Dsk::ALL);
        // SAFETY: Guided DSK returns at most one point per cut, and we allocate eight slots for four cuts.
        let cuts = unsafe {
            spice.observation().limb_points(
                &CurveMethod::guided(surface),
                "BENNU",
                et,
                "IAU_BENNU",
                AberrationCorrection::NONE,
                LimbCorrectionLocus::Center,
                "EARTH",
                NORTH,
                FRAC_PI_2,
                4,
                4.0,
                1e-12,
                8,
            )?
        };
        assert_eq!(cuts.iter().map(Vec::len).collect::<Vec<_>>(), [0, 1, 1, 0]);
        assert_that!(cuts[1][0].point.x, near(0.26067352773342, 1e-6));
        Ok(())
    }
}
