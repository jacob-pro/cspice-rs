//! Typed quantity definitions for the general Geometry Finder event search.

use super::callbacks;
use super::{
    check_workspace, GfOps, IlluminationAngle, RelationalOperator, SearchOptions, SearchOutcome,
    SubObserverMethod,
};
use crate::coordinates::{CoordinateComponent, Rectangular};
use crate::observation::SeparationShape;
use crate::string::{CStrExt, TryIntoSpiceStr};
use crate::vector::Vector3D;
use crate::window::Window;
use crate::{AberrationCorrection, Error};
use cspice_sys::{gfevnt_c, SpiceDouble, SpiceInt, SPICE_GFEVNT_MAXPAR, SPICE_GF_NWMAX};
use std::ffi::CStr;

/// Vector whose coordinate is evaluated in a [`GeometricQuantity::Coordinate`] search.
#[derive(Clone, Copy, Debug)]
pub enum CoordinateVector<S> {
    /// Target position relative to the observer.
    Position,
    /// Sub-observer point on the target ellipsoid.
    SubObserver(SubObserverMethod),
    /// Intersection of a ray from the observer with the target ellipsoid.
    SurfaceIntercept {
        direction_frame: S,
        direction: Vector3D,
    },
}

/// Scalar quantity for [`GfOps::event_search`]. Names may be Rust or C strings.
/// Angles are in radians, distances in kilometres and rates in kilometres per second.
#[derive(Clone, Copy, Debug)]
pub enum GeometricQuantity<S> {
    Distance {
        target: S,
    },
    RangeRate {
        target: S,
    },
    PhaseAngle {
        target: S,
        illuminating_body: S,
    },
    AngularSeparation {
        target1: S,
        frame1: S,
        shape1: SeparationShape,
        target2: S,
        frame2: S,
        shape2: SeparationShape,
    },
    /// Supply the ellipsoid surface point in the target-fixed frame.
    IlluminationAngle {
        target: S,
        illuminating_body: S,
        fixed_frame: S,
        angle: IlluminationAngle,
        point: Rectangular,
    },
    /// Use a target-fixed frame for sub-observer and surface intercept points.
    Coordinate {
        target: S,
        frame: S,
        coordinate: CoordinateComponent,
        vector: CoordinateVector<S>,
    },
}

// N0067 copies parameter names and values into 80-byte Fortran strings.
// The C interface needs one additional byte per row for the NUL terminator.
const WIDTH: usize = 81;
const COUNT: usize = SPICE_GFEVNT_MAXPAR as usize;

struct Parameters {
    names: [[u8; WIDTH]; COUNT],
    values: [[u8; WIDTH]; COUNT],
    count: usize,
    doubles: [SpiceDouble; COUNT],
}

impl Parameters {
    fn add(&mut self, name: &str, value: impl TryIntoSpiceStr) -> Result<(), Error> {
        let value = value.into_spice_str()?;
        let bytes = value.to_bytes();
        assert!(bytes.len() < WIDTH, "GF parameter {name} exceeds 80 bytes");
        self.names[self.count][..name.len()].copy_from_slice(name.as_bytes());
        self.values[self.count][..bytes.len()].copy_from_slice(bytes);
        self.count += 1;
        Ok(())
    }

    fn define(
        &mut self,
        quantity: GeometricQuantity<impl TryIntoSpiceStr>,
    ) -> Result<&'static CStr, Error> {
        Ok(match quantity {
            GeometricQuantity::Distance { target } => {
                self.add("TARGET", target)?;
                c"DISTANCE"
            }
            GeometricQuantity::RangeRate { target } => {
                self.add("TARGET", target)?;
                c"RANGE RATE"
            }
            GeometricQuantity::PhaseAngle {
                target,
                illuminating_body,
            } => {
                self.add("TARGET", target)?;
                self.add("ILLUM", illuminating_body)?;
                c"PHASE ANGLE"
            }
            GeometricQuantity::AngularSeparation {
                target1,
                frame1,
                shape1,
                target2,
                frame2,
                shape2,
            } => {
                self.add("TARGET1", target1)?;
                self.add("FRAME1", frame1)?;
                self.add("SHAPE1", shape1.as_c_str())?;
                self.add("TARGET2", target2)?;
                self.add("FRAME2", frame2)?;
                self.add("SHAPE2", shape2.as_c_str())?;
                c"ANGULAR SEPARATION"
            }
            GeometricQuantity::IlluminationAngle {
                target,
                illuminating_body,
                fixed_frame,
                angle,
                point,
            } => {
                self.add("TARGET", target)?;
                self.add("ILLUM", illuminating_body)?;
                self.add("REFERENCE FRAME", fixed_frame)?;
                self.add("ANGTYP", angle.as_c_str())?;
                self.add("METHOD", c"ELLIPSOID")?;
                self.add("SPOINT", c" ")?;
                self.doubles[..3].copy_from_slice(&point.into_array());
                c"ILLUMINATION ANGLE"
            }
            GeometricQuantity::Coordinate {
                target,
                frame,
                coordinate,
                vector,
            } => {
                self.add("TARGET", target)?;
                self.add("COORDINATE SYSTEM", coordinate.system)?;
                self.add("COORDINATE", coordinate.component)?;
                self.add("REFERENCE FRAME", frame)?;
                let (definition, method, direction_frame) = match vector {
                    CoordinateVector::Position => (c"POSITION", c" ", None),
                    CoordinateVector::SubObserver(method) => {
                        (c"SUB-OBSERVER POINT", method.as_c_str(), None)
                    }
                    CoordinateVector::SurfaceIntercept {
                        direction_frame,
                        direction,
                    } => {
                        self.doubles[..3].copy_from_slice(&direction.0);
                        (
                            c"SURFACE INTERCEPT POINT",
                            c"ELLIPSOID",
                            Some(direction_frame.into_spice_str()?),
                        )
                    }
                };
                self.add("VECTOR DEFINITION", definition)?;
                self.add("METHOD", method)?;
                self.add("DREF", direction_frame.as_deref().unwrap_or(c" "))?;
                self.add("DVEC", c" ")?;
                c"COORDINATE"
            }
        })
    }
}

impl GfOps {
    /// Search for a scalar event with per-search tolerance, callbacks and cancellation.
    /// `intervals` sizes the workspace independently of the output window capacity.
    ///
    /// See [gfevnt_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/gfevnt_c.html).
    ///
    /// # Panics
    ///
    /// Panics if a parameter exceeds CSPICE's 80-byte limit or the search is nested.
    ///
    /// ```
    /// use cspice::{AberrationCorrection, CSpice, Error, window::Window};
    /// use cspice::gf::{GeometricQuantity, RelationalOperator, SearchInterrupt, SearchOptions, SearchOutcome};
    ///
    /// let spice = CSpice::acquire();
    /// spice.kernels().furnish("test_data/de432s.bsp")?;
    /// let mut confine = spice.windows().from_interval([0.0, 28.0 * 86400.0])?;
    /// let mut output = Window::new(10);
    /// let interrupt = SearchInterrupt::default();
    /// let mut options = SearchOptions::new(3600.0);
    /// options.interrupt = Some(&interrupt);
    /// // A UI or worker thread can call interrupt() on a clone during the search.
    /// let outcome = spice.gf().event_search(
    ///     GeometricQuantity::Distance { target: "MOON" },
    ///     AberrationCorrection::NONE, "EARTH", RelationalOperator::LT,
    ///     384_400.0, 0.0, &options, 100, &mut confine, &mut output,
    /// )?;
    /// match outcome {
    ///     SearchOutcome::Completed => println!("{:?}", output.as_slice()),
    ///     SearchOutcome::Interrupted => interrupt.clear(),
    /// }
    /// # Ok::<(), Error>(())
    /// ```
    #[allow(clippy::too_many_arguments)]
    pub fn event_search(
        &self,
        quantity: GeometricQuantity<impl TryIntoSpiceStr>,
        aberration_correction: AberrationCorrection,
        observing_body: impl TryIntoSpiceStr,
        relational_operator: RelationalOperator,
        refval: SpiceDouble,
        adjust: SpiceDouble,
        options: &SearchOptions<'_>,
        intervals: SpiceInt,
        confine: &mut Window,
        output: &mut Window,
    ) -> Result<SearchOutcome, Error> {
        check_workspace(intervals, SPICE_GF_NWMAX);
        let mut params = Parameters {
            names: [[0; WIDTH]; COUNT],
            values: [[0; WIDTH]; COUNT],
            count: 0,
            doubles: [0.0; COUNT],
        };
        let name = params.define(quantity)?;
        params.add("OBSERVER", observing_body)?;
        params.add("ABCORR", aberration_correction.as_c_str())?;

        self.run_search(options, output, |output| {
            unsafe {
                gfevnt_c(
                    Some(callbacks::step),
                    Some(callbacks::refine),
                    name.as_spice_ptr(),
                    params.count as SpiceInt,
                    WIDTH as SpiceInt,
                    params.names.as_ptr().cast(),
                    params.values.as_ptr().cast(),
                    params.doubles.as_mut_ptr(),
                    [0; COUNT].as_mut_ptr(),
                    [0; COUNT].as_mut_ptr(),
                    relational_operator.as_c_str().as_spice_ptr(),
                    refval,
                    options.tolerance,
                    adjust,
                    options.progress.is_some().into(),
                    Some(callbacks::start),
                    Some(callbacks::update),
                    Some(callbacks::finish),
                    intervals,
                    options.interrupt.is_some().into(),
                    Some(callbacks::bail),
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
    use crate::coordinates::{Latitudinal, LatitudinalState};
    use crate::gf::{SearchInterrupt, SearchProgress};
    use crate::observation::SurfaceMethod;
    use crate::tests::cspice_with_test_kernels;
    use crate::time::Et;
    use googletest::prelude::{assert_that, near};
    use std::cell::Cell;

    #[test]
    fn general_events_at_j2000() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let mut confine = spice.windows().from_interval([-600.0, 600.0])?;
        let mut output = Window::new(4);
        let et = Et::new(0.0);
        let correction = AberrationCorrection::NONE;
        let (moon, _) = spice.spk().geometric_state(301, et, "J2000", 399)?;
        let (sun, _) = spice
            .spk()
            .easy_position(10, et, "J2000", correction, 399)?;
        let state = spice
            .coordinates()
            .transform_state::<LatitudinalState>(moon)?;
        let separation = spice
            .vectors()
            .separation_angle(&moon.position.into(), &sun.into());
        let phase = spice
            .observation()
            .phase_angle(et, "MOON", "SUN", "EARTH", correction)?;
        let point = Rectangular::new(0.0, 6378.1366, 0.0);
        let angles = spice.observation().illumination_angles(
            &SurfaceMethod::ELLIPSOID,
            "EARTH",
            "SUN",
            et,
            "IAU_EARTH",
            correction,
            "MOON",
            point,
        )?;
        let (earth, _) = spice
            .spk()
            .easy_position(399, et, "J2000", correction, 301)?;
        let (fixed, _) = spice
            .spk()
            .easy_position(301, et, "IAU_EARTH", correction, 399)?;
        let latitude = spice.coordinates().rect_to_latitudinal(fixed).latitude;
        let coordinate = |vector| GeometricQuantity::Coordinate {
            target: "EARTH",
            frame: "IAU_EARTH",
            coordinate: Latitudinal::LATITUDE,
            vector,
        };
        for (quantity, observer, reference) in [
            (
                GeometricQuantity::Distance { target: "MOON" },
                "EARTH",
                state.position.radius,
            ),
            (
                GeometricQuantity::RangeRate { target: "MOON" },
                "EARTH",
                state.radius_rate,
            ),
            (
                GeometricQuantity::PhaseAngle {
                    target: "MOON",
                    illuminating_body: "SUN",
                },
                "EARTH",
                phase,
            ),
            (
                GeometricQuantity::AngularSeparation {
                    target1: "MOON",
                    frame1: "J2000",
                    shape1: SeparationShape::Point,
                    target2: "SUN",
                    frame2: "J2000",
                    shape2: SeparationShape::Point,
                },
                "EARTH",
                separation,
            ),
            (
                GeometricQuantity::IlluminationAngle {
                    target: "EARTH",
                    illuminating_body: "SUN",
                    fixed_frame: "IAU_EARTH",
                    angle: IlluminationAngle::Incidence,
                    point,
                },
                "MOON",
                angles.incidence,
            ),
            (
                GeometricQuantity::Coordinate {
                    target: "MOON",
                    frame: "J2000",
                    coordinate: Rectangular::X,
                    vector: CoordinateVector::Position,
                },
                "EARTH",
                moon.position.x,
            ),
            (
                coordinate(CoordinateVector::SubObserver(
                    SubObserverMethod::InterceptEllipsoid,
                )),
                "MOON",
                latitude,
            ),
            (
                coordinate(CoordinateVector::SurfaceIntercept {
                    direction_frame: "J2000",
                    direction: earth.into(),
                }),
                "MOON",
                latitude,
            ),
        ] {
            let outcome = spice.gf().event_search(
                quantity,
                correction,
                observer,
                RelationalOperator::EQ,
                reference,
                0.0,
                &SearchOptions::new(60.0),
                100,
                &mut confine,
                &mut output,
            )?;
            assert_eq!(outcome, SearchOutcome::Completed);
            assert_eq!(output.cardinality(), 1, "{quantity:?}");
            assert_that!(output.as_slice()[0][0], near(0.0, 1e-5));
        }
        Ok(())
    }

    #[test]
    fn progress_refinement_and_interrupt() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let mut confine = spice.windows().from_interval([0.0, 28.0 * 86400.0])?;
        let mut output = Window::new(10);
        let interrupt = SearchInterrupt::default();
        let mut options = SearchOptions::new(3600.0);
        let refined = Cell::new(false);
        let refine = |a: Et, b: Et, _, _| {
            refined.set(true);
            Ok(Et::new(a.value.midpoint(b.value)))
        };
        options.refinement = Some(&refine);
        options.interrupt = Some(&interrupt);
        let started = Cell::new(false);
        let updated = Cell::new(false);
        let finished = Cell::new(false);
        let progress = |event| match event {
            SearchProgress::Started => started.set(true),
            SearchProgress::Update { .. } => updated.set(true),
            SearchProgress::Finished => finished.set(true),
        };
        options.progress = Some(&progress);
        for expected in [SearchOutcome::Completed, SearchOutcome::Interrupted] {
            let outcome = spice.gf().event_search(
                GeometricQuantity::Distance { target: "MOON" },
                AberrationCorrection::NONE,
                "EARTH",
                RelationalOperator::EQ,
                384_400.0,
                0.0,
                &options,
                100,
                &mut confine,
                &mut output,
            )?;
            assert_eq!(outcome, expected);
            if outcome == SearchOutcome::Completed {
                assert_eq!(output.cardinality(), 2);
                assert!(started.get() && updated.get() && finished.get() && refined.get());
                interrupt.interrupt();
            } else {
                assert!(output.is_empty());
            }
        }
        Ok(())
    }
}
