//! Functions for loading and unloading SPICE Kernels.
use crate::error::get_last_error;
use crate::string::StringParam;
use crate::Error;
use cspice_sys::{furnsh_c, unload_c};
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
