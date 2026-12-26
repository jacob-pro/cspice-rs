//! Functions relating to error handling.
use crate::common::{as_bool, SET};
use crate::string::{c_str_from_buffer, CStrExt};
use cspice_sys::{
    erract_c, errdev_c, failed_c, getmsg_c, qcktrc_c, reset_c, SpiceInt, SPICE_ERROR_LMSGLN,
    SPICE_ERROR_SMSGLN, SPICE_ERROR_TRCLEN, SPICE_ERROR_XMSGLN,
};
use thiserror::Error;

/// An error from a CSPICE operation or its input conversion.
#[derive(Debug, Clone, Error)]
pub enum Error {
    /// CSPICE reported a failure.
    #[error(transparent)]
    Spice(#[from] SpiceError),
    /// A Rust string contained a NUL byte.
    #[error(transparent)]
    Nul(#[from] std::ffi::NulError),
}

impl Error {
    /// Returns the CSPICE diagnostics, or `None` for an input conversion error.
    pub fn as_spice_error(&self) -> Option<&SpiceError> {
        match self {
            Self::Spice(error) => Some(error),
            Self::Nul(_) => None,
        }
    }
}

/// An error that occurred in SPICE.
#[derive(Debug, Clone, Error)]
#[error("{short_message}\n\n{explanation}\n\n{long_message}\n\nTraceback:\n{traceback}")]
pub struct SpiceError {
    pub short_message: String,
    pub explanation: String,
    pub long_message: String,
    pub traceback: String,
}

/// Tests, retrieves, and resets the last error if it is present. Otherwise returns Ok.
///
/// For context see [CSPICE Error Handling](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/req/error.html#Testing%20the%20Error%20Status).
#[inline]
pub(crate) fn get_last_error() -> Result<(), SpiceError> {
    unsafe {
        if !as_bool(failed_c()) {
            return Ok(());
        }

        // Gather error info
        let mut short_message = [0; SPICE_ERROR_SMSGLN as usize];
        getmsg_c(
            c"SHORT".as_spice_ptr(),
            short_message.len() as SpiceInt,
            short_message.as_mut_ptr(),
        );
        let mut explanation = [0; SPICE_ERROR_XMSGLN as usize];
        getmsg_c(
            c"EXPLAIN".as_spice_ptr(),
            explanation.len() as SpiceInt,
            explanation.as_mut_ptr(),
        );
        let mut long_message = [0; SPICE_ERROR_LMSGLN as usize];
        getmsg_c(
            c"LONG".as_spice_ptr(),
            long_message.len() as SpiceInt,
            long_message.as_mut_ptr(),
        );
        let mut traceback = [0; SPICE_ERROR_TRCLEN as usize];
        qcktrc_c(traceback.len() as SpiceInt, traceback.as_mut_ptr());

        // Reset last error
        reset_c();

        Err(SpiceError {
            short_message: c_str_from_buffer(&short_message)
                .to_string_lossy()
                .into_owned(),
            explanation: c_str_from_buffer(&explanation)
                .to_string_lossy()
                .into_owned(),
            long_message: c_str_from_buffer(&long_message)
                .to_string_lossy()
                .into_owned(),
            traceback: c_str_from_buffer(&traceback).to_string_lossy().into_owned(),
        })
    }
}

/// Return control to Rust on errors and suppress CSPICE's own diagnostics.
pub(crate) fn configure_error_handling() {
    unsafe { erract_c(SET.as_spice_ptr(), 0, c"RETURN".as_spice_ptr()) };
    get_last_error().unwrap();

    unsafe { errdev_c(SET.as_spice_ptr(), 0, c"NULL".as_spice_ptr()) };
    get_last_error().unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::GET;
    use crate::CSpice;

    #[test]
    fn error_defaults() -> Result<(), SpiceError> {
        let _spice = CSpice::acquire();
        let mut action = [0; 20];
        let mut device = [0; 255];
        unsafe {
            erract_c(
                GET.as_spice_ptr(),
                action.len() as SpiceInt,
                action.as_mut_ptr(),
            );
            errdev_c(
                GET.as_spice_ptr(),
                device.len() as SpiceInt,
                device.as_mut_ptr(),
            );
        }
        get_last_error()?;
        assert_eq!(c_str_from_buffer(&action).to_string_lossy(), "RETURN");
        assert_eq!(c_str_from_buffer(&device).to_string_lossy(), "NULL");
        Ok(())
    }
}
