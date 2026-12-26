use crate::common::{GET, SET};
use crate::error::get_last_error;
use crate::string::CStrExt;
use crate::time::calendar::Calendar;
use crate::time::julian_date::JulianDate;
use crate::time::system::FormattableTimeSystem;
use crate::time::{Et, TimeOps, CALENDAR};
use crate::Error;
use cspice_sys::{timdef_c, SpiceInt};
use std::fmt::{Display, Formatter};
use std::marker::PhantomData;

/// An instant in time, typically expressed as a date and time of day.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct DateTime<T: Calendar, S: FormattableTimeSystem> {
    /// Astronomical year, with year 0 representing 1 BC.
    pub year: i32,
    pub month: u8,
    pub day: u8,
    pub hour: u8,
    pub minute: u8,
    pub second: f32,
    pub system: S,
    calendar: PhantomData<T>,
}

impl<C: Calendar, S: FormattableTimeSystem> DateTime<C, S> {
    #[inline]
    pub fn new(
        year: i32,
        month: u8,
        day: u8,
        hour: u8,
        minute: u8,
        second: f32,
        system: S,
    ) -> Self {
        Self {
            year,
            month,
            day,
            hour,
            minute,
            second,
            system,
            calendar: Default::default(),
        }
    }

    fn from_time_output(output: &str, system: S) -> Option<Self> {
        let mut fields = output.split(':').map(str::trim);
        let era = fields.next()?;
        let year = fields.next()?.parse::<i64>().ok()?;
        let year = i32::try_from(if era == "B.C." { 1 - year } else { year }).ok()?;
        Some(Self::new(
            year,
            fields.next()?.parse().ok()?,
            fields.next()?.parse().ok()?,
            fields.next()?.parse().ok()?,
            fields.next()?.parse().ok()?,
            fields.next()?.parse().ok()?,
            system,
        ))
    }
}

impl TimeOps {
    /// Convert ephemeris time to a calendar date and time in the specified system.
    pub fn et_to_date_time<C: Calendar, S: FormattableTimeSystem>(
        &self,
        et: Et,
        system: S,
    ) -> Result<DateTime<C, S>, Error> {
        // Extra # characters widen the year field to avoid TIMOUT's **** overflow marker.
        let picture = format!(
            "ERA:YYYY######:MM:DD:HR:MN:SC.##### ::{} ::{}",
            system.meta_marker(),
            C::short_name()
        );
        let output = self.time_out(et, picture)?;
        Ok(DateTime::from_time_output(&output, system)
            .expect("TIMOUT should return the requested calendar date and time fields"))
    }

    /// Convert a calendar date and time to ephemeris time (TDB).
    pub fn date_time_to_et<C: Calendar, S: FormattableTimeSystem>(
        &self,
        dt: DateTime<C, S>,
    ) -> Result<Et, Error> {
        // Get default calendar setting
        let mut original_cal = [0; 12];
        unsafe {
            timdef_c(
                GET.as_spice_ptr(),
                CALENDAR.as_spice_ptr(),
                original_cal.len() as SpiceInt,
                original_cal.as_mut_ptr(),
            );
        };
        get_last_error().unwrap();
        let year = if dt.year > 0 {
            dt.year.to_string()
        } else {
            format!("{} BC", 1 - i64::from(dt.year))
        };
        let date = format!(
            "{year}-{}-{} {}:{}:{} {}",
            dt.month,
            dt.day,
            dt.hour,
            dt.minute,
            dt.second,
            dt.system.meta_marker(),
        );
        self.set_default_calendar::<C>();
        let et = self.string_to_et(date);
        // Restore default calendar
        unsafe {
            timdef_c(
                SET.as_spice_ptr(),
                CALENDAR.as_spice_ptr(),
                0,
                original_cal.as_mut_ptr(),
            );
        };
        get_last_error().unwrap();
        et
    }

    /// Convert a Julian date using the default offset of its time system.
    pub fn julian_date_to_date_time<C: Calendar, S: FormattableTimeSystem>(
        &self,
        jd: JulianDate<S>,
    ) -> Result<DateTime<C, S>, Error> {
        self.et_to_date_time(self.julian_date_to_et(jd)?, S::default())
    }
}

impl<C: Calendar, S: FormattableTimeSystem> Display for DateTime<C, S> {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}-{}-{} {}:{}:{} {} {}",
            self.year,
            self.month,
            self.day,
            self.hour,
            self.minute,
            self.second,
            self.system.meta_marker(),
            C::short_name()
        )
    }
}
