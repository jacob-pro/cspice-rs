//! Functions for converting between Rust strings and SPICE (C) strings.
use cspice_sys::SpiceChar;
use ref_cast::RefCast;
use std::borrow::{Borrow, Cow};
use std::ffi::{CStr, CString};
use std::fmt::{Debug, Display, Formatter};
use std::ops::Deref;

/// An owned nul terminated C string that can be used as input to SPICE functions.
///
/// A SpiceString can be created from a Rust &str type using [SpiceString::from].
#[derive(Clone, Eq, PartialEq, Hash)]
pub struct SpiceString(pub CString);

impl Debug for SpiceString {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "SpiceString({})", self.as_str())
    }
}

impl Display for SpiceString {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.as_str())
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
#[derive(RefCast, Eq, PartialEq, Hash)]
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

    #[inline]
    pub fn as_str(&self) -> Cow<'_, str> {
        self.0.to_string_lossy()
    }
}

impl Debug for SpiceStr {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "SpiceStr({})", self.as_str())
    }
}

impl Display for SpiceStr {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.as_str())
    }
}

/// Internal static C strings used when calling SPICE APIs.
///
/// Should be created using the [static_spice_str!] macro to ensure nul termination.
#[derive(Copy, Clone)]
pub(crate) struct StaticSpiceStr(pub &'static str);

impl StaticSpiceStr {
    pub(crate) unsafe fn as_mut_ptr(&self) -> *mut SpiceChar {
        self.0.as_ptr() as *mut SpiceChar
    }
}

macro_rules! static_spice_str {
    ($input:literal) => {
        StaticSpiceStr(concat!($input, "\0"))
    };
}
pub(crate) use static_spice_str;

impl From<&SpiceStr> for SpiceString {
    fn from(s: &SpiceStr) -> Self {
        s.to_owned()
    }
}

/// Converts Rust strings to NUL-terminated strings and reuses existing SPICE strings.
pub trait IntoSpiceStr {
    /// Either an owned [SpiceString] or a borrowed [SpiceStr].
    type Output: Deref<Target = SpiceStr> + Into<SpiceString>;

    /// Converts the input without copying existing SPICE strings.
    ///
    /// # Panics
    ///
    /// Panics if a Rust string contains a NUL byte, even at the end.
    fn into_spice_str(self) -> Self::Output;
}

impl<S: AsRef<str>> IntoSpiceStr for S {
    type Output = SpiceString;

    fn into_spice_str(self) -> Self::Output {
        SpiceString::from(self)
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
