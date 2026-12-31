#![cfg_attr(docsrs, feature(doc_cfg))]
//! ## Getting started
//!
//! Acquire a [`CSpice`] handle to access each subsystem:
//!
//! ```
//! # use cspice::coordinates::Rectangular;
//! # use cspice::CSpice;
//! let spice = CSpice::acquire();
//! let position = Rectangular::new(0.0, -1.0, 1.0);
//! let result = spice.coordinates().rect_to_radec(position);
//!
//! println!("Right ascension: {:.2}°", result.ra.to_degrees());
//! println!("Declination: {:.2}°", result.dec.to_degrees());
//! ```
//!
//! ## Error handling
//!
//! On first use, [`CSpice::acquire()`] switches CSPICE's error action from `ABORT` to `RETURN`
//! and sets the error device to `NULL`. Fallible CSPICE operations return an
//! [`SpiceError`] containing the short message, explanation,
//! long message and traceback.
//!
//! ## Thread safety
//!
//! SPICE keeps its state in globals and
//! [is not thread safe](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/req/problems.html#Problem:%20SPICE%20code%20is%20not%20thread%20safe.).
//! [`CSpice::acquire()`] holds a process-wide lock for the lifetime of the handle.
//! The same thread can acquire multiple handles. Other threads wait until the last handle
//! on that thread is dropped. Keep a handle in scope when calling `cspice-sys` directly
//! so those calls share the same lock.
//!
//! If your application guarantees exclusive access to CSPICE, you can opt out of locking.
//! Call the unsafe [`CSpice::initialize()`] once before the first [`CSpice::acquire_unchecked()`].
//! You must prevent concurrent access during initialization and for the lifetime of each
//! unchecked handle, including access through the safe API.
pub mod body;
pub mod coordinates;
pub mod frame;
pub mod gf;
pub mod kernel;
pub mod observation;
pub mod set;
pub mod spk;
pub mod string;
pub mod time;
pub mod vector;
pub mod window;

mod cell;
mod common;
mod constants;
mod error;

use crate::body::BodyOps;
pub use crate::cell::DestinationTooSmall;
pub use crate::common::AberrationCorrection;
pub use crate::constants::SPEED_OF_LIGHT;
use crate::coordinates::CoordinateOps;
use crate::error::configure_error_handling;
pub use crate::error::{Error, SpiceError};
use crate::frame::FrameOps;
use crate::gf::GfOps;
use crate::kernel::KernelOps;
use crate::observation::ObservationOps;
use crate::set::SetOps;
use crate::spk::SpkOps;
use crate::time::TimeOps;
use crate::vector::VectorOps;
use crate::window::WindowOps;
use parking_lot::{ReentrantMutex, ReentrantMutexGuard};
use std::cell::Cell;
use std::marker::PhantomData;

// Boolean indicates if library has been initialized
static SPICE_LOCK: ReentrantMutex<Cell<bool>> = ReentrantMutex::new(Cell::new(false));

/// A handle to the process-wide CSPICE toolkit.
pub struct CSpice<'t> {
    _guard: Option<ReentrantMutexGuard<'t, Cell<bool>>>,
    body_ops: BodyOps,
    coordinate_ops: CoordinateOps,
    frame_ops: FrameOps,
    gf_ops: GfOps,
    kernel_ops: KernelOps,
    observation_ops: ObservationOps,
    set_ops: SetOps,
    spk_ops: SpkOps,
    time_ops: TimeOps,
    vector_ops: VectorOps,
    window_ops: WindowOps,
}

impl<'t> CSpice<'t> {
    fn new(guard: Option<ReentrantMutexGuard<'t, Cell<bool>>>) -> Self {
        Self {
            _guard: guard,
            body_ops: BodyOps(PhantomData),
            coordinate_ops: CoordinateOps(PhantomData),
            frame_ops: FrameOps(PhantomData),
            gf_ops: GfOps(PhantomData),
            kernel_ops: KernelOps(PhantomData),
            observation_ops: ObservationOps(PhantomData),
            set_ops: SetOps(PhantomData),
            spk_ops: SpkOps(PhantomData),
            time_ops: TimeOps(PhantomData),
            vector_ops: VectorOps(PhantomData),
            window_ops: WindowOps(PhantomData),
        }
    }

    /// Acquires the CSPICE lock, and initializes the library if needed,
    /// blocking if another thread holds it.
    ///
    /// The lock is reentrant. The same thread can acquire multiple handles,
    /// each of which holds the lock until dropped.
    pub fn acquire() -> CSpice<'t> {
        let initialized = SPICE_LOCK.lock();
        if !initialized.get() {
            unsafe { Self::initialize() }
            initialized.set(true);
        }
        Self::new(Some(initialized))
    }

    /// Manually configures CSPICE for use with Rust. You need to call this function before
    /// using [`Self::acquire_unchecked`].
    ///
    /// Note this is not required when using [`Self::acquire`].
    ///
    /// # Safety
    ///
    /// The caller must prevent concurrent access to CSPICE during initialization.
    pub unsafe fn initialize() {
        configure_error_handling();
    }

    /// Creates a handle without acquiring the lock or initializing CSPICE.
    ///
    /// # Safety
    ///
    /// Call [`Self::initialize`] before first use. The caller must ensure that no other thread
    /// accesses CSPICE while the returned handle is in use.
    pub unsafe fn acquire_unchecked() -> CSpice<'t> {
        Self::new(None)
    }

    /// Look up body and surface identifiers and read body constants.
    #[inline]
    pub fn bodies(&self) -> &BodyOps {
        &self.body_ops
    }

    /// Conversions between coordinate systems.
    #[inline]
    pub fn coordinates(&self) -> &CoordinateOps {
        &self.coordinate_ops
    }

    /// Look up reference frames and compute transformations between them.
    #[inline]
    pub fn frames(&self) -> &FrameOps {
        &self.frame_ops
    }

    /// Operations for the Geometry Finder (GF) subsystem
    #[inline]
    pub fn gf(&self) -> &GfOps {
        &self.gf_ops
    }

    /// Operations for managing SPICE kernels.
    #[inline]
    pub fn kernels(&self) -> &KernelOps {
        &self.kernel_ops
    }

    /// Compute observation geometry at a given epoch.
    #[inline]
    pub fn observation(&self) -> &ObservationOps {
        &self.observation_ops
    }

    /// Operations on integer sets.
    #[inline]
    pub fn sets(&self) -> &SetOps {
        &self.set_ops
    }

    /// Operations for the Spacecraft and Planet Ephemeris (SPK) subsystem of SPICE.
    #[inline]
    pub fn spk(&self) -> &SpkOps {
        &self.spk_ops
    }

    /// Parsing, formatting and converting SPICE times.
    #[inline]
    pub fn time(&self) -> &TimeOps {
        &self.time_ops
    }

    /// Operations on three-dimensional vectors.
    #[inline]
    pub fn vectors(&self) -> &VectorOps {
        &self.vector_ops
    }

    /// Operations for querying and combining windows of closed intervals.
    #[inline]
    pub fn windows(&self) -> &WindowOps {
        &self.window_ops
    }
}

#[cfg(test)]
mod tests {
    use super::{
        BodyOps, CSpice, CoordinateOps, FrameOps, GfOps, KernelOps, ObservationOps, SetOps, SpkOps,
        TimeOps, VectorOps, WindowOps, SPICE_LOCK,
    };
    use static_assertions::assert_not_impl_any;
    use std::path::PathBuf;
    use std::sync::Once;
    use std::thread;

    assert_not_impl_any!(CSpice<'static>: Send, Sync);
    assert_not_impl_any!(BodyOps: Send, Sync, Copy, Clone, Default);
    assert_not_impl_any!(CoordinateOps: Send, Sync, Copy, Clone, Default);
    assert_not_impl_any!(FrameOps: Send, Sync, Copy, Clone, Default);
    assert_not_impl_any!(GfOps: Send, Sync, Copy, Clone, Default);
    assert_not_impl_any!(KernelOps: Send, Sync, Copy, Clone, Default);
    assert_not_impl_any!(ObservationOps: Send, Sync, Copy, Clone, Default);
    assert_not_impl_any!(SetOps: Send, Sync, Copy, Clone, Default);
    assert_not_impl_any!(SpkOps: Send, Sync, Copy, Clone, Default);
    assert_not_impl_any!(TimeOps: Send, Sync, Copy, Clone, Default);
    assert_not_impl_any!(VectorOps: Send, Sync, Copy, Clone, Default);
    assert_not_impl_any!(WindowOps: Send, Sync, Copy, Clone, Default);

    fn assert_other_thread_excluded() {
        thread::spawn(|| assert!(SPICE_LOCK.try_lock().is_none()))
            .join()
            .unwrap();
    }

    #[test]
    fn nested_handles_hold_lock_until_last_drop() {
        let outer = CSpice::acquire();
        assert_other_thread_excluded();
        let inner = CSpice::acquire();
        drop(outer);
        assert_other_thread_excluded();
        drop(inner);
        assert!(!SPICE_LOCK.is_owned_by_current_thread());
    }

    /// Acquire CSpice and load test data (once)
    pub fn cspice_with_test_kernels<'t>() -> CSpice<'t> {
        let spice = CSpice::acquire();
        static SPICE_INIT: Once = Once::new();
        SPICE_INIT.call_once(|| {
            let data_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("test_data");
            spice
                .kernels()
                .furnish(data_dir.join("testkernel.txt").to_string_lossy())
                .unwrap();
        });
        spice
    }
}
