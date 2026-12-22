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

/// Allows you to pass a Rust string that will automatically be converted into a nul terminated C
/// string. Alternatively you can pass an existing &SpiceString as an argument so that the string
/// does not need to be converted on each call.
pub struct StringParam<'a>(Cow<'a, SpiceStr>);

impl StringParam<'_> {
    /// Returns the owned string, copying only if the argument was borrowed.
    pub fn into_owned(self) -> SpiceString {
        self.0.into_owned()
    }
}

impl<S: AsRef<str>> From<S> for StringParam<'_> {
    /// # Panics
    ///
    /// Panics if the Rust string contains a NUL byte (`\0`), even at the end.
    fn from(s: S) -> Self {
        Self(Cow::Owned(SpiceString::from(s)))
    }
}

impl<'a> From<&'a SpiceStr> for StringParam<'a> {
    fn from(s: &'a SpiceStr) -> Self {
        Self(Cow::Borrowed(s))
    }
}

impl<'a> From<&'a SpiceString> for StringParam<'a> {
    fn from(s: &'a SpiceString) -> Self {
        Self(Cow::Borrowed(s))
    }
}

impl From<SpiceString> for StringParam<'_> {
    fn from(s: SpiceString) -> Self {
        Self(Cow::Owned(s))
    }
}

impl Deref for StringParam<'_> {
    type Target = SpiceStr;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
