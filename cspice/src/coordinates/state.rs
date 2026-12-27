//! State vectors and conversions to and from CSPICE six-element arrays.
use super::Rectangular;
use crate::vector::Vector3D;
use cspice_sys::SpiceDouble;
use derive_more::Into;

/// A rectangular state vector consisting of position and velocity.
#[derive(Copy, Clone, Debug, Default, PartialEq, Into)]
pub struct RectangularState {
    pub position: Rectangular,
    pub velocity: Vector3D,
}

impl From<[SpiceDouble; 6]> for RectangularState {
    fn from(state: [SpiceDouble; 6]) -> Self {
        Self {
            position: Rectangular::from([state[0], state[1], state[2]]),
            velocity: Vector3D([state[3], state[4], state[5]]),
        }
    }
}

impl From<RectangularState> for [SpiceDouble; 6] {
    fn from(state: RectangularState) -> Self {
        let Rectangular { x, y, z } = state.position;
        let Vector3D([vx, vy, vz]) = state.velocity;
        [x, y, z, vx, vy, vz]
    }
}
