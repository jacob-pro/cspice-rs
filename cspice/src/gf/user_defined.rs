//! Geometry Finder searches with user-defined conditions and quantities.

use super::callbacks::{self, Callbacks};
use super::{check_workspace, GfOps, Relation};
use crate::string::CStrExt;
use crate::time::Et;
use crate::window::Window;
use crate::Error;
use cspice_sys::{gfudb_c, gfuds_c, uddf_c, udf_c, SpiceDouble, SpiceInt, SPICE_GF_NWMAX};

/// How [`GfOps::user_defined_scalar_search`] determines whether the quantity is decreasing.
#[derive(Clone, Copy)]
pub enum Decreasing<'a> {
    /// Use [uddc_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/uddc_c.html)
    /// to estimate the derivative at each epoch using samples at `et ± dt`.
    /// The non-zero half-interval `dt` is in TDB seconds, independent of the search step.
    Numerical(SpiceDouble),
    /// Return true where the quantity is decreasing.
    Custom(&'a dyn Fn(Et) -> Result<bool, Error>),
}

// N0067 uddf_c reads the result of qderiv_ even when zero dt leaves it unwritten.
fn check_dt(dt: SpiceDouble) {
    assert_ne!(dt, 0.0, "derivative interval must be non-zero");
}

impl GfOps {
    /// Estimate the first derivative of `quantity` per TDB second at `et`.
    /// CSPICE samples the function at `et - dt` and `et + dt`. Either sign of
    /// `dt` is accepted. This operation can be used inside a search callback.
    ///
    /// See [uddf_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/uddf_c.html).
    ///
    /// # Panics
    ///
    /// Panics if `dt` is zero.
    pub fn derivative(
        &self,
        quantity: impl Fn(Et) -> Result<SpiceDouble, Error>,
        et: Et,
        dt: SpiceDouble,
    ) -> Result<SpiceDouble, Error> {
        check_dt(dt);
        self.with_callbacks(Callbacks::Derivative(&quantity), || {
            let mut derivative = 0.0;
            unsafe { uddf_c(Some(callbacks::scalar), et.value, dt, &mut derivative) };
            Ok(derivative)
        })
    }

    /// Find intervals when `condition` is true. Choose a step in TDB seconds
    /// shorter than the shortest event and gap of interest.
    ///
    /// The callback can capture a CSPICE handle and propagate errors with `?`.
    /// See [gfudb_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gfudb_c.html).
    ///
    /// ```
    /// use cspice::{CSpice, Error, window::Window};
    /// let spice = CSpice::acquire();
    /// let mut confine = spice.windows().from_interval([-10.0, 10.0])?;
    /// let mut output = Window::new(1);
    /// spice.gf().user_defined_boolean_search(
    ///     |et| Ok(et.value.abs() < 2.0), 0.5, &mut confine, &mut output,
    /// )?;
    /// assert_eq!(output.cardinality(), 1);
    /// # Ok::<(), Error>(())
    /// ```
    pub fn user_defined_boolean_search(
        &self,
        condition: impl Fn(Et) -> Result<bool, Error>,
        step_size: SpiceDouble,
        confine: &mut Window,
        output: &mut Window,
    ) -> Result<(), Error> {
        self.with_callbacks(Callbacks::Boolean(&condition), || {
            // The predicate captures its inputs directly. CSPICE still expects a scalar function.
            unsafe {
                gfudb_c(
                    Some(udf_c),
                    Some(callbacks::predicate),
                    step_size,
                    confine.as_mut_cell(),
                    output.as_mut_cell(),
                );
            }
            Ok(())
        })
    }

    /// Find times when a user-defined scalar satisfies a numerical relationship.
    /// Use a step in TDB seconds short enough to resolve monotone intervals.
    /// With [`Decreasing::Numerical`], the quantity must also be defined at the
    /// sampled epochs on either side of the confinement window.
    ///
    /// See [gfuds_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gfuds_c.html).
    ///
    /// # Panics
    ///
    /// Panics for a zero numerical derivative interval or a nested search.
    #[allow(clippy::too_many_arguments)]
    pub fn user_defined_scalar_search(
        &self,
        quantity: impl Fn(Et) -> Result<SpiceDouble, Error>,
        decreasing: Decreasing<'_>,
        relation: Relation,
        step_size: SpiceDouble,
        intervals: SpiceInt,
        confine: &mut Window,
        output: &mut Window,
    ) -> Result<(), Error> {
        check_workspace(intervals, SPICE_GF_NWMAX);
        let (relate, refval, adjust) = relation.spice_args();
        if let Decreasing::Numerical(dt) = decreasing {
            check_dt(dt);
        }
        let callbacks = Callbacks::Scalar {
            quantity: &quantity,
            decreasing,
        };
        self.with_callbacks(callbacks, || {
            unsafe {
                gfuds_c(
                    Some(callbacks::scalar),
                    Some(callbacks::predicate),
                    relate.as_spice_ptr(),
                    refval,
                    adjust,
                    step_size,
                    intervals,
                    confine.as_mut_cell(),
                    output.as_mut_cell(),
                );
            }
            Ok(())
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::CSpice;
    use googletest::prelude::{assert_that, near};

    #[test]
    fn derivative_accepts_either_interval_sign() -> Result<(), Error> {
        let spice = CSpice::acquire();
        for dt in [-0.5, 0.5] {
            let rate = spice
                .gf()
                .derivative(|et| Ok(et.value.powi(2)), Et::new(3.0), dt)?;
            assert_that!(rate, near(6.0, 1e-12));
        }
        Ok(())
    }

    #[test]
    #[should_panic(expected = "derivative interval must be non-zero")]
    fn derivative_rejects_zero_interval() {
        let spice = CSpice::acquire();
        spice
            .gf()
            .derivative(|et| Ok(et.value), Et::new(0.0), 0.0)
            .unwrap();
    }

    #[test]
    fn derivative_preserves_callback_error() -> Result<(), Error> {
        let spice = CSpice::acquire();
        let error = spice
            .gf()
            .derivative(
                |et| {
                    spice
                        .frames()
                        .position_transform("J2000", "UNKNOWN_FRAME", et)?;
                    Ok(0.0)
                },
                Et::new(0.0),
                1.0,
            )
            .unwrap_err();
        assert_eq!(
            error.as_spice_error().unwrap().short_message,
            "SPICE(UNKNOWNFRAME)"
        );
        let rate = spice
            .gf()
            .derivative(|et| Ok(et.value), Et::new(0.0), 1.0)?;
        assert_that!(rate, near(1.0, 1e-12));
        Ok(())
    }

    #[test]
    fn predicate_error_is_returned_and_search_can_be_reused() -> Result<(), Error> {
        let spice = CSpice::acquire();
        let mut confine = spice.windows().from_interval([0.0, 10.0])?;
        let mut output = Window::new(2);
        let error = spice
            .gf()
            .user_defined_boolean_search(
                |et| {
                    spice
                        .frames()
                        .position_transform("J2000", "UNKNOWN_FRAME", et)?;
                    Ok(true)
                },
                1.0,
                &mut confine,
                &mut output,
            )
            .unwrap_err();
        assert_eq!(
            error.as_spice_error().unwrap().short_message,
            "SPICE(UNKNOWNFRAME)"
        );
        spice.windows().clear(&mut output);
        spice
            .gf()
            .user_defined_boolean_search(|_| Ok(true), 1.0, &mut confine, &mut output)?;
        assert_eq!(output.cardinality(), 1);
        Ok(())
    }

    #[test]
    fn scalar_relations() -> Result<(), Error> {
        let spice = CSpice::acquire();
        let mut confine = spice.windows().from_interval([-3.0, 3.0])?;
        let mut output = Window::new(2);
        for (relation, sign, expected) in [
            (Relation::LessThan(4.0), 1.0, [-2.0, 2.0]),
            (Relation::GreaterThan(-4.0), -1.0, [-2.0, 2.0]),
            (Relation::AbsMin { adjust: 1.0 }, 1.0, [-1.0, 1.0]),
            (Relation::AbsMax { adjust: 1.0 }, -1.0, [-1.0, 1.0]),
            (Relation::LocalMin, 1.0, [0.0, 0.0]),
            (Relation::LocalMax, -1.0, [0.0, 0.0]),
        ] {
            spice.gf().user_defined_scalar_search(
                |et| Ok(sign * et.value.powi(2)),
                Decreasing::Numerical(0.1),
                relation,
                0.5,
                100,
                &mut confine,
                &mut output,
            )?;
            assert_eq!(output.cardinality(), 1, "{relation:?}");
            let [start, end] = output.as_slice()[0];
            assert_that!(start, near(expected[0], 1e-6));
            assert_that!(end, near(expected[1], 1e-6));
        }
        Ok(())
    }

    #[test]
    fn user_defined_searches_agree() -> Result<(), Error> {
        let spice = CSpice::acquire();
        let mut confine = spice.windows().from_interval([-10.0, 10.0])?;
        let mut output = Window::new(2);
        let offset = 1.25;
        let square = |et: Et| (et.value - offset).powi(2);
        spice.gf().user_defined_boolean_search(
            |et| Ok(square(et) < 4.0),
            0.5,
            &mut confine,
            &mut output,
        )?;
        assert_eq!(output.cardinality(), 1);
        let [start, end] = output.as_slice()[0];
        assert_that!(start, near(offset - 2.0, 1e-6));
        assert_that!(end, near(offset + 2.0, 1e-6));

        for decreasing in [
            Decreasing::Custom(&|et| Ok(et.value < offset)),
            Decreasing::Numerical(0.1),
            Decreasing::Custom(&|et| Ok(spice.gf().derivative(|t| Ok(square(t)), et, 0.1)? < 0.0)),
        ] {
            spice.gf().user_defined_scalar_search(
                |et| Ok(square(et)),
                decreasing,
                Relation::EqualTo(4.0),
                0.5,
                100,
                &mut confine,
                &mut output,
            )?;
            assert_eq!(output.cardinality(), 2);
            assert_that!(output.as_slice()[0][0], near(start, 1e-6));
            assert_that!(output.as_slice()[1][0], near(end, 1e-6));
        }
        Ok(())
    }
}
