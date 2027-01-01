//! Scoped adapters for synchronous Geometry Finder callbacks.

use super::{Decreasing, GfOps};
use crate::common::as_bool;
use crate::error::get_last_error;
use crate::string::CStrExt;
use crate::time::Et;
use crate::window::{Window, WindowOps};
use crate::Error;
use cspice_sys::{
    gfrefn_c, gfsstp_c, gfstep_c, sigerr_c, uddc_c, SpiceBoolean, SpiceCell, SpiceChar, SpiceDouble,
};
use std::any::Any;
use std::cell::{Cell, RefCell};
use std::marker::PhantomData;
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::ptr;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// A shared cancellation flag for searches that accept an interrupt callback.
///
/// Clones share the same flag. Another thread can request interruption without
/// acquiring a CSPICE handle. The application owns any signal handling.
#[derive(Clone, Debug, Default)]
pub struct SearchInterrupt(Arc<AtomicBool>);

impl SearchInterrupt {
    /// Set the interrupt flag. CSPICE checks it at the next poll.
    pub fn interrupt(&self) {
        self.0.store(true, Ordering::Relaxed);
    }

    /// Whether the interrupt flag is set, even if the search is still running.
    pub fn is_interrupted(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }

    /// Reset the flag before reusing it for another search.
    pub fn clear(&self) {
        self.0.store(false, Ordering::Relaxed);
    }
}

/// Outcome of an interruptible Geometry Finder search.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchOutcome {
    /// The search finished normally.
    Completed,
    /// CSPICE observed an interrupt request. The output window has been cleared.
    Interrupted,
}

/// Progress notifications from CSPICE. A search can make several passes over
/// the confinement window, each with its own start and finish notifications.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SearchProgress {
    Started,
    /// Current interval and the epoch reached within it.
    Update {
        start: Et,
        end: Et,
        current: Et,
    },
    Finished,
}

/// Step between samples, in TDB seconds. Choose a step shorter than the
/// shortest event and gap of interest.
#[derive(Clone, Copy)]
pub enum SearchStep<'a> {
    Fixed(SpiceDouble),
    /// Return a positive step that advances the supplied epoch.
    Variable(&'a dyn Fn(Et) -> Result<SpiceDouble, Error>),
}

/// Choose an epoch between two times given the state at each endpoint.
pub type Refinement<'a> = dyn Fn(Et, Et, bool, bool) -> Result<Et, Error> + 'a;

/// Settings for general event, occultation and field-of-view searches.
///
/// Callbacks run synchronously on the search thread. They may call other
/// CSPICE operations, but starting a nested search panics. Callback errors
/// stop the search and are returned to the caller. A step that cannot advance
/// the epoch or a refinement outside the supplied interval causes a panic.
///
/// A progress callback can interrupt a search. Here the search stops after
/// processing the first hour. A different thread can also call
/// [`SearchInterrupt::interrupt`] on a clone of the same flag.
///
/// ```
/// use cspice::gf::{RayAberrationCorrection, SearchInterrupt,
///                  SearchOptions, SearchOutcome, SearchProgress};
/// use cspice::{CSpice, Error, vector::Vector3D, window::Window};
///
/// let spice = CSpice::acquire();
/// spice.kernels().furnish("test_data/testkernel.txt")?;
/// let mut confine = spice.windows().from_interval([0.0, 86400.0])?;
/// let mut output = Window::new(10);
/// let handle = SearchInterrupt::default();
/// let progress = |event| {
///     if let SearchProgress::Update { current, .. } = event {
///         if current.value >= 3600.0 {
///             handle.interrupt();
///         }
///     }
/// };
/// let mut options = SearchOptions::new(600.0);
/// options.progress = Some(&progress);
/// options.interrupt = Some(&handle);
/// let outcome = spice.gf().ray_in_fov_event_search(
///     "TEST_CAMERA", Vector3D([1.0, 0.0, 0.0]), "J2000",
///     RayAberrationCorrection::NONE, "EARTH", &options, &mut confine, &mut output,
/// )?;
/// assert_eq!(outcome, SearchOutcome::Interrupted);
/// assert!(output.is_empty());
/// handle.clear();
/// # Ok::<(), Error>(())
/// ```
#[derive(Clone, Copy)]
pub struct SearchOptions<'a> {
    pub step: SearchStep<'a>,
    /// Convergence tolerance in TDB seconds, independent of the global setting.
    pub tolerance: SpiceDouble,
    /// Select an epoch between two endpoints given their boolean states.
    /// The default is CSPICE's bisection routine.
    pub refinement: Option<&'a Refinement<'a>>,
    /// Receive progress notifications for each pass. An interrupted pass may
    /// return without a final notification.
    pub progress: Option<&'a dyn Fn(SearchProgress)>,
    /// Poll this flag during the search. Clear it before reuse after interruption.
    pub interrupt: Option<&'a SearchInterrupt>,
}

impl<'a> SearchOptions<'a> {
    /// Use a fixed step in TDB seconds and the toolkit's default tolerance.
    pub fn new(step_size: SpiceDouble) -> Self {
        Self::with_step(SearchStep::Fixed(step_size))
    }

    /// Use a fixed or variable step with default refinement and no reporting.
    pub fn with_step(step: SearchStep<'a>) -> Self {
        Self {
            step,
            tolerance: super::DEFAULT_CONVERGENCE_TOLERANCE,
            refinement: None,
            progress: None,
            interrupt: None,
        }
    }
}

pub(super) enum Callbacks<'a> {
    Boolean(&'a dyn Fn(Et) -> Result<bool, Error>),
    Scalar {
        quantity: &'a dyn Fn(Et) -> Result<SpiceDouble, Error>,
        decreasing: Decreasing<'a>,
    },
    Derivative(&'a dyn Fn(Et) -> Result<SpiceDouble, Error>),
    Advanced {
        options: &'a SearchOptions<'a>,
        interrupted: &'a Cell<bool>,
    },
}

enum Failure {
    Error(Error),
    Panic(Box<dyn Any + Send>),
}

struct Context<'a> {
    callbacks: Callbacks<'a>,
    failure: RefCell<Option<Failure>>,
}

thread_local! {
    // CSPICE accepts function pointers without a user-data argument.
    static ACTIVE: Cell<*const Context<'static>> = const { Cell::new(ptr::null()) };
}

pub(super) fn assert_search_idle() {
    assert!(
        ACTIVE.get().is_null(),
        "cannot start a Geometry Finder search inside a search callback"
    );
}

struct Registration(*const Context<'static>);

impl Drop for Registration {
    fn drop(&mut self) {
        ACTIVE.set(self.0);
    }
}

// SAFETY: Only call from synchronous CSPICE callbacks registered by with_callbacks.
// The context lives on the calling thread's stack until Registration drops.
unsafe fn invoke<T: Default>(f: impl FnOnce(&Context<'_>) -> Result<T, Error>) -> T {
    let ctx: &Context<'_> = unsafe { &*ACTIVE.get() };
    if ctx.failure.borrow().is_some() {
        return T::default();
    }
    let failure = match catch_unwind(AssertUnwindSafe(|| f(ctx))) {
        Ok(Ok(result)) => return result,
        Ok(Err(error)) => Failure::Error(error),
        Err(payload) => Failure::Panic(payload),
    };
    // Stop the solver. Only propagate the original error or panic after CSPICE returns.
    ctx.failure.replace(Some(failure));
    unsafe { sigerr_c(c"SPICE(CALLBACKFAILED)".as_spice_ptr()) };
    T::default()
}

impl Context<'_> {
    fn options(&self) -> &SearchOptions<'_> {
        let Callbacks::Advanced { options, .. } = self.callbacks else {
            unreachable!()
        };
        options
    }
}

pub(super) unsafe extern "C" fn scalar(et: SpiceDouble, value: *mut SpiceDouble) {
    unsafe {
        *value = invoke(|ctx| match ctx.callbacks {
            Callbacks::Scalar { quantity, .. } | Callbacks::Derivative(quantity) => {
                quantity(Et::new(et))
            }
            _ => unreachable!(),
        });
    }
}

pub(super) unsafe extern "C" fn predicate(
    udfuns: Option<unsafe extern "C" fn(SpiceDouble, *mut SpiceDouble)>,
    et: SpiceDouble,
    value: *mut SpiceBoolean,
) {
    unsafe {
        *value = invoke(|ctx| match ctx.callbacks {
            Callbacks::Boolean(f)
            | Callbacks::Scalar {
                decreasing: Decreasing::Custom(f),
                ..
            } => f(Et::new(et)),
            Callbacks::Scalar {
                decreasing: Decreasing::Numerical(dt),
                ..
            } => {
                let mut decreasing = 0;
                uddc_c(udfuns, et, dt, &mut decreasing);
                Ok(as_bool(decreasing))
            }
            _ => unreachable!(),
        }) as SpiceBoolean;
    }
}

pub(super) unsafe extern "C" fn bail() -> SpiceBoolean {
    unsafe {
        invoke(|ctx| {
            let Callbacks::Advanced {
                options,
                interrupted,
            } = ctx.callbacks
            else {
                unreachable!()
            };
            if options
                .interrupt
                .is_some_and(SearchInterrupt::is_interrupted)
            {
                interrupted.set(true);
            }
            Ok(interrupted.get())
        }) as SpiceBoolean
    }
}

pub(super) unsafe extern "C" fn step(et: SpiceDouble, value: *mut SpiceDouble) {
    unsafe {
        *value = invoke(|ctx| {
            let size = match ctx.options().step {
                SearchStep::Fixed(_) => {
                    let mut size = 0.0;
                    gfstep_c(et, &mut size);
                    size
                }
                SearchStep::Variable(f) => f(Et::new(et))?,
            };
            assert!(
                size.is_finite() && et + size > et,
                "GF step must advance the epoch"
            );
            Ok(size)
        });
    }
}

pub(super) unsafe extern "C" fn refine(
    a: SpiceDouble,
    b: SpiceDouble,
    first: SpiceBoolean,
    second: SpiceBoolean,
    value: *mut SpiceDouble,
) {
    unsafe {
        *value = invoke(|ctx| {
            if let Some(f) = ctx.options().refinement {
                let t = f(Et::new(a), Et::new(b), as_bool(first), as_bool(second))?.value;
                assert!(
                    (a.min(b)..=a.max(b)).contains(&t),
                    "GF refinement must stay within the interval"
                );
                Ok(t)
            } else {
                let mut t = 0.0;
                gfrefn_c(a, b, first, second, &mut t);
                Ok(t)
            }
        });
    }
}

unsafe fn report(event: SearchProgress) {
    unsafe {
        invoke(|ctx| {
            ctx.options().progress.unwrap()(event);
            Ok(())
        });
    }
}

pub(super) unsafe extern "C" fn start(_: *mut SpiceCell, _: *mut SpiceChar, _: *mut SpiceChar) {
    unsafe { report(SearchProgress::Started) }
}

pub(super) unsafe extern "C" fn update(start: SpiceDouble, end: SpiceDouble, current: SpiceDouble) {
    unsafe {
        report(SearchProgress::Update {
            start: Et::new(start),
            end: Et::new(end),
            current: Et::new(current),
        })
    }
}

pub(super) unsafe extern "C" fn finish() {
    unsafe { report(SearchProgress::Finished) }
}

impl GfOps {
    pub(super) fn with_callbacks<T>(
        &self,
        callbacks: Callbacks<'_>,
        operation: impl FnOnce() -> Result<T, Error>,
    ) -> Result<T, Error> {
        // uddf_c calls its function directly without replacing CSPICE's saved
        // search callbacks. Restore the enclosing Rust context when it returns.
        if !matches!(callbacks, Callbacks::Derivative(_)) {
            assert_search_idle();
        }
        let context = Context {
            callbacks,
            failure: RefCell::new(None),
        };
        // Erase the borrowed callbacks' lifetimes only during this synchronous
        // call. The guard unregisters them even if argument conversion panics.
        let registration = Registration(ACTIVE.replace(ptr::from_ref(&context).cast()));
        let result = operation()?;
        drop(registration);

        let status = get_last_error();
        match context.failure.take() {
            Some(Failure::Error(error)) => return Err(error),
            Some(Failure::Panic(payload)) => resume_unwind(payload),
            None => status?,
        }
        Ok(result)
    }

    pub(super) fn run_search(
        &self,
        options: &SearchOptions<'_>,
        output: &mut Window,
        search: impl FnOnce(&mut Window) -> Result<(), Error>,
    ) -> Result<SearchOutcome, Error> {
        let interrupted = Cell::new(false);
        let callbacks = Callbacks::Advanced {
            options,
            interrupted: &interrupted,
        };
        self.with_callbacks(callbacks, || {
            if let SearchStep::Fixed(size) = options.step {
                unsafe { gfsstp_c(size) };
                get_last_error()?;
            }
            search(output)
        })?;
        if interrupted.get() {
            WindowOps(PhantomData).clear(output);
            Ok(SearchOutcome::Interrupted)
        } else {
            Ok(SearchOutcome::Completed)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gf::RayAberrationCorrection;
    use crate::tests::cspice_with_test_kernels;
    use crate::vector::Vector3D;
    use crate::CSpice;

    fn search(
        spice: &CSpice<'_>,
        step: &dyn Fn(Et) -> Result<SpiceDouble, Error>,
        interrupt: &SearchInterrupt,
        output: &mut Window,
    ) -> Result<SearchOutcome, Error> {
        let mut confine = spice.windows().from_interval([0.0, 86400.0])?;
        let mut options = SearchOptions::with_step(SearchStep::Variable(step));
        options.interrupt = Some(interrupt);
        spice.gf().ray_in_fov_event_search(
            "TEST_CAMERA",
            Vector3D([1.0, 0.0, 0.0]),
            "J2000",
            RayAberrationCorrection::NONE,
            "EARTH",
            &options,
            &mut confine,
            output,
        )
    }

    #[test]
    fn interrupt_from_another_thread_and_reuse() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let interrupt = SearchInterrupt::default();
        let mut output = spice.windows().from_interval([0.0, 1.0])?;
        let step = |_: Et| {
            if !interrupt.is_interrupted() {
                let token = interrupt.clone();
                std::thread::spawn(move || token.interrupt())
                    .join()
                    .unwrap();
            }
            Ok(600.0)
        };
        assert_eq!(
            search(&spice, &step, &interrupt, &mut output)?,
            SearchOutcome::Interrupted
        );
        assert!(interrupt.is_interrupted());
        assert!(output.is_empty());

        interrupt.clear();
        let step = |et| {
            spice
                .frames()
                .position_transform("J2000", "IAU_EARTH", et)?;
            Ok(600.0)
        };
        assert_eq!(
            search(&spice, &step, &interrupt, &mut output)?,
            SearchOutcome::Completed
        );
        assert_eq!(output.cardinality(), 1);
        Ok(())
    }

    #[test]
    fn nested_search_panics_and_releases_callback_state() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let interrupt = SearchInterrupt::default();
        let mut output = Window::new(2);
        let step = |_: Et| {
            spice.gf().ray_in_fov_search(
                "TEST_CAMERA",
                Vector3D([1.0, 0.0, 0.0]),
                "J2000",
                RayAberrationCorrection::NONE,
                "EARTH",
                600.0,
                &mut Window::new(1),
                &mut Window::new(1),
            )?;
            Ok(600.0)
        };
        let panic = catch_unwind(AssertUnwindSafe(|| {
            search(&spice, &step, &interrupt, &mut output)
        }))
        .unwrap_err();
        assert_eq!(
            panic.downcast_ref::<&str>(),
            Some(&"cannot start a Geometry Finder search inside a search callback")
        );
        assert_eq!(
            search(&spice, &|_| Ok(600.0), &interrupt, &mut output)?,
            SearchOutcome::Completed
        );
        Ok(())
    }

    #[test]
    fn callback_preserves_spice_diagnostics() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let step = |et| {
            spice
                .frames()
                .position_transform("J2000", "UNKNOWN_FRAME", et)?;
            Ok(600.0)
        };
        let error = search(
            &spice,
            &step,
            &SearchInterrupt::default(),
            &mut Window::new(2),
        )
        .unwrap_err();
        let Error::Spice(error) = error else {
            panic!("expected a CSPICE error");
        };
        assert_eq!(error.short_message, "SPICE(UNKNOWNFRAME)");
        get_last_error()?;
        Ok(())
    }

    #[test]
    fn panic_resumes_after_cspice_returns() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let interrupt = SearchInterrupt::default();
        let mut output = Window::new(2);
        let panic = catch_unwind(AssertUnwindSafe(|| {
            search(&spice, &|_| panic!("step failed"), &interrupt, &mut output)
        }))
        .unwrap_err();
        assert_eq!(panic.downcast_ref::<&str>(), Some(&"step failed"));
        assert_eq!(
            search(&spice, &|_| Ok(600.0), &interrupt, &mut output)?,
            SearchOutcome::Completed
        );
        Ok(())
    }
}
