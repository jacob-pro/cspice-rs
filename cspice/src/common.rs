//! Miscellaneous enums and structures.
use crate::string::CStrExt;
use cspice_sys::SpiceChar;
use std::ffi::CStr;

pub(crate) static SET: &CStr = c"SET";
pub(crate) static GET: &CStr = c"GET";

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
    pub(crate) unsafe fn as_spice_char(&self) -> *mut SpiceChar {
        match &self {
            AberrationCorrection::NONE => c"NONE",
            AberrationCorrection::LT => c"LT",
            AberrationCorrection::LT_S => c"LT+S",
            AberrationCorrection::CN => c"CN",
            AberrationCorrection::CN_S => c"CN+S",
            AberrationCorrection::XLT => c"XLT",
            AberrationCorrection::XLT_S => c"XLT+S",
            AberrationCorrection::XCN => c"XCN",
            AberrationCorrection::XCN_S => c"XCN+S",
        }
        .as_spice_ptr()
    }
}
