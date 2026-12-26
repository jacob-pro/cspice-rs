//! Functions for managing SPICE kernels.
use crate::common::as_bool;
use crate::error::get_last_error;
use crate::string::{c_str_from_buffer, CStrExt, TryIntoSpiceStr};
use crate::{Error, SpiceError};
use cspice_sys::{furnsh_c, kclear_c, kdata_c, kinfo_c, ktotal_c, unload_c, SpiceChar};
use std::ffi::CString;
use std::marker::PhantomData;

/// Kernel management operations available through [`crate::CSpice::kernels`].
pub struct KernelOps(pub(crate) PhantomData<*mut ()>);

impl KernelOps {
    /// Load one or more SPICE kernels into a program.
    ///
    /// See [furnsh_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/furnsh_c.html).
    pub fn furnish(&self, file: impl TryIntoSpiceStr) -> Result<(), Error> {
        unsafe {
            furnsh_c(file.into_spice_str()?.as_spice_ptr());
        };
        get_last_error().map_err(Error::Spice)
    }

    /// Unload a SPICE kernel.
    ///
    /// See [unload_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/unload_c.html).
    pub fn unload(&self, file: impl TryIntoSpiceStr) -> Result<(), Error> {
        unsafe {
            unload_c(file.into_spice_str()?.as_spice_ptr());
        };
        get_last_error().map_err(Error::Spice)
    }

    /// Unload all kernels and clear the process-wide kernel pool.
    ///
    /// See [kclear_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/kclear_c.html).
    pub fn clear(&self) -> Result<(), SpiceError> {
        unsafe { kclear_c() };
        get_last_error()
    }

    /// Count kernels loaded via [Self::furnish] matching a type filter
    /// such as `"ALL"`, `"TEXT"` or `"SPK CK"`.
    ///
    /// See [ktotal_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ktotal_c.html).
    pub fn total(&self, kind: impl TryIntoSpiceStr) -> Result<usize, Error> {
        let mut total = 0;
        unsafe { ktotal_c(kind.into_spice_str()?.as_spice_ptr(), &mut total) };
        get_last_error()?;
        Ok(total as usize)
    }

    /// Return a snapshot of loaded kernels in load order, filtered by kind.
    ///
    /// See [kdata_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/kdata_c.html).
    pub fn loaded(&self, kind: impl TryIntoSpiceStr) -> Result<Vec<KernelInfo>, Error> {
        let kind = kind.into_spice_str()?;
        let count = self.total(&*kind)?;
        let mut kernels = Vec::with_capacity(count);
        for index in 0..count {
            let mut file = [0; FILE_LEN];
            let mut ty = [0; TYPE_LEN];
            let mut source = [0; FILE_LEN];
            let mut handle = 0;
            let mut found = 0;
            unsafe {
                kdata_c(
                    index as i32,
                    kind.as_spice_ptr(),
                    FILE_LEN as i32,
                    TYPE_LEN as i32,
                    FILE_LEN as i32,
                    file.as_mut_ptr(),
                    ty.as_mut_ptr(),
                    source.as_mut_ptr(),
                    &mut handle,
                    &mut found,
                );
            }
            get_last_error()?;
            kernels.push(KernelInfo::from_parts(
                c_str_from_buffer(&file).to_owned(),
                &ty,
                &source,
                handle,
            ));
        }
        Ok(kernels)
    }

    /// Look up a kernel by its filename as loaded. Returns `None` if it isn't loaded.
    ///
    /// See [kinfo_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/kinfo_c.html).
    pub fn info(&self, file: impl TryIntoSpiceStr) -> Result<Option<KernelInfo>, Error> {
        let file = file.into_spice_str()?;
        let mut ty = [0; TYPE_LEN];
        let mut source = [0; FILE_LEN];
        let mut handle = 0;
        let mut found = 0;
        unsafe {
            kinfo_c(
                file.as_spice_ptr(),
                TYPE_LEN as i32,
                FILE_LEN as i32,
                ty.as_mut_ptr(),
                source.as_mut_ptr(),
                &mut handle,
                &mut found,
            );
        }
        get_last_error()?;
        Ok(as_bool(found).then(|| KernelInfo::from_parts(file.into(), &ty, &source, handle)))
    }
}

// KEEPER stores 255-character filenames and 8-character types. Allow a trailing NUL.
const FILE_LEN: usize = 256;
const TYPE_LEN: usize = 9;

/// Metadata for a loaded kernel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KernelInfo {
    /// Filename used to load the kernel.
    pub file: CString,
    /// CSPICE kernel type, e.g. `"TEXT"`, `"META"` or `"SPK"`.
    pub kind: CString,
    /// Meta-kernel that loaded this file, or `None` for a direct load.
    pub source: Option<CString>,
    /// Binary file handle at query time. Unloading the kernel may invalidate it.
    pub handle: Option<i32>,
}

impl KernelInfo {
    fn from_parts(file: CString, ty: &[SpiceChar], source: &[SpiceChar], handle: i32) -> Self {
        Self {
            file,
            kind: c_str_from_buffer(ty).to_owned(),
            source: (source[0] != 0).then(|| c_str_from_buffer(source).to_owned()),
            handle: (handle != 0).then_some(handle),
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::CSpice;

    #[test]
    fn test_furnish() {
        let spice = CSpice::acquire();
        let error = spice.kernels().furnish("NON_EXISTENT_FILE").unwrap_err();
        assert_eq!(
            error.as_spice_error().unwrap().short_message,
            "SPICE(NOSUCHFILE)"
        );
    }
}
