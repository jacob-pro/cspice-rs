//! Functions for converting between Rust strings and SPICE (C) strings.
use cspice_sys::SpiceChar;
use std::borrow::Cow;
use std::ffi::{CStr, CString, NulError};
use std::ops::Deref;

pub(crate) trait CStrExt {
    /// Returns a read-only input pointer for CSPICE bindings that require a mutable pointer.
    /// The pointer must not be written through or used after the string is dropped.
    ///
    /// `let ptr = input.into_spice_str()?.as_spice_ptr();` leaves a dangling pointer
    /// if the conversion creates a temporary [CString], which drops at the semicolon.
    /// Pass the pointer directly to the FFI call or bind the converted string to a
    /// local variable first so it lives through the call.
    fn as_spice_ptr(&self) -> *mut SpiceChar;
}

impl CStrExt for CStr {
    #[inline]
    fn as_spice_ptr(&self) -> *mut SpiceChar {
        self.as_ptr().cast_mut()
    }
}

/// Borrows the bytes through the first NUL in a SPICE output buffer.
pub(crate) fn c_str_from_buffer(buffer: &[SpiceChar]) -> &CStr {
    // SAFETY: SpiceChar is c_char, with the size and alignment of u8. Every byte is valid.
    let u8slice = unsafe { std::slice::from_raw_parts(buffer.as_ptr() as *const u8, buffer.len()) };
    CStr::from_bytes_until_nul(u8slice).expect("missing NUL terminator")
}

/// Converts Rust strings to NUL-terminated strings and reuses existing C string buffers.
pub trait TryIntoSpiceStr {
    /// Either an owned [CString] or a borrowed [CStr].
    type Output: Deref<Target = CStr> + Into<CString>;

    /// Converts the input without copying existing C strings.
    ///
    /// # Errors
    ///
    /// Returns [NulError] if a Rust string contains a NUL byte, even at the end.
    fn into_spice_str(self) -> Result<Self::Output, NulError>;
}

impl TryIntoSpiceStr for &str {
    type Output = CString;

    fn into_spice_str(self) -> Result<Self::Output, NulError> {
        CString::new(self)
    }
}

impl TryIntoSpiceStr for String {
    type Output = CString;

    fn into_spice_str(self) -> Result<Self::Output, NulError> {
        CString::new(self)
    }
}

impl TryIntoSpiceStr for &String {
    type Output = CString;

    fn into_spice_str(self) -> Result<Self::Output, NulError> {
        self.as_str().into_spice_str()
    }
}

impl TryIntoSpiceStr for Cow<'_, str> {
    type Output = CString;

    fn into_spice_str(self) -> Result<Self::Output, NulError> {
        match self {
            Cow::Borrowed(s) => s.into_spice_str(),
            Cow::Owned(s) => s.into_spice_str(),
        }
    }
}

impl<'a> TryIntoSpiceStr for &'a CStr {
    type Output = &'a CStr;

    fn into_spice_str(self) -> Result<Self::Output, NulError> {
        Ok(self)
    }
}

impl<'a> TryIntoSpiceStr for &'a CString {
    type Output = &'a CStr;

    fn into_spice_str(self) -> Result<Self::Output, NulError> {
        Ok(self)
    }
}

impl TryIntoSpiceStr for CString {
    type Output = CString;

    fn into_spice_str(self) -> Result<Self::Output, NulError> {
        Ok(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn try_into_spice_str_converts_rust_strings() {
        fn assert_copied(input: impl AsRef<str> + TryIntoSpiceStr<Output = CString>) {
            let original = input.as_ref().as_ptr();
            let output = input.into_spice_str().unwrap();
            assert_eq!(output.as_c_str(), c"EARTH");
            assert_ne!(output.as_bytes().as_ptr(), original);
        }

        let name = String::from("EARTH");
        assert_copied("EARTH");
        assert_copied(&name);
        assert_copied(Cow::Borrowed("EARTH"));

        // Owned strings may reuse their allocation if there is room for the NUL.
        assert_eq!(name.into_spice_str().unwrap().as_c_str(), c"EARTH");
        let owned = Cow::<str>::Owned(String::from("EARTH"));
        assert_eq!(owned.into_spice_str().unwrap().as_c_str(), c"EARTH");
    }

    #[test]
    fn try_into_spice_str_rejects_nul_bytes() {
        let name = String::from("EARTH\0");
        assert_eq!(name.into_spice_str().unwrap_err().nul_position(), 5);
        let body = Cow::Borrowed("M\0ARS");
        assert_eq!(body.into_spice_str().unwrap_err().nul_position(), 1);
    }

    #[test]
    fn try_into_spice_str_reuses_buffers() {
        fn assert_reused(input: impl TryIntoSpiceStr, original_ptr: *const SpiceChar) {
            let output = input.into_spice_str().unwrap();
            assert_eq!(&*output, c"EARTH");
            assert_eq!(output.as_ptr(), original_ptr);
        }

        let c_str = c"EARTH";
        assert_reused(c_str, c_str.as_ptr());

        let c_string = CString::from(c_str);
        let c_string_ptr = c_string.as_ptr();
        assert_reused(&c_string, c_string_ptr);
        assert_reused(c_string, c_string_ptr);
    }
}
