//! Body and surface identifiers and body constants.
use crate::common::as_bool;
use crate::error::get_last_error;
use crate::string::{c_str_from_buffer, CStrExt, TryIntoSpiceStr};
use crate::{Error, SpiceError};
use cspice_sys::{
    bodc2n_c, bodc2s_c, boddef_c, bodfnd_c, bodn2c_c, bods2c_c, bodvcd_c, bodvrd_c, srfc2s_c,
    srfcss_c, srfs2c_c, srfscc_c, SpiceDouble, SpiceInt, SPICE_SRF_SFNMLN,
};
use std::ffi::CString;
use std::marker::PhantomData;

// CSPICE allows 36 characters in a body name plus the NUL terminator.
const BODY_NAME_LEN: usize = 37;

/// Body operations available through [`crate::CSpice::bodies`].
pub struct BodyOps(pub(crate) PhantomData<*mut ()>);

impl BodyOps {
    /// Look up a registered body name. Unknown names return `None`.
    ///
    /// See [bodn2c_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/bodn2c_c.html).
    pub fn id(&self, name: impl TryIntoSpiceStr) -> Result<Option<SpiceInt>, Error> {
        let mut id = 0;
        let mut found = 0;
        unsafe { bodn2c_c(name.into_spice_str()?.as_spice_ptr(), &mut id, &mut found) };
        get_last_error()?;
        Ok(as_bool(found).then_some(id))
    }

    /// Resolve a body name or decimal ID. Numeric IDs need no registered name.
    ///
    /// See [bods2c_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/bods2c_c.html).
    pub fn resolve_id(&self, name_or_id: impl TryIntoSpiceStr) -> Result<Option<SpiceInt>, Error> {
        let mut id = 0;
        let mut found = 0;
        unsafe {
            bods2c_c(
                name_or_id.into_spice_str()?.as_spice_ptr(),
                &mut id,
                &mut found,
            )
        };
        get_last_error()?;
        Ok(as_bool(found).then_some(id))
    }

    /// Return the preferred body name, or `None` for an unknown ID.
    ///
    /// See [bodc2n_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/bodc2n_c.html).
    pub fn name(&self, id: SpiceInt) -> Result<Option<CString>, SpiceError> {
        let mut name = [0; BODY_NAME_LEN];
        let mut found = 0;
        unsafe { bodc2n_c(id, name.len() as SpiceInt, name.as_mut_ptr(), &mut found) };
        get_last_error()?;
        Ok(as_bool(found).then(|| c_str_from_buffer(&name).to_owned()))
    }

    /// Return the preferred body name, falling back to the decimal ID.
    ///
    /// See [bodc2s_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/bodc2s_c.html).
    pub fn name_or_id(&self, id: SpiceInt) -> Result<CString, SpiceError> {
        let mut name = [0; BODY_NAME_LEN];
        unsafe { bodc2s_c(id, name.len() as SpiceInt, name.as_mut_ptr()) };
        get_last_error()?;
        Ok(c_str_from_buffer(&name).to_owned())
    }

    /// Define a process-wide body mapping that outlives this handle.
    /// The new name becomes the preferred name for the ID. Existing aliases
    /// for that ID remain valid. Kernel mappings take precedence.
    ///
    /// See [boddef_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/boddef_c.html).
    pub fn define(&self, name: impl TryIntoSpiceStr, id: SpiceInt) -> Result<(), Error> {
        unsafe { boddef_c(name.into_spice_str()?.as_spice_ptr(), id) };
        get_last_error()?;
        Ok(())
    }

    /// Check whether the kernel pool contains the case-sensitive item for this body.
    ///
    /// See [bodfnd_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/bodfnd_c.html).
    pub fn has_constant(&self, id: SpiceInt, item: impl TryIntoSpiceStr) -> Result<bool, Error> {
        let found = unsafe { bodfnd_c(id, item.into_spice_str()?.as_spice_ptr()) };
        get_last_error()?;
        Ok(as_bool(found))
    }

    /// Read a numeric body constant and return the populated prefix of `values`.
    /// The item is case-sensitive, for example `RADII`. Missing items, non-numeric
    /// values and insufficient space in the destination produce CSPICE errors.
    ///
    /// See [bodvcd_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/bodvcd_c.html).
    pub fn constants<'a>(
        &self,
        id: SpiceInt,
        item: impl TryIntoSpiceStr,
        values: &'a mut [SpiceDouble],
    ) -> Result<&'a [SpiceDouble], Error> {
        let mut count = 0;
        let capacity = SpiceInt::try_from(values.len()).unwrap_or(SpiceInt::MAX);
        unsafe {
            bodvcd_c(
                id,
                item.into_spice_str()?.as_spice_ptr(),
                capacity,
                &mut count,
                values.as_mut_ptr(),
            )
        };
        get_last_error()?;
        Ok(&values[..count as usize])
    }

    /// Read [constants](Self::constants) using a body name or decimal ID and return the populated
    /// prefix of `values`.
    ///
    /// See [bodvrd_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/bodvrd_c.html).
    pub fn constants_by_name<'a>(
        &self,
        body: impl TryIntoSpiceStr,
        item: impl TryIntoSpiceStr,
        values: &'a mut [SpiceDouble],
    ) -> Result<&'a [SpiceDouble], Error> {
        let mut count = 0;
        let capacity = SpiceInt::try_from(values.len()).unwrap_or(SpiceInt::MAX);
        unsafe {
            bodvrd_c(
                body.into_spice_str()?.as_spice_ptr(),
                item.into_spice_str()?.as_spice_ptr(),
                capacity,
                &mut count,
                values.as_mut_ptr(),
            )
        };
        get_last_error()?;
        Ok(&values[..count as usize])
    }

    /// Resolve a surface name or decimal surface ID for a body ID.
    ///
    /// See [srfscc_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/srfscc_c.html).
    pub fn surface_id(
        &self,
        body_id: SpiceInt,
        surface: impl TryIntoSpiceStr,
    ) -> Result<Option<SpiceInt>, Error> {
        let mut id = 0;
        let mut found = 0;
        unsafe {
            srfscc_c(
                surface.into_spice_str()?.as_spice_ptr(),
                body_id,
                &mut id,
                &mut found,
            )
        };
        get_last_error()?;
        Ok(as_bool(found).then_some(id))
    }

    /// Resolve a surface name or decimal surface ID for a body name or decimal ID.
    ///
    /// See [srfs2c_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/srfs2c_c.html).
    pub fn surface_id_by_body_name(
        &self,
        body: impl TryIntoSpiceStr,
        surface: impl TryIntoSpiceStr,
    ) -> Result<Option<SpiceInt>, Error> {
        let mut id = 0;
        let mut found = 0;
        unsafe {
            srfs2c_c(
                surface.into_spice_str()?.as_spice_ptr(),
                body.into_spice_str()?.as_spice_ptr(),
                &mut id,
                &mut found,
            )
        };
        get_last_error()?;
        Ok(as_bool(found).then_some(id))
    }

    /// Return the mapped surface name for a body ID, or `None` if unmapped.
    ///
    /// See [srfc2s_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/srfc2s_c.html).
    pub fn surface_name(
        &self,
        body_id: SpiceInt,
        surface_id: SpiceInt,
    ) -> Result<Option<CString>, SpiceError> {
        let mut name = [0; SPICE_SRF_SFNMLN as usize];
        let mut found = 0;
        unsafe {
            srfc2s_c(
                surface_id,
                body_id,
                name.len() as SpiceInt,
                name.as_mut_ptr(),
                &mut found,
            )
        };
        get_last_error()?;
        Ok(as_bool(found).then(|| c_str_from_buffer(&name).to_owned()))
    }

    /// Return the mapped surface name for a body name or decimal ID, or `None` if unmapped.
    ///
    /// See [srfcss_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/srfcss_c.html).
    pub fn surface_name_by_body_name(
        &self,
        body: impl TryIntoSpiceStr,
        surface_id: SpiceInt,
    ) -> Result<Option<CString>, Error> {
        let mut name = [0; SPICE_SRF_SFNMLN as usize];
        let mut found = 0;
        unsafe {
            srfcss_c(
                surface_id,
                body.into_spice_str()?.as_spice_ptr(),
                name.len() as SpiceInt,
                name.as_mut_ptr(),
                &mut found,
            )
        };
        get_last_error()?;
        Ok(as_bool(found).then(|| c_str_from_buffer(&name).to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use crate::tests::cspice_with_test_kernels;
    use crate::Error;
    use googletest::prelude::{assert_that, near};

    #[test]
    fn body_identifiers() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        assert_eq!(spice.bodies().id("earth")?, Some(399));
        assert_eq!(spice.bodies().name(399)?.as_deref(), Some(c"EARTH"));
        assert_eq!(spice.bodies().id("123456789")?, None);
        assert_eq!(spice.bodies().resolve_id("123456789")?, Some(123456789));
        assert_eq!(spice.bodies().resolve_id("UNKNOWN BODY")?, None);
        assert_eq!(spice.bodies().name(123456789)?, None);
        assert_eq!(
            spice.bodies().name_or_id(123456789)?.as_c_str(),
            c"123456789"
        );
        assert!(matches!(spice.bodies().id("EAR\0TH"), Err(Error::Nul(_))));
        Ok(())
    }

    #[test]
    fn body_constants() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        assert!(spice.bodies().has_constant(399, "RADII")?);
        assert!(!spice.bodies().has_constant(399, "radii")?);

        let mut values = [0.0; 4];
        let radii = spice.bodies().constants(399, "RADII", &mut values)?;
        assert_eq!(radii.len(), 3);
        assert_that!(radii[0], near(6378.1366, 1e-10));
        assert_that!(radii[1], near(6378.1366, 1e-10));
        assert_that!(radii[2], near(6356.7519, 1e-10));

        let long_axis = spice
            .bodies()
            .constants_by_name("EARTH", "LONG_AXIS", &mut values)?;
        assert_eq!(long_axis.len(), 1);
        assert_that!(long_axis[0], near(0.0, 1e-10));
        Ok(())
    }

    #[test]
    fn constant_errors() {
        let spice = cspice_with_test_kernels();
        let mut value = [0.0];
        let error = spice
            .bodies()
            .constants(399, "RADII", &mut value)
            .unwrap_err();
        assert_eq!(
            error.as_spice_error().unwrap().short_message,
            "SPICE(ARRAYTOOSMALL)"
        );
        let error = spice
            .bodies()
            .constants_by_name("EARTH", "MISSING", &mut value)
            .unwrap_err();
        assert_eq!(
            error.as_spice_error().unwrap().short_message,
            "SPICE(KERNELVARNOTFOUND)"
        );
    }

    #[test]
    fn surface_identifiers() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let bennu = 2101955;
        let name = c"ORX_BENNU_03170MM_SPC_V020";
        let id = 203170020;
        assert_eq!(spice.bodies().surface_id(bennu, name)?, Some(id));
        assert_eq!(
            spice.bodies().surface_id_by_body_name("BENNU", name)?,
            Some(id)
        );
        assert_eq!(
            spice.bodies().surface_name(bennu, id)?.as_deref(),
            Some(name)
        );
        assert_eq!(
            spice
                .bodies()
                .surface_name_by_body_name("2101955", id)?
                .as_deref(),
            Some(name)
        );
        assert_eq!(spice.bodies().surface_id(399, name)?, None);
        assert_eq!(spice.bodies().surface_name(399, id)?, None);
        assert_eq!(spice.bodies().surface_id(bennu, "42")?, Some(42));
        Ok(())
    }
}
