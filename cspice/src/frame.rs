//! Reference frame discovery, transformations and construction.
use crate::common::as_bool;
use crate::coordinates::RectangularState;
use crate::error::get_last_error;
use crate::set::Set;
use crate::string::{c_str_from_buffer, CStrExt, TryIntoSpiceStr};
use crate::time::Et;
use crate::vector::Vector3D;
use crate::{Error, SpiceError};
use cspice_sys::{
    bltfrm_c, ccifrm_c, cidfrm_c, cnmfrm_c, frame_c, frinfo_c, frmnam_c, kplfrm_c, namfrm_c,
    pxform_c, pxfrm2_c, sxform_c, tkfram_c, twovec_c, twovxf_c, SpiceDouble, SpiceInt,
    SPICE_FRMTYP_ALL, SPICE_FRMTYP_CK, SPICE_FRMTYP_DYN, SPICE_FRMTYP_INERTL, SPICE_FRMTYP_PCK,
    SPICE_FRMTYP_SWTCH, SPICE_FRMTYP_TK, SPICE_NFRAME_NINERT, SPICE_NFRAME_NNINRT,
};
use derive_more::{Deref, DerefMut, From, Into};
use std::ffi::CString;
use std::marker::PhantomData;

// Frame names contain at most 32 characters plus the NUL terminator.
const NAME_LEN: usize = 33;

/// Total number of built-in reference frames in the CSPICE toolkit.
pub const BUILT_IN_FRAME_COUNT: usize = (SPICE_NFRAME_NINERT + SPICE_NFRAME_NNINRT) as usize;

/// A frame ID and its associated name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    pub id: SpiceInt,
    pub name: CString,
}

/// The mechanism used by SPICE to determine a frame's orientation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameClass {
    Inertial,
    Pck,
    Ck,
    Tk,
    Dynamic,
    Switch,
    /// A class code outside the set recognized by this wrapper.
    Unknown(SpiceInt),
}

impl From<SpiceInt> for FrameClass {
    fn from(code: SpiceInt) -> Self {
        match code as u32 {
            SPICE_FRMTYP_INERTL => Self::Inertial,
            SPICE_FRMTYP_PCK => Self::Pck,
            SPICE_FRMTYP_CK => Self::Ck,
            SPICE_FRMTYP_TK => Self::Tk,
            SPICE_FRMTYP_DYN => Self::Dynamic,
            SPICE_FRMTYP_SWTCH => Self::Switch,
            _ => Self::Unknown(code),
        }
    }
}

impl From<FrameClass> for SpiceInt {
    fn from(class: FrameClass) -> Self {
        match class {
            FrameClass::Inertial => SPICE_FRMTYP_INERTL as SpiceInt,
            FrameClass::Pck => SPICE_FRMTYP_PCK as SpiceInt,
            FrameClass::Ck => SPICE_FRMTYP_CK as SpiceInt,
            FrameClass::Tk => SPICE_FRMTYP_TK as SpiceInt,
            FrameClass::Dynamic => SPICE_FRMTYP_DYN as SpiceInt,
            FrameClass::Switch => SPICE_FRMTYP_SWTCH as SpiceInt,
            FrameClass::Unknown(code) => code,
        }
    }
}

/// The center body and class-specific identifiers of a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameInfo {
    pub center: SpiceInt,
    pub class: FrameClass,
    pub class_id: SpiceInt,
}

/// Coordinate axis to align with a vector or constrain to a plane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    X = 1,
    Y = 2,
    Z = 3,
}

/// Rotation acting on a position column vector, indexed by row then column.
#[derive(Copy, Clone, Debug, PartialEq, From, Into, Deref, DerefMut)]
pub struct Rotation(pub [[SpiceDouble; 3]; 3]);

/// Matrix acting on a column of position followed by velocity, indexed by row then column.
#[derive(Copy, Clone, Debug, PartialEq, From, Into, Deref, DerefMut)]
pub struct StateTransform(pub [[SpiceDouble; 6]; 6]);

/// Reference frame operations available through [`crate::CSpice::frames`].
pub struct FrameOps(pub(crate) PhantomData<*mut ()>);

impl FrameOps {
    /// Look up a frame ID by name, returning `None` for unknown names.
    ///
    /// See [namfrm_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/namfrm_c.html).
    pub fn id(&self, name: impl TryIntoSpiceStr) -> Result<Option<SpiceInt>, Error> {
        let mut id = 0;
        unsafe { namfrm_c(name.into_spice_str()?.as_spice_ptr(), &mut id) };
        get_last_error()?;
        Ok((id != 0).then_some(id))
    }

    /// Look up a frame name by ID, returning `None` for unknown IDs.
    ///
    /// See [frmnam_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/frmnam_c.html).
    pub fn name(&self, id: SpiceInt) -> Option<CString> {
        let mut name = [0; NAME_LEN];
        unsafe { frmnam_c(id, NAME_LEN as SpiceInt, name.as_mut_ptr()) };
        get_last_error().expect("frame name buffer is valid and sufficiently large");
        (name[0] != 0).then(|| c_str_from_buffer(&name).to_owned())
    }

    /// Return the center, class and class ID of a known frame.
    ///
    /// See [frinfo_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/frinfo_c.html).
    pub fn info(&self, id: SpiceInt) -> Result<Option<FrameInfo>, SpiceError> {
        let (mut center, mut class, mut class_id, mut found) = (0, 0, 0, 0);
        unsafe { frinfo_c(id, &mut center, &mut class, &mut class_id, &mut found) };
        get_last_error()?;
        Ok(as_bool(found).then_some(FrameInfo {
            center,
            class: class.into(),
            class_id,
        }))
    }

    /// Find a frame and its center body ID by class and class-specific ID.
    ///
    /// See [ccifrm_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ccifrm_c.html).
    pub fn by_class(
        &self,
        class: FrameClass,
        class_id: SpiceInt,
    ) -> Result<Option<(Frame, SpiceInt)>, SpiceError> {
        let (mut id, mut center, mut found) = (0, 0, 0);
        let mut name = [0; NAME_LEN];
        unsafe {
            ccifrm_c(
                class.into(),
                class_id,
                NAME_LEN as SpiceInt,
                &mut id,
                name.as_mut_ptr(),
                &mut center,
                &mut found,
            )
        };
        get_last_error()?;
        Ok(as_bool(found).then(|| {
            (
                Frame {
                    id,
                    name: c_str_from_buffer(&name).to_owned(),
                },
                center,
            )
        }))
    }

    /// Find the preferred frame associated with a body ID.
    ///
    /// See [cidfrm_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/cidfrm_c.html).
    pub fn for_body_id(&self, body: SpiceInt) -> Result<Option<Frame>, SpiceError> {
        let (mut id, mut found) = (0, 0);
        let mut name = [0; NAME_LEN];
        unsafe {
            cidfrm_c(
                body,
                NAME_LEN as SpiceInt,
                &mut id,
                name.as_mut_ptr(),
                &mut found,
            )
        };
        get_last_error()?;
        Ok(as_bool(found).then(|| Frame {
            id,
            name: c_str_from_buffer(&name).to_owned(),
        }))
    }

    /// Find the preferred frame associated with a body name.
    ///
    /// See [cnmfrm_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/cnmfrm_c.html).
    pub fn for_body_name(&self, body: impl TryIntoSpiceStr) -> Result<Option<Frame>, Error> {
        let (mut id, mut found) = (0, 0);
        let mut name = [0; NAME_LEN];
        unsafe {
            cnmfrm_c(
                body.into_spice_str()?.as_spice_ptr(),
                NAME_LEN as SpiceInt,
                &mut id,
                name.as_mut_ptr(),
                &mut found,
            )
        };
        get_last_error()?;
        Ok(as_bool(found).then(|| Frame {
            id,
            name: c_str_from_buffer(&name).to_owned(),
        }))
    }

    /// Replace `ids` with built-in frame IDs of the given class.
    /// Pass `None` to include all classes.
    ///
    /// Allocate at least [`BUILT_IN_FRAME_COUNT`] entries, even when filtering by class.
    ///
    /// See [bltfrm_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/bltfrm_c.html).
    pub fn built_in(&self, class: Option<FrameClass>, ids: &mut Set) -> Result<(), SpiceError> {
        unsafe {
            bltfrm_c(
                class.map_or(SPICE_FRMTYP_ALL, SpiceInt::from),
                ids.as_mut_cell(),
            )
        };
        get_last_error()
    }

    /// Replace `ids` with frame IDs defined in the kernel pool for the given class.
    /// Pass `None` to include all classes.
    ///
    /// See [kplfrm_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/kplfrm_c.html).
    pub fn kernel_pool(&self, class: Option<FrameClass>, ids: &mut Set) -> Result<(), SpiceError> {
        unsafe {
            kplfrm_c(
                class.map_or(SPICE_FRMTYP_ALL, SpiceInt::from),
                ids.as_mut_cell(),
            )
        };
        get_last_error()
    }

    /// Rotate positions from one frame to another at a common epoch.
    ///
    /// See [pxform_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/pxform_c.html).
    pub fn position_transform(
        &self,
        from: impl TryIntoSpiceStr,
        to: impl TryIntoSpiceStr,
        et: Et,
    ) -> Result<Rotation, Error> {
        let mut rotation = Rotation([[0.0; 3]; 3]);
        unsafe {
            pxform_c(
                from.into_spice_str()?.as_spice_ptr(),
                to.into_spice_str()?.as_spice_ptr(),
                et.value,
                rotation.as_mut_ptr(),
            )
        };
        get_last_error()?;
        Ok(rotation)
    }

    /// Rotate positions from the source frame at `from_et` to the destination frame at `to_et`.
    ///
    /// See [pxfrm2_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/pxfrm2_c.html).
    pub fn position_transform_at_epochs(
        &self,
        from: impl TryIntoSpiceStr,
        to: impl TryIntoSpiceStr,
        from_et: Et,
        to_et: Et,
    ) -> Result<Rotation, Error> {
        let mut rotation = Rotation([[0.0; 3]; 3]);
        unsafe {
            pxfrm2_c(
                from.into_spice_str()?.as_spice_ptr(),
                to.into_spice_str()?.as_spice_ptr(),
                from_et.value,
                to_et.value,
                rotation.as_mut_ptr(),
            )
        };
        get_last_error()?;
        Ok(rotation)
    }

    /// Transform positions and velocities between frames at a common epoch.
    ///
    /// See [sxform_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/sxform_c.html).
    pub fn state_transform(
        &self,
        from: impl TryIntoSpiceStr,
        to: impl TryIntoSpiceStr,
        et: Et,
    ) -> Result<StateTransform, Error> {
        let mut transform = StateTransform([[0.0; 6]; 6]);
        unsafe {
            sxform_c(
                from.into_spice_str()?.as_spice_ptr(),
                to.into_spice_str()?.as_spice_ptr(),
                et.value,
                transform.as_mut_ptr(),
            )
        };
        get_last_error()?;
        Ok(transform)
    }

    /// Return the rotation from a fixed-offset TK frame to its base frame and the base frame ID.
    ///
    /// See [tkfram_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/tkfram_c.html).
    pub fn fixed_offset(&self, class_id: SpiceInt) -> Result<(Rotation, SpiceInt), SpiceError> {
        let mut rotation = Rotation([[0.0; 3]; 3]);
        let (mut base, mut found) = (0, 0);
        unsafe { tkfram_c(class_id, rotation.as_mut_ptr(), &mut base, &mut found) };
        get_last_error()?;
        Ok((rotation, base))
    }

    /// Construct right-handed orthonormal X, Y and Z axes with X along the input direction.
    /// A zero input yields the standard basis.
    ///
    /// See [frame_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/frame_c.html).
    pub fn basis(&self, mut x: Vector3D) -> [Vector3D; 3] {
        let mut y = Vector3D::default();
        let mut z = Vector3D::default();
        unsafe { frame_c(x.as_mut_ptr(), y.as_mut_ptr(), z.as_mut_ptr()) };
        [x, y, z]
    }

    /// Rotate into a frame whose `axis` lies along `direction` and whose `plane_axis`
    /// lies in the plane spanned by `direction` and `plane`, towards `plane`.
    ///
    /// See [twovec_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/twovec_c.html).
    pub fn from_vectors(
        &self,
        mut direction: Vector3D,
        axis: Axis,
        mut plane: Vector3D,
        plane_axis: Axis,
    ) -> Result<Rotation, SpiceError> {
        let mut rotation = Rotation([[0.0; 3]; 3]);
        unsafe {
            twovec_c(
                direction.as_mut_ptr(),
                axis as SpiceInt,
                plane.as_mut_ptr(),
                plane_axis as SpiceInt,
                rotation.as_mut_ptr(),
            )
        };
        get_last_error()?;
        Ok(rotation)
    }

    /// Construct the state transformation into a moving frame as in [Self::from_vectors],
    /// using the velocities to determine the rate of rotation.
    ///
    /// See [twovxf_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/twovxf_c.html).
    pub fn from_states(
        &self,
        direction: RectangularState,
        axis: Axis,
        plane: RectangularState,
        plane_axis: Axis,
    ) -> Result<StateTransform, SpiceError> {
        let mut direction = <[SpiceDouble; 6]>::from(direction);
        let mut plane = <[SpiceDouble; 6]>::from(plane);
        let mut transform = StateTransform([[0.0; 6]; 6]);
        unsafe {
            twovxf_c(
                direction.as_mut_ptr(),
                axis as SpiceInt,
                plane.as_mut_ptr(),
                plane_axis as SpiceInt,
                transform.as_mut_ptr(),
            )
        };
        get_last_error()?;
        Ok(transform)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::cspice_with_test_kernels;
    use crate::CSpice;
    use googletest::prelude::{assert_that, near};

    #[test]
    fn frame_lookup() -> Result<(), Error> {
        let spice = CSpice::acquire();
        assert_eq!(spice.frames().id("j2000")?, Some(1));
        assert_eq!(spice.frames().name(1).as_deref(), Some(c"J2000"));
        assert_eq!(spice.frames().id("UNKNOWN_FRAME")?, None);
        assert_eq!(spice.frames().name(0), None);
        assert_eq!(spice.frames().info(0)?, None);
        assert_eq!(spice.frames().for_body_name("UNKNOWN_BODY")?, None);

        let earth = spice.frames().for_body_id(399)?.unwrap();
        assert_eq!(earth.name.as_c_str(), c"IAU_EARTH");
        assert_eq!(
            spice.frames().for_body_name("Earth")?.as_ref(),
            Some(&earth)
        );
        let info = spice.frames().info(earth.id)?.unwrap();
        assert_eq!(
            info,
            FrameInfo {
                center: 399,
                class: FrameClass::Pck,
                class_id: 399
            }
        );
        assert_eq!(
            spice.frames().by_class(info.class, info.class_id)?,
            Some((earth, 399))
        );
        Ok(())
    }

    #[test]
    fn unknown_frame_class_round_trip() {
        let class = FrameClass::from(999);
        assert_eq!(class, FrameClass::Unknown(999));
        assert_eq!(SpiceInt::from(class), 999);
    }

    #[test]
    fn kernel_frames() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let mut ids = Set::new(BUILT_IN_FRAME_COUNT);
        spice
            .frames()
            .built_in(Some(FrameClass::Inertial), &mut ids)?;
        assert!(ids.contains(1));
        assert!(!ids.contains(10013));
        spice.frames().built_in(None, &mut ids)?;
        assert_eq!(ids.cardinality(), BUILT_IN_FRAME_COUNT);
        assert!(ids.contains(10013));

        spice.frames().kernel_pool(Some(FrameClass::Tk), &mut ids)?;
        assert_eq!(ids.as_slice(), &[31000, 31001, 31009]);
        spice.frames().kernel_pool(None, &mut ids)?;
        assert_eq!(ids.as_slice(), &[31000, 31001, 31008, 31009]);
        let info = spice.frames().info(31008)?.unwrap();
        assert_eq!(info.center, 301);
        assert_eq!(info.class, FrameClass::Pck);
        assert!(spice.frames().fixed_offset(info.class_id).is_err());

        let (rotation, base) = spice.frames().fixed_offset(31009)?;
        assert_eq!(base, 31008);
        let z_angle = (67.8526_f64 / 3600.).to_radians();
        assert_that!(
            (-rotation[1][0]).atan2(rotation[0][0]),
            near(z_angle, 1e-14)
        );
        assert_eq!(
            spice.frames().position_transform(
                "MOON_ME_DE440_ME421",
                "MOON_PA_DE440",
                Et::new(0.)
            )?,
            rotation
        );
        Ok(())
    }

    #[test]
    fn position_transform_at_epochs() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let spin = spice.frames().position_transform_at_epochs(
            "IAU_EARTH",
            "IAU_EARTH",
            Et::new(0.),
            Et::new(21_600.),
        )?;
        // Earth rotates slightly more than 90 degrees in six hours.
        assert_that!(spin[0][0], near(-0.004300503984392272, 1e-14));
        assert_that!(spin[0][1], near(0.9999907527899846, 1e-14));
        Ok(())
    }

    #[test]
    fn inertial_transforms() -> Result<(), Error> {
        let spice = CSpice::acquire();
        assert!(spice
            .frames()
            .position_transform("UNKNOWN_FRAME", "J2000", Et::new(0.))
            .is_err());
        let rotation = spice
            .frames()
            .position_transform("J2000", "ECLIPJ2000", Et::new(0.))?;
        assert_that!(rotation[1][2], near(0.3977771559319137, 1e-14));
        let transform = spice
            .frames()
            .state_transform("J2000", "ECLIPJ2000", Et::new(0.))?;
        for i in 0..3 {
            assert_eq!(transform[i][..3], rotation[i]);
            assert_eq!(transform[i + 3][3..], rotation[i]);
        }
        Ok(())
    }

    #[test]
    fn construct_frame() -> Result<(), SpiceError> {
        let spice = CSpice::acquire();
        let x = Vector3D([1., 0., 0.]);
        let y = Vector3D([0., 1., 0.]);
        let z = Vector3D([0., 0., 1.]);
        assert_eq!(spice.frames().basis(Vector3D::default()), [x, y, z]);
        assert_eq!(
            spice.frames().from_vectors(y, Axis::X, z, Axis::Y)?,
            Rotation::from([y.0, z.0, x.0])
        );
        let direction = RectangularState::from([1., 0., 0., 0., 1., 0.]);
        let plane = RectangularState::from([0., 1., 0., -1., 0., 0.]);
        let transform = spice
            .frames()
            .from_states(direction, Axis::X, plane, Axis::Y)?;
        assert_eq!(transform[3], [0., 1., 0., 1., 0., 0.]);
        assert_eq!(transform[4], [-1., 0., 0., 0., 1., 0.]);
        Ok(())
    }
}
