//! Functions for converting between Rust strings and SPICE (C) strings.
use cspice_sys::SpiceChar;
use std::borrow::Cow;
use std::ffi::{CStr, CString};
use std::ops::Deref;

/// Borrows the bytes through the first NUL in a SPICE output buffer.
pub(crate) fn c_str_from_buffer(buffer: &[SpiceChar]) -> &CStr {
    // SAFETY: SpiceChar is c_char, with the size and alignment of u8. Every byte is valid.
    let u8slice = unsafe { std::slice::from_raw_parts(buffer.as_ptr() as *const u8, buffer.len()) };
    CStr::from_bytes_until_nul(u8slice).expect("missing NUL terminator")
}

/// Converts Rust strings to NUL-terminated strings and reuses existing C string buffers.
pub trait IntoSpiceStr {
    /// Either an owned [CString] or a borrowed [CStr].
    type Output: Deref<Target = CStr> + Into<CString>;

    /// Converts the input without copying existing C strings.
    ///
    /// # Panics
    ///
    /// Panics if a Rust string contains a NUL byte, even at the end.
    fn into_spice_str(self) -> Self::Output;
}

impl IntoSpiceStr for &str {
    type Output = CString;

    fn into_spice_str(self) -> Self::Output {
        CString::new(self).unwrap()
    }
}

impl IntoSpiceStr for String {
    type Output = CString;

    fn into_spice_str(self) -> Self::Output {
        CString::new(self).unwrap()
    }
}

impl IntoSpiceStr for &String {
    type Output = CString;

    fn into_spice_str(self) -> Self::Output {
        self.as_str().into_spice_str()
    }
}

impl IntoSpiceStr for Cow<'_, str> {
    type Output = CString;

    fn into_spice_str(self) -> Self::Output {
        match self {
            Cow::Borrowed(s) => s.into_spice_str(),
            Cow::Owned(s) => s.into_spice_str(),
        }
    }
}

impl<'a> IntoSpiceStr for &'a CStr {
    type Output = &'a CStr;

    fn into_spice_str(self) -> Self::Output {
        self
    }
}

impl<'a> IntoSpiceStr for &'a CString {
    type Output = &'a CStr;

    fn into_spice_str(self) -> Self::Output {
        self
    }
}

impl IntoSpiceStr for CString {
    type Output = CString;

    fn into_spice_str(self) -> Self::Output {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn into_spice_str_converts_rust_strings() {
        fn assert_copied(input: impl AsRef<str> + IntoSpiceStr<Output = CString>) {
            let original = input.as_ref().as_ptr();
            let output = input.into_spice_str();
            assert_eq!(output.as_c_str(), c"EARTH");
            assert_ne!(output.as_bytes().as_ptr(), original);
        }

        let name = String::from("EARTH");
        assert_copied("EARTH");
        assert_copied(&name);
        assert_copied(Cow::Borrowed("EARTH"));

        // Owned strings may reuse their allocation if there is room for the NUL.
        assert_eq!(name.into_spice_str().as_c_str(), c"EARTH");
        let owned = Cow::<str>::Owned(String::from("EARTH"));
        assert_eq!(owned.into_spice_str().as_c_str(), c"EARTH");
    }

    #[test]
    fn into_spice_str_reuses_buffers() {
        fn assert_reused(input: impl IntoSpiceStr, original_ptr: *const SpiceChar) {
            let output = input.into_spice_str();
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
