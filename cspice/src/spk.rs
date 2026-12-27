//! Functions relating to the Spacecraft and Planet Ephemeris (SPK) subsystem of SPICE.

use crate::coordinates::{AzEl, Rectangular, RectangularState};
use crate::error::get_last_error;
use crate::set::Set;
use crate::string::{CStrExt, TryIntoSpiceStr};
use crate::time::Et;
use crate::vector::Vector3D;
use crate::window::Window;
use crate::{AberrationCorrection, Error, SpiceError};
use cspice_sys::{
    azlcpo_c, ltime_c, spkacs_c, spkapo_c, spkaps_c, spkcov_c, spkcpo_c, spkcpt_c, spkcvo_c,
    spkcvt_c, spkez_c, spkezp_c, spkezr_c, spkgeo_c, spkgps_c, spkltc_c, spkobj_c, spkpos_c,
    spkssb_c, stelab_c, stlabx_c, SpiceBoolean, SpiceDouble, SpiceInt,
};
use std::ffi::CStr;
use std::marker::PhantomData;

/// Direction of signal travel relative to the observer.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum LightTimeDirection {
    /// From the observer to the target.
    Transmission,
    /// From the target to the observer.
    Reception,
}

impl LightTimeDirection {
    pub(crate) fn as_c_str(&self) -> &'static CStr {
        match self {
            Self::Transmission => c"->",
            Self::Reception => c"<-",
        }
    }
}

/// Epoch at which to evaluate the output frame's orientation.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum FrameEvaluation {
    Observer,
    Target,
    /// Epoch at the center of the output frame.
    Center,
}

impl FrameEvaluation {
    pub(crate) fn as_c_str(&self) -> &'static CStr {
        match self {
            Self::Observer => c"OBSERVER",
            Self::Target => c"TARGET",
            Self::Center => c"CENTER",
        }
    }
}

/// Local range (km), angles (radians), and their rates per second.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct AzElState {
    pub position: AzEl,
    pub range_rate: SpiceDouble,
    pub azimuth_rate: SpiceDouble,
    pub elevation_rate: SpiceDouble,
}

/// Target state, one-way light time (seconds), and its derivative with respect to observer time.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct CorrectedState {
    pub state: RectangularState,
    pub light_time: SpiceDouble,
    pub light_time_rate: SpiceDouble,
}

/// Ephemeris queries available through [`crate::CSpice::spk`].
pub struct SpkOps(pub(crate) PhantomData<*mut ()>);

impl SpkOps {
    /// Return the position of a target body relative to an observing body, optionally corrected for
    /// light time (planetary aberration) and stellar aberration.
    ///
    /// See [spkpos_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkpos_c.html).
    pub fn position(
        &self,
        target: impl TryIntoSpiceStr,
        et: Et,
        reference_frame: impl TryIntoSpiceStr,
        aberration_correction: AberrationCorrection,
        observing_body: impl TryIntoSpiceStr,
    ) -> Result<(Rectangular, SpiceDouble), Error> {
        let mut position = [0.0f64; 3];
        let mut light_time = 0.0;
        unsafe {
            spkpos_c(
                target.into_spice_str()?.as_spice_ptr(),
                et.value,
                reference_frame.into_spice_str()?.as_spice_ptr(),
                aberration_correction.as_c_str().as_spice_ptr(),
                observing_body.into_spice_str()?.as_spice_ptr(),
                position.as_mut_ptr(),
                &mut light_time,
            )
        };
        get_last_error()?;
        Ok((position.into(), light_time))
    }

    /// Return the state (position and velocity) of a target body
    /// relative to an observing body, optionally corrected for light
    /// time (planetary aberration) and stellar aberration.
    ///
    /// See [spkez_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkez_c.html).
    pub fn easy_reader(
        &self,
        target: SpiceInt,
        et: Et,
        reference_frame: impl TryIntoSpiceStr,
        aberration_correction: AberrationCorrection,
        observing_body: SpiceInt,
    ) -> Result<(RectangularState, SpiceDouble), Error> {
        let mut pos_vel: [SpiceDouble; 6] = [0.0; 6];
        let mut light_time = 0.0;
        unsafe {
            spkez_c(
                target,
                et.value,
                reference_frame.into_spice_str()?.as_spice_ptr(),
                aberration_correction.as_c_str().as_spice_ptr(),
                observing_body,
                pos_vel.as_mut_ptr(),
                &mut light_time,
            )
        };
        get_last_error()?;
        Ok((RectangularState::from(pos_vel), light_time))
    }

    /// Return the position of a target body relative to an observing
    /// body, optionally corrected for light time (planetary aberration)
    /// and stellar aberration.
    ///
    /// See [spkezp_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkezp_c.html).
    pub fn easy_position(
        &self,
        target: SpiceInt,
        et: Et,
        reference_frame: impl TryIntoSpiceStr,
        aberration_correction: AberrationCorrection,
        observing_body: SpiceInt,
    ) -> Result<(Rectangular, SpiceDouble), Error> {
        let mut position = [0.0f64; 3];
        let mut light_time = 0.0;
        unsafe {
            spkezp_c(
                target,
                et.value,
                reference_frame.into_spice_str()?.as_spice_ptr(),
                aberration_correction.as_c_str().as_spice_ptr(),
                observing_body,
                position.as_mut_ptr(),
                &mut light_time,
            )
        };
        get_last_error()?;
        Ok((position.into(), light_time))
    }

    /// Return the state (position and velocity) of a target body
    /// relative to an observing body, optionally corrected for light
    /// time (planetary aberration) and stellar aberration.
    ///
    /// See [spkezr_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkezr_c.html)
    pub fn easier_reader(
        &self,
        target: impl TryIntoSpiceStr,
        et: Et,
        reference_frame: impl TryIntoSpiceStr,
        aberration_correction: AberrationCorrection,
        observing_body: impl TryIntoSpiceStr,
    ) -> Result<(RectangularState, SpiceDouble), Error> {
        let mut pos_vel = [0.0f64; 6];
        let mut light_time = 0.0;
        unsafe {
            spkezr_c(
                target.into_spice_str()?.as_spice_ptr(),
                et.value,
                reference_frame.into_spice_str()?.as_spice_ptr(),
                aberration_correction.as_c_str().as_spice_ptr(),
                observing_body.into_spice_str()?.as_spice_ptr(),
                pos_vel.as_mut_ptr(),
                &mut light_time,
            )
        };
        get_last_error()?;
        Ok((RectangularState::from(pos_vel), light_time))
    }

    /// Add the body IDs in an SPK file to the supplied set.
    ///
    /// See [spkobj_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkobj_c.html).
    ///
    /// # Warning
    ///
    /// If the set runs out of capacity, CSPICE can leave the SPK file open
    /// after returning `SPICE(SETEXCESS)`. Retrying with a larger set does
    /// not release the leaked handle.
    pub fn objects(&self, file: impl TryIntoSpiceStr, objects: &mut Set) -> Result<(), Error> {
        unsafe { spkobj_c(file.into_spice_str()?.as_spice_ptr(), objects.as_mut_cell()) };
        get_last_error()?;
        Ok(())
    }

    /// Merge the coverage for an object into the supplied window (ET seconds past J2000).
    ///
    /// See [spkcov_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkcov_c.html).
    ///
    /// # Warning
    ///
    /// If the window runs out of capacity, CSPICE can leave the SPK file open
    /// after returning `SPICE(WINDOWEXCESS)`. Retrying with a larger window
    /// does not release the leaked handle.
    pub fn coverage(
        &self,
        file: impl TryIntoSpiceStr,
        object: SpiceInt,
        coverage: &mut Window,
    ) -> Result<(), Error> {
        unsafe {
            spkcov_c(
                file.into_spice_str()?.as_spice_ptr(),
                object,
                coverage.as_mut_cell(),
            )
        };
        get_last_error()?;
        Ok(())
    }

    /// Return the geometric state relative to the observer and one-way light time in seconds.
    ///
    /// See [spkgeo_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkgeo_c.html).
    pub fn geometric_state(
        &self,
        target: SpiceInt,
        et: Et,
        reference_frame: impl TryIntoSpiceStr,
        observing_body: SpiceInt,
    ) -> Result<(RectangularState, SpiceDouble), Error> {
        let mut state = [0.0; 6];
        let mut light_time = 0.0;
        unsafe {
            spkgeo_c(
                target,
                et.value,
                reference_frame.into_spice_str()?.as_spice_ptr(),
                observing_body,
                state.as_mut_ptr(),
                &mut light_time,
            )
        };
        get_last_error()?;
        Ok((state.into(), light_time))
    }

    /// Return the geometric position relative to the observer and one-way light time in seconds.
    ///
    /// See [spkgps_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkgps_c.html).
    pub fn geometric_position(
        &self,
        target: SpiceInt,
        et: Et,
        reference_frame: impl TryIntoSpiceStr,
        observing_body: SpiceInt,
    ) -> Result<(Rectangular, SpiceDouble), Error> {
        let mut position = [0.0; 3];
        let mut light_time = 0.0;
        unsafe {
            spkgps_c(
                target,
                et.value,
                reference_frame.into_spice_str()?.as_spice_ptr(),
                observing_body,
                position.as_mut_ptr(),
                &mut light_time,
            )
        };
        get_last_error()?;
        Ok((position.into(), light_time))
    }

    /// Return the state relative to the solar system barycenter in the specified
    /// reference frame, which may be inertial or non-inertial.
    ///
    /// See [spkssb_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkssb_c.html).
    pub fn barycentric_state(
        &self,
        target: SpiceInt,
        et: Et,
        reference_frame: impl TryIntoSpiceStr,
    ) -> Result<RectangularState, Error> {
        let mut state = [0.0; 6];
        unsafe {
            spkssb_c(
                target,
                et.value,
                reference_frame.into_spice_str()?.as_spice_ptr(),
                state.as_mut_ptr(),
            )
        };
        get_last_error()?;
        Ok(state.into())
    }

    /// Return the epoch at the target and elapsed seconds for a signal sent or received at observer_et.
    ///
    /// See [ltime_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/ltime_c.html).
    pub fn light_time(
        &self,
        observer_et: Et,
        observing_body: SpiceInt,
        direction: LightTimeDirection,
        target: SpiceInt,
    ) -> Result<(Et, SpiceDouble), SpiceError> {
        let mut target_et = 0.0;
        let mut light_time = 0.0;
        unsafe {
            ltime_c(
                observer_et.value,
                observing_body,
                direction.as_c_str().as_spice_ptr(),
                target,
                &mut target_et,
                &mut light_time,
            )
        };
        get_last_error()?;
        Ok((Et::new(target_et), light_time))
    }

    /// Return target state and light time (s) for an observer fixed in observer_frame.
    ///
    /// See [spkcpo_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkcpo_c.html).
    #[allow(clippy::too_many_arguments)]
    pub fn constant_position_observer(
        &self,
        target_name: impl TryIntoSpiceStr,
        et: Et,
        reference_frame: impl TryIntoSpiceStr,
        evaluation: FrameEvaluation,
        aberration_correction: AberrationCorrection,
        observer_position: Rectangular,
        observer_center: impl TryIntoSpiceStr,
        observer_frame: impl TryIntoSpiceStr,
    ) -> Result<(RectangularState, SpiceDouble), Error> {
        let mut state = [0.0; 6];
        let mut light_time = 0.0;
        unsafe {
            spkcpo_c(
                target_name.into_spice_str()?.as_spice_ptr(),
                et.value,
                reference_frame.into_spice_str()?.as_spice_ptr(),
                evaluation.as_c_str().as_spice_ptr(),
                aberration_correction.as_c_str().as_spice_ptr(),
                <[SpiceDouble; 3]>::from(observer_position).as_mut_ptr(),
                observer_center.into_spice_str()?.as_spice_ptr(),
                observer_frame.into_spice_str()?.as_spice_ptr(),
                state.as_mut_ptr(),
                &mut light_time,
            )
        };
        get_last_error()?;
        Ok((state.into(), light_time))
    }

    /// Return state and light time (s) for a target fixed in target_frame.
    ///
    /// See [spkcpt_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkcpt_c.html).
    #[allow(clippy::too_many_arguments)]
    pub fn constant_position_target(
        &self,
        target_position: Rectangular,
        target_center: impl TryIntoSpiceStr,
        target_frame: impl TryIntoSpiceStr,
        et: Et,
        reference_frame: impl TryIntoSpiceStr,
        evaluation: FrameEvaluation,
        aberration_correction: AberrationCorrection,
        observer_name: impl TryIntoSpiceStr,
    ) -> Result<(RectangularState, SpiceDouble), Error> {
        let mut state = [0.0; 6];
        let mut light_time = 0.0;
        unsafe {
            spkcpt_c(
                <[SpiceDouble; 3]>::from(target_position).as_mut_ptr(),
                target_center.into_spice_str()?.as_spice_ptr(),
                target_frame.into_spice_str()?.as_spice_ptr(),
                et.value,
                reference_frame.into_spice_str()?.as_spice_ptr(),
                evaluation.as_c_str().as_spice_ptr(),
                aberration_correction.as_c_str().as_spice_ptr(),
                observer_name.into_spice_str()?.as_spice_ptr(),
                state.as_mut_ptr(),
                &mut light_time,
            )
        };
        get_last_error()?;
        Ok((state.into(), light_time))
    }

    /// Return target state and light time (s) for an observer moving at constant velocity in observer_frame.
    ///
    /// See [spkcvo_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkcvo_c.html).
    #[allow(clippy::too_many_arguments)]
    pub fn constant_velocity_observer(
        &self,
        target_name: impl TryIntoSpiceStr,
        et: Et,
        reference_frame: impl TryIntoSpiceStr,
        evaluation: FrameEvaluation,
        aberration_correction: AberrationCorrection,
        observer_state: RectangularState,
        observer_epoch: Et,
        observer_center: impl TryIntoSpiceStr,
        observer_frame: impl TryIntoSpiceStr,
    ) -> Result<(RectangularState, SpiceDouble), Error> {
        let mut state = [0.0; 6];
        let mut light_time = 0.0;
        unsafe {
            spkcvo_c(
                target_name.into_spice_str()?.as_spice_ptr(),
                et.value,
                reference_frame.into_spice_str()?.as_spice_ptr(),
                evaluation.as_c_str().as_spice_ptr(),
                aberration_correction.as_c_str().as_spice_ptr(),
                <[SpiceDouble; 6]>::from(observer_state).as_mut_ptr(),
                observer_epoch.value,
                observer_center.into_spice_str()?.as_spice_ptr(),
                observer_frame.into_spice_str()?.as_spice_ptr(),
                state.as_mut_ptr(),
                &mut light_time,
            )
        };
        get_last_error()?;
        Ok((state.into(), light_time))
    }

    /// Return state and light time (s) for a target moving at constant velocity in target_frame.
    ///
    /// See [spkcvt_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkcvt_c.html).
    #[allow(clippy::too_many_arguments)]
    pub fn constant_velocity_target(
        &self,
        target_state: RectangularState,
        target_epoch: Et,
        target_center: impl TryIntoSpiceStr,
        target_frame: impl TryIntoSpiceStr,
        et: Et,
        reference_frame: impl TryIntoSpiceStr,
        evaluation: FrameEvaluation,
        aberration_correction: AberrationCorrection,
        observer_name: impl TryIntoSpiceStr,
    ) -> Result<(RectangularState, SpiceDouble), Error> {
        let mut state = [0.0; 6];
        let mut light_time = 0.0;
        unsafe {
            spkcvt_c(
                <[SpiceDouble; 6]>::from(target_state).as_mut_ptr(),
                target_epoch.value,
                target_center.into_spice_str()?.as_spice_ptr(),
                target_frame.into_spice_str()?.as_spice_ptr(),
                et.value,
                reference_frame.into_spice_str()?.as_spice_ptr(),
                evaluation.as_c_str().as_spice_ptr(),
                aberration_correction.as_c_str().as_spice_ptr(),
                observer_name.into_spice_str()?.as_spice_ptr(),
                state.as_mut_ptr(),
                &mut light_time,
            )
        };
        get_last_error()?;
        Ok((state.into(), light_time))
    }

    /// Return local azimuth/elevation state and light time (s) for a fixed observer.
    /// Use "ELLIPSOID" with loaded body radii. Set `azimuth_counterclockwise`
    /// for counterclockwise azimuth and `elevation_positive_z` for elevation increasing toward +Z.
    ///
    /// See [azlcpo_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/azlcpo_c.html).
    #[allow(clippy::too_many_arguments)]
    pub fn azimuth_elevation(
        &self,
        method: impl TryIntoSpiceStr,
        target_name: impl TryIntoSpiceStr,
        et: Et,
        aberration_correction: AberrationCorrection,
        azimuth_counterclockwise: bool,
        elevation_positive_z: bool,
        observer_position: Rectangular,
        observer_center: impl TryIntoSpiceStr,
        observer_frame: impl TryIntoSpiceStr,
    ) -> Result<(AzElState, SpiceDouble), Error> {
        let mut state = [0.0; 6];
        let mut light_time = 0.0;
        unsafe {
            azlcpo_c(
                method.into_spice_str()?.as_spice_ptr(),
                target_name.into_spice_str()?.as_spice_ptr(),
                et.value,
                aberration_correction.as_c_str().as_spice_ptr(),
                azimuth_counterclockwise as SpiceBoolean,
                elevation_positive_z as SpiceBoolean,
                <[SpiceDouble; 3]>::from(observer_position).as_mut_ptr(),
                observer_center.into_spice_str()?.as_spice_ptr(),
                observer_frame.into_spice_str()?.as_spice_ptr(),
                state.as_mut_ptr(),
                &mut light_time,
            )
        };
        get_last_error()?;
        Ok((
            AzElState {
                position: AzEl {
                    range: state[0],
                    az: state[1],
                    el: state[2],
                },
                range_rate: state[3],
                azimuth_rate: state[4],
                elevation_rate: state[5],
            },
            light_time,
        ))
    }

    /// Return the corrected state and light-time derivative in an inertial frame.
    ///
    /// See [spkacs_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkacs_c.html).
    pub fn aberration_corrected_state(
        &self,
        target: SpiceInt,
        et: Et,
        reference_frame: impl TryIntoSpiceStr,
        aberration_correction: AberrationCorrection,
        observing_body: SpiceInt,
    ) -> Result<CorrectedState, Error> {
        let mut state = [0.0; 6];
        let mut light_time = 0.0;
        let mut light_time_rate = 0.0;
        unsafe {
            spkacs_c(
                target,
                et.value,
                reference_frame.into_spice_str()?.as_spice_ptr(),
                aberration_correction.as_c_str().as_spice_ptr(),
                observing_body,
                state.as_mut_ptr(),
                &mut light_time,
                &mut light_time_rate,
            )
        };
        get_last_error()?;
        Ok(CorrectedState {
            state: state.into(),
            light_time,
            light_time_rate,
        })
    }

    /// Return position and light time (s) given the barycentric observer state in an inertial frame.
    ///
    /// See [spkapo_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkapo_c.html).
    pub fn apparent_position(
        &self,
        target: SpiceInt,
        et: Et,
        reference_frame: impl TryIntoSpiceStr,
        observer_state: RectangularState,
        aberration_correction: AberrationCorrection,
    ) -> Result<(Rectangular, SpiceDouble), Error> {
        let mut position = [0.0; 3];
        let mut light_time = 0.0;
        unsafe {
            spkapo_c(
                target,
                et.value,
                reference_frame.into_spice_str()?.as_spice_ptr(),
                <[SpiceDouble; 6]>::from(observer_state).as_mut_ptr(),
                aberration_correction.as_c_str().as_spice_ptr(),
                position.as_mut_ptr(),
                &mut light_time,
            )
        };
        get_last_error()?;
        Ok((position.into(), light_time))
    }

    /// Return the corrected state given barycentric observer state and acceleration (km/s²)
    /// in the same inertial frame.
    ///
    /// See [spkaps_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkaps_c.html).
    pub fn apparent_state(
        &self,
        target: SpiceInt,
        et: Et,
        reference_frame: impl TryIntoSpiceStr,
        aberration_correction: AberrationCorrection,
        observer_state: RectangularState,
        observer_acceleration: Vector3D,
    ) -> Result<CorrectedState, Error> {
        let mut state = [0.0; 6];
        let mut light_time = 0.0;
        let mut light_time_rate = 0.0;
        unsafe {
            spkaps_c(
                target,
                et.value,
                reference_frame.into_spice_str()?.as_spice_ptr(),
                aberration_correction.as_c_str().as_spice_ptr(),
                <[SpiceDouble; 6]>::from(observer_state).as_mut_ptr(),
                observer_acceleration.as_ptr().cast_mut(),
                state.as_mut_ptr(),
                &mut light_time,
                &mut light_time_rate,
            )
        };
        get_last_error()?;
        Ok(CorrectedState {
            state: state.into(),
            light_time,
            light_time_rate,
        })
    }

    /// Apply light-time correction using the barycentric observer state in an inertial frame.
    /// Stellar aberration is ignored.
    ///
    /// See [spkltc_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/spkltc_c.html).
    pub fn light_time_corrected_state(
        &self,
        target: SpiceInt,
        et: Et,
        reference_frame: impl TryIntoSpiceStr,
        aberration_correction: AberrationCorrection,
        observer_state: RectangularState,
    ) -> Result<CorrectedState, Error> {
        let mut state = [0.0; 6];
        let mut light_time = 0.0;
        let mut light_time_rate = 0.0;
        unsafe {
            spkltc_c(
                target,
                et.value,
                reference_frame.into_spice_str()?.as_spice_ptr(),
                aberration_correction.as_c_str().as_spice_ptr(),
                <[SpiceDouble; 6]>::from(observer_state).as_mut_ptr(),
                state.as_mut_ptr(),
                &mut light_time,
                &mut light_time_rate,
            )
        };
        get_last_error()?;
        Ok(CorrectedState {
            state: state.into(),
            light_time,
            light_time_rate,
        })
    }

    /// Apply reception stellar aberration using the barycentric observer velocity (km/s).
    ///
    /// See [stelab_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/stelab_c.html).
    pub fn stellar_aberration(
        &self,
        position: Rectangular,
        observer_velocity: Vector3D,
    ) -> Result<Rectangular, SpiceError> {
        let mut corrected = [0.0; 3];
        unsafe {
            stelab_c(
                <[SpiceDouble; 3]>::from(position).as_mut_ptr(),
                observer_velocity.as_ptr().cast_mut(),
                corrected.as_mut_ptr(),
            )
        };
        get_last_error()?;
        Ok(corrected.into())
    }

    /// Apply transmission stellar aberration using the barycentric observer velocity (km/s).
    ///
    /// See [stlabx_c](https://naif.jpl.nasa.gov/pub/naif/toolkit_docs/C/cspice/stlabx_c.html).
    pub fn inverse_stellar_aberration(
        &self,
        position: Rectangular,
        observer_velocity: Vector3D,
    ) -> Result<Rectangular, SpiceError> {
        let mut corrected = [0.0; 3];
        unsafe {
            stlabx_c(
                <[SpiceDouble; 3]>::from(position).as_mut_ptr(),
                observer_velocity.as_ptr().cast_mut(),
                corrected.as_mut_ptr(),
            )
        };
        get_last_error()?;
        Ok(corrected.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::cspice_with_test_kernels;
    use googletest::prelude::{assert_that, near};
    use AberrationCorrection::{CN, CN_S, NONE, XCN, XCN_S};
    use FrameEvaluation::{Observer, Target};

    const EPSILON: f64 = 1e-10;
    const ETS: [Et; 3] = [Et::new(0.0), Et::new(3600.0), Et::new(120000.0)];
    const LTS: [SpiceDouble; 3] = [
        1.3423106094958182f64,
        1.342693954033622f64,
        1.3519329044685606f64,
    ];

    // Test data generated via spiceypy using the above ephemeris times
    fn gen_test_data() -> [RectangularState; 3] {
        [
            [
                -291569.26474221050739f64,
                -266709.18712562322617f64,
                -76099.15410456061363f64,
                0.64353061379157f64,
                -0.66608181544709f64,
                -0.30132283179347f64,
            ]
            .into(),
            [
                -289240.78060919046402f64,
                -269096.44152130186558f64,
                -77180.89871158450842f64,
                0.65006211575479f64,
                -0.66016273764220f64,
                -0.29964267392589f64,
            ]
            .into(),
            [
                -202558.33919326588511f64,
                -333880.37279736995697f64,
                -108450.58380541205406f64,
                0.82840534359059f64,
                -0.44612163419131f64,
                -0.23419745913028f64,
            ]
            .into(),
        ]
    }

    #[test]
    fn moon_earth_spkpos_test() {
        let spice = cspice_with_test_kernels();
        let test_data = gen_test_data();
        for i in 0..3 {
            let (pos, lt) = spice
                .spk()
                .position("moon", ETS[i], "J2000", AberrationCorrection::LT, "earth")
                .unwrap();
            assert!((pos.x - test_data[i].position.x).abs() < EPSILON);
            assert!((pos.y - test_data[i].position.y).abs() < EPSILON);
            assert!((pos.z - test_data[i].position.z).abs() < EPSILON);
            assert!((lt - LTS[i]).abs() < EPSILON);
        }
    }

    #[test]
    fn moon_earth_spkez_test() {
        let spice = cspice_with_test_kernels();
        let test_data = gen_test_data();
        for i in 0..3 {
            let (state, lt) = spice
                .spk()
                .easy_reader(301, ETS[i], "J2000", AberrationCorrection::LT, 399)
                .unwrap();
            assert!((state.position.x - test_data[i].position.x).abs() < EPSILON);
            assert!((state.position.y - test_data[i].position.y).abs() < EPSILON);
            assert!((state.position.z - test_data[i].position.z).abs() < EPSILON);
            for j in 0..3 {
                assert!((state.velocity[j] - test_data[i].velocity[j]).abs() < EPSILON);
            }
            assert!((lt - LTS[i]).abs() < EPSILON);
        }
    }

    #[test]
    fn moon_earth_spkezp_test() {
        let spice = cspice_with_test_kernels();
        let test_data = gen_test_data();
        for i in 0..3 {
            let (pos, lt) = spice
                .spk()
                .easy_position(301, ETS[i], "J2000", AberrationCorrection::LT, 399)
                .unwrap();
            assert!((pos.x - test_data[i].position.x).abs() < EPSILON);
            assert!((pos.y - test_data[i].position.y).abs() < EPSILON);
            assert!((pos.z - test_data[i].position.z).abs() < EPSILON);
            assert!((lt - LTS[i]).abs() < EPSILON);
        }
    }

    #[test]
    fn moon_earth_spkezr_test() {
        let spice = cspice_with_test_kernels();
        let test_data = gen_test_data();
        for i in 0..3 {
            let (state, lt) = spice
                .spk()
                .easier_reader("moon", ETS[i], "J2000", AberrationCorrection::LT, "earth")
                .unwrap();
            assert!((state.position.x - test_data[i].position.x).abs() < EPSILON);
            assert!((state.position.y - test_data[i].position.y).abs() < EPSILON);
            assert!((state.position.z - test_data[i].position.z).abs() < EPSILON);
            for j in 0..3 {
                assert!((state.velocity[j] - test_data[i].velocity[j]).abs() < EPSILON);
            }
            assert!((lt - LTS[i]).abs() < EPSILON);
        }
    }

    #[test]
    fn inspect_ephemeris() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let spk = spice.spk();
        let file = "test_data/de432s.bsp";
        assert!(spk.objects(file, &mut Set::new(1)).is_err());
        let mut objects = Set::new(32);
        spk.objects(file, &mut objects)?;
        assert!(objects.contains(301));
        assert!(objects.contains(399));

        let mut coverage = Window::new(3);
        spk.coverage(file, -12345, &mut coverage)?;
        assert!(coverage.is_empty());
        let extra = [2e9, 3e9];
        spice.windows().insert_interval(&mut coverage, extra)?;
        spk.coverage(file, 301, &mut coverage)?;
        spk.coverage(file, 399, &mut coverage)?;
        let [start, end] = coverage.get(0).unwrap();
        assert!(start < 0.0 && end > 0.0);
        assert_eq!(coverage.get(1), Some(extra));
        Ok(())
    }

    #[test]
    fn geometric_queries_match_easy_readers() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let spk = spice.spk();
        for et in ETS {
            assert_eq!(
                spk.geometric_state(301, et, "J2000", 399)?,
                spk.easy_reader(301, et, "J2000", AberrationCorrection::NONE, 399)?
            );
            assert_eq!(
                spk.geometric_position(301, et, "J2000", 399)?,
                spk.easy_position(301, et, "J2000", AberrationCorrection::NONE, 399)?
            );
            assert_eq!(
                spk.barycentric_state(399, et, "J2000")?,
                spk.geometric_state(399, et, "J2000", 0)?.0
            );
        }
        Ok(())
    }

    #[test]
    fn signal_epochs() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let spk = spice.spk();
        for (direction, sign, correction) in [
            (
                LightTimeDirection::Reception,
                -1.0,
                AberrationCorrection::CN,
            ),
            (
                LightTimeDirection::Transmission,
                1.0,
                AberrationCorrection::XCN,
            ),
        ] {
            let (epoch, elapsed) = spk.light_time(ETS[0], 399, direction, 301)?;
            let (_, expected) = spk.easy_reader(301, ETS[0], "J2000", correction, 399)?;
            assert!((elapsed - expected).abs() < EPSILON);
            assert!((epoch.value - sign * expected).abs() < EPSILON);
        }
        Ok(())
    }

    #[test]
    fn moving_observer_and_target() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let spk = spice.spk();
        let epoch = Et::new(0.0);
        let et = Et::new(100.0);
        let state = RectangularState::from([7000.0, 0.0, 0.0, 0.0, 7.0, 0.0]);
        let position = Rectangular::from([7000.0, 700.0, 0.0]);
        let (fixed, lt) = spk.constant_position_observer(
            "MOON", et, "J2000", Observer, NONE, position, "EARTH", "J2000",
        )?;
        let (moving, moving_lt) = spk.constant_velocity_observer(
            "MOON", et, "J2000", Observer, NONE, state, epoch, "EARTH", "J2000",
        )?;
        assert_eq!(fixed.position, moving.position);
        assert_eq!(lt, moving_lt);
        assert!((fixed.velocity[1] - moving.velocity[1] - 7.0).abs() < 1e-12);

        let (fixed_target, _) = spk.constant_position_target(
            position, "EARTH", "J2000", et, "J2000", Target, NONE, "MOON",
        )?;
        let (moving_target, _) = spk.constant_velocity_target(
            state, epoch, "EARTH", "J2000", et, "J2000", Target, NONE, "MOON",
        )?;
        for (forward, reverse) in [(fixed, fixed_target), (moving, moving_target)] {
            let forward: [f64; 6] = forward.into();
            let reverse: [f64; 6] = reverse.into();
            assert_eq!(forward, reverse.map(|v| -v));
        }
        Ok(())
    }

    #[test]
    fn equatorial_station() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let spk = spice.spk();
        let station = Rectangular::from([6378.137, 0.0, 0.0]);
        let et = Et::new(0.0);
        let observe = |time| {
            spk.azimuth_elevation(
                "ELLIPSOID",
                "MOON",
                time,
                NONE,
                false,
                true,
                station,
                "EARTH",
                "IAU_EARTH",
            )
        };
        let (local, lt) = observe(et)?;
        let (state, expected_lt) = spk.constant_position_observer(
            "MOON",
            et,
            "IAU_EARTH",
            Observer,
            NONE,
            station,
            "EARTH",
            "IAU_EARTH",
        )?;
        let Rectangular { x, y, z } = state.position;
        // At zero longitude on the equator, north, west and up are +Z, -Y and +X.
        let expected = spice
            .coordinates()
            .rect_to_azel([z, -y, x].into(), false, true);
        assert!((lt - expected_lt).abs() < 1e-10);
        assert!((local.position.range - expected.range).abs() < 1e-6);
        assert!((local.position.az - expected.az).abs() < 1e-10);
        assert!((local.position.el - expected.el).abs() < 1e-10);
        let before = observe(et - 0.5)?.0.position;
        let after = observe(et + 0.5)?.0.position;
        assert!((local.range_rate - (after.range - before.range)).abs() < 1e-6);
        assert!((local.azimuth_rate - (after.az - before.az)).abs() < 1e-10);
        assert!((local.elevation_rate - (after.el - before.el)).abs() < 1e-10);
        Ok(())
    }

    #[test]
    fn supplied_observer_matches_earth() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let spk = spice.spk();
        let et = Et::new(0.0);
        let earth = spk.barycentric_state(399, et, "J2000")?;
        let expected = spk.aberration_corrected_state(301, et, "J2000", CN, 399)?;
        assert_eq!(
            spk.light_time_corrected_state(301, et, "J2000", CN, earth)?,
            expected
        );
        assert_eq!(
            spk.apparent_state(301, et, "J2000", CN, earth, Vector3D::default())?,
            expected
        );
        assert_eq!(
            spk.apparent_position(301, et, "J2000", earth, CN)?,
            (expected.state.position, expected.light_time)
        );
        let lt = |time| {
            spk.easy_reader(301, time, "J2000", CN, 399)
                .map(|(_, lt)| lt)
        };
        assert!((expected.light_time_rate - (lt(et + 0.5)? - lt(et - 0.5)?)).abs() < 1e-11);
        Ok(())
    }

    #[test]
    fn apparent_state_uses_observer_acceleration() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let et = Et::new(0.0);
        let earth = spice.spk().barycentric_state(399, et, "J2000")?;
        // Match spkacs_c's central difference over a two-second interval.
        let before = spice
            .spk()
            .barycentric_state(399, et - 1.0, "J2000")?
            .velocity;
        let after = spice
            .spk()
            .barycentric_state(399, et + 1.0, "J2000")?
            .velocity;
        let acceleration = Vector3D(std::array::from_fn(|i| (after[i] - before[i]) / 2.0));
        let actual = spice
            .spk()
            .apparent_state(301, et, "J2000", CN_S, earth, acceleration)?;
        let expected = spice
            .spk()
            .aberration_corrected_state(301, et, "J2000", CN_S, 399)?;
        for i in 0..3 {
            assert_that!(
                actual.state.velocity[i],
                near(expected.state.velocity[i], EPSILON)
            );
        }
        Ok(())
    }

    #[test]
    fn stellar_corrections_match_position_reader() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let spk = spice.spk();
        let et = Et::new(0.0);
        let velocity = spk.barycentric_state(399, et, "J2000")?.velocity;
        let position = |correction| {
            spk.easy_position(301, et, "J2000", correction, 399)
                .map(|(p, _)| p)
        };
        assert_eq!(
            spk.stellar_aberration(position(CN)?, velocity)?,
            position(CN_S)?
        );
        assert_eq!(
            spk.inverse_stellar_aberration(position(XCN)?, velocity)?,
            position(XCN_S)?
        );
        Ok(())
    }
}
