//! Functions for working with 3D Vectors.
//!
//! See [Performing simple operations on 3D vectors](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/info/mostused.html#U)
use crate::common::SpiceArray;
use crate::coordinates::Rectangular;
use cspice_sys::{vsep_c, SpiceDouble};
use derive_more::{Deref, DerefMut, From, Into};
use std::marker::PhantomData;

/// A 3D vector
#[repr(transparent)]
#[derive(Copy, Clone, Debug, Default, PartialEq, From, Into, Deref, DerefMut)]
pub struct Vector3D(pub [SpiceDouble; 3]);

// SAFETY: Transparent wrapper around three doubles.
unsafe impl SpiceArray<3> for Vector3D {}

/// Vector operations available through [`crate::CSpice::vectors`].
pub struct VectorOps(pub(crate) PhantomData<*mut ()>);

impl VectorOps {
    /// Find the separation angle in radians between two double precision, 3-dimensional vectors.
    /// This angle is defined as zero if either vector is zero.
    ///
    /// See [vsep_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/vsep_c.html)
    pub fn separation_angle(&self, first: &Vector3D, second: &Vector3D) -> SpiceDouble {
        unsafe {
            vsep_c(
                first.as_ptr() as *mut SpiceDouble,
                second.as_ptr() as *mut SpiceDouble,
            )
        }
    }
}

impl From<Rectangular> for Vector3D {
    fn from(rect: Rectangular) -> Self {
        Self(rect.into_array())
    }
}

impl From<Vector3D> for Rectangular {
    fn from(vector: Vector3D) -> Self {
        Self::from_array(vector.0)
    }
}

#[cfg(test)]
mod tests {
    use super::Vector3D;
    use crate::CSpice;
    use googletest::prelude::*;
    use std::f64::consts::FRAC_PI_2;

    #[test]
    fn separation_angle() {
        let spice = CSpice::acquire();
        let x = Vector3D([1.0, 0.0, 0.0]);
        let y = Vector3D([0.0, 1.0, 0.0]);

        let angle = spice.vectors().separation_angle(&x, &y);
        assert_that!(angle, near(FRAC_PI_2, 1e-12));

        let zero_angle = spice.vectors().separation_angle(&x, &Vector3D::default());
        assert_that!(zero_angle, eq(0.0));
    }
}
