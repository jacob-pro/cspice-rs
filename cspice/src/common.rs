//! Shared types and conversions.
use cspice_sys::{SpiceBoolean, SPICEFALSE};
use std::ffi::CStr;

pub(crate) static SET: &CStr = c"SET";
pub(crate) static GET: &CStr = c"GET";

#[inline]
pub(crate) fn as_bool(value: SpiceBoolean) -> bool {
    value != SPICEFALSE as SpiceBoolean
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
