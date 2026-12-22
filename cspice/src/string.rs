//! Functions for converting between Rust strings and SPICE (C) strings.
use cspice_sys::SpiceChar;
use ref_cast::RefCast;
use std::borrow::{Borrow, Cow};
use std::ffi::{CStr, CString};
use std::fmt::{Display, Formatter};
use std::ops::Deref;
use std::str::Utf8Error;

/// An owned nul terminated C string that can be used as input to SPICE functions.
///
/// A SpiceString can be created from a Rust &str type using [SpiceString::from].
#[derive(Debug, Clone, Eq, PartialEq, Hash)]
pub struct SpiceString(CString);

impl Display for SpiceString {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.to_string_lossy())
    }
}

impl<T: AsRef<str>> From<T> for SpiceString {
    /// A SpiceString can be created from a Rust string.
    ///
    /// # Panics
    ///
    /// Panics if the Rust string contains a NUL byte (`\0`)
    #[inline]
    fn from(s: T) -> Self {
        Self(CString::new(s.as_ref()).unwrap())
    }
}

impl SpiceString {
    /// Consumes this string and returns the underlying [CString] without copying.
    #[inline]
    pub fn into_c_string(self) -> CString {
        self.0
    }

    /// Copies the bytes through the first NUL, preserving non-UTF-8 data.
    ///
    /// # Panics
    ///
    /// Panics if the buffer contains no NUL byte.
    #[inline]
    pub fn from_buffer(buffer: &[SpiceChar]) -> Self {
        SpiceStr::from_buffer(buffer).to_owned()
    }
}

impl Deref for SpiceString {
    type Target = SpiceStr;

    fn deref(&self) -> &SpiceStr {
        SpiceStr::from_c_str(&self.0)
    }
}

impl Borrow<SpiceStr> for SpiceString {
    fn borrow(&self) -> &SpiceStr {
        self
    }
}

/// A borrowed NUL-terminated SPICE string. Its owned counterpart is [SpiceString].
#[repr(transparent)]
#[derive(Debug, RefCast, Eq, PartialEq, Hash)]
pub struct SpiceStr(CStr);

impl ToOwned for SpiceStr {
    type Owned = SpiceString;

    fn to_owned(&self) -> SpiceString {
        SpiceString(self.0.to_owned())
    }
}

impl SpiceStr {
    /// Borrows a C string without copying its bytes.
    #[inline]
    pub fn from_c_str(s: &CStr) -> &Self {
        Self::ref_cast(s)
    }

    /// Returns a pointer for SPICE APIs that take a mutable pointer for input.
    ///
    /// # Safety
    ///
    /// This is a mut pointer for compatibility with the SPICE APIs, however it must not actually
    /// be mutated.
    #[inline]
    pub unsafe fn as_mut_ptr(&self) -> *mut SpiceChar {
        self.0.as_ptr() as *mut SpiceChar
    }

    /// Get a SpiceStr (CStr) from a buffer. Intended for reading a buffer containing a string
    /// output from SPICE.
    ///
    /// # Panics
    ///
    /// Panics if the buffer is not nul terminated.
    #[inline]
    pub fn from_buffer(buffer: &[SpiceChar]) -> &Self {
        let u8slice =
            unsafe { std::slice::from_raw_parts(buffer.as_ptr() as *const u8, buffer.len()) };
        Self::from_c_str(CStr::from_bytes_until_nul(u8slice).expect("missing nul terminator"))
    }

    /// Borrows the underlying C string without copying its bytes.
    #[inline]
    pub fn as_c_str(&self) -> &CStr {
        &self.0
    }

    /// Borrows the string as UTF-8, returning an error for invalid byte sequences.
    #[inline]
    pub fn to_str(&self) -> Result<&str, Utf8Error> {
        self.0.to_str()
    }

    /// Borrows valid UTF-8 or allocates a string with invalid sequences replaced by U+FFFD.
    #[inline]
    pub fn to_string_lossy(&self) -> Cow<'_, str> {
        self.0.to_string_lossy()
    }
}

impl Display for SpiceStr {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.to_string_lossy())
    }
}

impl From<&SpiceStr> for SpiceString {
    fn from(s: &SpiceStr) -> Self {
        s.to_owned()
    }
}

/// Converts Rust strings to NUL-terminated strings and reuses C and SPICE string buffers.
pub trait IntoSpiceStr {
    /// Either an owned [SpiceString] or a borrowed [SpiceStr].
    type Output: Deref<Target = SpiceStr> + Into<SpiceString>;

    /// Converts the input without copying existing C or SPICE strings.
    ///
    /// # Panics
    ///
    /// Panics if a Rust string contains a NUL byte, even at the end.
    fn into_spice_str(self) -> Self::Output;
}

macro_rules! impl_rust_string_input {
    ($ty:ty) => {
        impl IntoSpiceStr for $ty {
            type Output = SpiceString;

            fn into_spice_str(self) -> Self::Output {
                SpiceString::from(self)
            }
        }
    };
}

impl_rust_string_input!(&str);
impl_rust_string_input!(String);
impl_rust_string_input!(&String);
impl_rust_string_input!(Cow<'_, str>);

impl<'a> IntoSpiceStr for &'a CStr {
    type Output = &'a SpiceStr;

    fn into_spice_str(self) -> Self::Output {
        SpiceStr::from_c_str(self)
    }
}

impl<'a> IntoSpiceStr for &'a CString {
    type Output = &'a SpiceStr;

    fn into_spice_str(self) -> Self::Output {
        SpiceStr::from_c_str(self)
    }
}

impl IntoSpiceStr for CString {
    type Output = SpiceString;

    fn into_spice_str(self) -> Self::Output {
        SpiceString(self)
    }
}

impl<'a> IntoSpiceStr for &'a SpiceStr {
    type Output = &'a SpiceStr;

    fn into_spice_str(self) -> Self::Output {
        self
    }
}

impl<'a> IntoSpiceStr for &'a SpiceString {
    type Output = &'a SpiceStr;

    fn into_spice_str(self) -> Self::Output {
        self
    }
}

impl IntoSpiceStr for SpiceString {
    type Output = SpiceString;

    fn into_spice_str(self) -> Self::Output {
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn into_spice_str_copies_rust_strings() {
        fn assert_copied(input: impl AsRef<str> + IntoSpiceStr) {
            let original = input.as_ref().as_ptr();
            let output = input.into_spice_str();
            assert_eq!(output.as_c_str(), c"EARTH");
            assert_ne!(output.as_c_str().to_bytes().as_ptr(), original);
        }

        let name = String::from("EARTH");
        assert_copied("EARTH");
        assert_copied(&name);
        assert_copied(name);
        assert_copied(Cow::Borrowed("EARTH"));
        assert_copied(Cow::<str>::Owned(String::from("EARTH")));
    }

    #[test]
    fn into_spice_str_reuses_buffers() {
        fn assert_reused(input: impl IntoSpiceStr, original_ptr: *const SpiceChar) {
            let output = input.into_spice_str();
            assert_eq!(output.as_c_str(), c"EARTH");
            assert_eq!(output.as_c_str().as_ptr(), original_ptr);
        }

        let c_str = c"EARTH";
        assert_reused(c_str, c_str.as_ptr());
        assert_reused(SpiceStr::from_c_str(c_str), c_str.as_ptr());

        let c_string = CString::from(c_str);
        let c_string_ptr = c_string.as_ptr();
        assert_reused(&c_string, c_string_ptr);
        let round_trip = c_string.into_spice_str().into_c_string();
        assert_eq!(round_trip.as_c_str(), c_str);
        assert_eq!(round_trip.as_ptr(), c_string_ptr);

        let spice_string = SpiceString::from("EARTH");
        let spice_string_ptr = spice_string.as_c_str().as_ptr();
        assert_reused(&spice_string, spice_string_ptr);
        assert_reused(spice_string, spice_string_ptr);
    }
}
