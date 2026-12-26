//! Shared types and conversions.
use crate::coordinates::Rectangular;
use crate::string::CStrExt;
use crate::vector::Vector3D;
use cspice_sys::{SpiceBoolean, SpiceChar, SpiceDouble, SPICEFALSE};
use derive_more::Into;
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

/// A Cartesian state vector consisting of position and velocity.
#[derive(Copy, Clone, Debug, Default, PartialEq, Into)]
pub struct State {
    pub position: Rectangular,
    pub velocity: Vector3D,
}

impl From<[SpiceDouble; 6]> for State {
    fn from(state: [SpiceDouble; 6]) -> Self {
        Self {
            position: Rectangular::from([state[0], state[1], state[2]]),
            velocity: Vector3D([state[3], state[4], state[5]]),
        }
    }
}

impl From<State> for [SpiceDouble; 6] {
    fn from(state: State) -> Self {
        let Rectangular { x, y, z } = state.position;
        let Vector3D([vx, vy, vz]) = state.velocity;
        [x, y, z, vx, vy, vz]
    }
}
