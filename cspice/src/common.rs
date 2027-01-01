//! Shared types and conversions.
use cspice_sys::{SpiceBoolean, SpiceDouble, SPICEFALSE};
use std::ffi::CStr;

pub(crate) static SET: &CStr = c"SET";
pub(crate) static GET: &CStr = c"GET";

#[inline]
pub(crate) fn as_bool(value: SpiceBoolean) -> bool {
    value != SPICEFALSE as SpiceBoolean
}

/// A value that CSPICE can read or write as a fixed-size array.
///
/// # Safety
/// Implementors must have the layout and valid bit patterns of
/// `[SpiceDouble; N]`, with fields in CSPICE component order.
pub(crate) unsafe trait SpiceArray<const N: usize>: Sized {
    /// The caller must not write through this input pointer.
    fn slice_ptr(values: &[Self]) -> *mut [SpiceDouble; N] {
        values.as_ptr().cast_mut().cast()
    }

    fn slice_mut_ptr(values: &mut [Self]) -> *mut [SpiceDouble; N] {
        values.as_mut_ptr().cast()
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
#[allow(non_camel_case_types)]
pub enum AberrationCorrection {
    NONE,
    LT,
    LT_S,
    CN,
    CN_S,
    XLT,
    XLT_S,
    XCN,
    XCN_S,
}

impl AberrationCorrection {
    pub(crate) fn as_c_str(&self) -> &'static CStr {
        match self {
            Self::NONE => c"NONE",
            Self::LT => c"LT",
            Self::LT_S => c"LT+S",
            Self::CN => c"CN",
            Self::CN_S => c"CN+S",
            Self::XLT => c"XLT",
            Self::XLT_S => c"XLT+S",
            Self::XCN => c"XCN",
            Self::XCN_S => c"XCN+S",
        }
    }
}
