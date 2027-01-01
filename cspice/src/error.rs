//! Functions relating to error handling.
use crate::common::{as_bool, SET};
use crate::string::{c_str_from_buffer, CStrExt};
use crate::CSpice;
use cspice_sys::{
    erract_c, errdev_c, failed_c, getmsg_c, reset_c, trcdep_c, trcnam_c, trcoff_c, SpiceInt,
    SPICE_ERROR_LMSGLN, SPICE_ERROR_MODLEN, SPICE_ERROR_SMSGLN, SPICE_ERROR_XMSGLN,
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
    /// A Geometry Finder search observed an interrupt request.
    #[error("Operation was interrupted")]
    Interrupted,
}

impl Error {
    /// Returns the diagnostics if CSPICE reported a failure.
    pub fn as_spice_error(&self) -> Option<&SpiceError> {
        match self {
            Self::Spice(error) => Some(error),
            _ => None,
        }
    }
}

/// An error that occurred in SPICE.
#[derive(Debug, Clone, Error)]
#[error(
    "{short_message}\n\n{explanation}\n\n{long_message}{}{}",
    if .traceback.is_empty() { "" } else { "\n\nTraceback:\n" },
    .traceback.join(" --> ")
)]
pub struct SpiceError {
    pub short_message: String,
    pub explanation: String,
    pub long_message: String,
    /// CSPICE routine names, ordered from the outermost call to the innermost.
    pub traceback: Vec<String>,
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
        let mut depth = 0;
        trcdep_c(&mut depth);
        let traceback = (0..depth)
            .map(|index| {
                let mut name = [0; SPICE_ERROR_MODLEN as usize];
                trcnam_c(index, name.len() as SpiceInt, name.as_mut_ptr());
                c_str_from_buffer(&name).to_string_lossy().into_owned()
            })
            .collect();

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
            traceback,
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

impl CSpice<'_> {
    /// Permanently disables CSPICE traceback collection for the entire process.
    ///
    /// Tracing is enabled by default. Disabling it can improve performance, but
    /// dropping this handle cannot restore it. Subsequent errors retain their
    /// messages and have an empty [`SpiceError::traceback`].
    ///
    /// See [trcoff_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/trcoff_c.html).
    pub fn disable_tracing(&self) {
        unsafe { trcoff_c() };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::GET;

    #[test]
    fn captures_traceback() -> Result<(), Error> {
        let spice = CSpice::acquire();
        let error = spice.kernels().furnish("NON_EXISTENT_FILE").unwrap_err();
        let error = error.as_spice_error().unwrap();
        assert_eq!(error.traceback, ["furnsh_c", "FURNSH", "ZZLDKER"]);
        assert!(error
            .to_string()
            .ends_with("Traceback:\nfurnsh_c --> FURNSH --> ZZLDKER"));
        Ok(())
    }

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
