//! Functions for managing SPICE kernels.
use crate::error::get_last_error;
use crate::string::{SpiceStr, StringParam};
use crate::Error;
use cspice_sys::{furnsh_c, kclear_c, kdata_c, kinfo_c, ktotal_c, unload_c, SpiceChar};
use std::marker::PhantomData;

/// Kernel management operations available through [`crate::CSpice::kernels`].
pub struct KernelOps(pub(crate) PhantomData<*mut ()>);

impl KernelOps {
    /// Load one or more SPICE kernels into a program.
    ///
    /// See [furnsh_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/furnsh_c.html).
    pub fn furnish<'f, F: Into<StringParam<'f>>>(&self, file: F) -> Result<(), Error> {
        unsafe {
            furnsh_c(file.into().as_mut_ptr());
        };
        get_last_error()
    }

    /// Unload a SPICE kernel.
    ///
    /// See [unload_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/unload_c.html).
    pub fn unload<'f, F: Into<StringParam<'f>>>(&self, file: F) -> Result<(), Error> {
        unsafe {
            unload_c(file.into().as_mut_ptr());
        };
        get_last_error()
    }

    /// Unload all kernels and clear the process-wide kernel pool.
    ///
    /// See [kclear_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/kclear_c.html).
    pub fn clear(&self) -> Result<(), Error> {
        unsafe { kclear_c() };
        get_last_error()
    }

    /// Count kernels loaded via [Self::furnish] matching a type filter
    /// such as `"ALL"`, `"TEXT"` or `"SPK CK"`.
    ///
    /// See [ktotal_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ktotal_c.html).
    pub fn total<'k, K: Into<StringParam<'k>>>(&self, kind: K) -> Result<usize, Error> {
        let mut total = 0;
        unsafe { ktotal_c(kind.into().as_mut_ptr(), &mut total) };
        get_last_error()?;
        Ok(total as usize)
    }

    /// Return a snapshot of loaded kernels in load order, filtered by kind.
    ///
    /// See [kdata_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/kdata_c.html).
    pub fn loaded<'k, K: Into<StringParam<'k>>>(&self, kind: K) -> Result<Vec<KernelInfo>, Error> {
        let kind = kind.into();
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
                    kind.as_mut_ptr(),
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
                SpiceStr::from_buffer(&file).to_string(),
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
    pub fn info<'f, F: Into<StringParam<'f>>>(&self, file: F) -> Result<Option<KernelInfo>, Error> {
        let file = file.into();
        let mut ty = [0; TYPE_LEN];
        let mut source = [0; FILE_LEN];
        let mut handle = 0;
        let mut found = 0;
        unsafe {
            kinfo_c(
                file.as_mut_ptr(),
                TYPE_LEN as i32,
                FILE_LEN as i32,
                ty.as_mut_ptr(),
                source.as_mut_ptr(),
                &mut handle,
                &mut found,
            );
        }
        get_last_error()?;
        Ok((found != 0).then(|| KernelInfo::from_parts(file.to_string(), &ty, &source, handle)))
    }
}

// KEEPER stores 255-character filenames and 8-character types. Allow a trailing NUL.
const FILE_LEN: usize = 256;
const TYPE_LEN: usize = 9;

/// Metadata for a loaded kernel.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KernelInfo {
    /// Filename used to load the kernel.
    pub file: String,
    /// CSPICE kernel type, e.g. `"TEXT"`, `"META"` or `"SPK"`.
    pub kind: String,
    /// Meta-kernel that loaded this file, or `None` for a direct load.
    pub source: Option<String>,
    /// Binary file handle at query time. Unloading the kernel may invalidate it.
    pub handle: Option<i32>,
}

impl KernelInfo {
    fn from_parts(file: String, ty: &[SpiceChar], source: &[SpiceChar], handle: i32) -> Self {
        let source = SpiceStr::from_buffer(source).to_string();
        Self {
            file,
            kind: SpiceStr::from_buffer(ty).to_string(),
            source: (!source.is_empty()).then_some(source),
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
        assert_eq!(error.short_message, "SPICE(NOSUCHFILE)");
    }
}
