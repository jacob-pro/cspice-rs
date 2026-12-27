use crate::time::calendar::Calendar;
use crate::time::system::FormattableTimeSystem;
use crate::time::{Et, TimeOps};
use crate::Error;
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
    pub second: f64,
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
        second: f64,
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
    /// TIMOUT rounds to nine fractional digits. The precision of the input
    /// ephemeris time decreases with distance from J2000.
    pub fn et_to_date_time<C: Calendar, S: FormattableTimeSystem>(
        &self,
        et: Et,
        system: S,
    ) -> Result<DateTime<C, S>, Error> {
        // Extra # characters widen the year field to avoid TIMOUT's **** overflow marker.
        let picture = format!(
            "ERA:YYYY######:MM:DD:HR:MN:SC.######### ::{} ::{} ::RND",
            system.meta_marker(),
            C::SHORT_NAME
        );
        let output = self.et_to_string(et, picture)?;
        Ok(DateTime::from_time_output(&output, system)
            .expect("TIMOUT should return the requested calendar date and time fields"))
    }

    /// Convert a calendar date and time to ephemeris time (TDB).
    pub fn date_time_to_et<C: Calendar, S: FormattableTimeSystem>(
        &self,
        dt: DateTime<C, S>,
    ) -> Result<Et, Error> {
        let year = if dt.year > 0 {
            format!("{} AD", dt.year)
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
        let original = self.get_default_calendar();
        self.set_default_calendar(C::NAME)
            .expect("valid SPICE calendar");
        let et = self.string_to_et(date);
        self.set_default_calendar(original)
            .expect("previously valid SPICE calendar");
        et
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
            C::SHORT_NAME
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tests::cspice_with_test_kernels;
    use crate::time::calendar::{Gregorian, Julian, Mixed};
    use crate::time::system::{Tdb, Utc};
    use crate::time::JulianDate;

    #[test]
    fn failed_conversion_restores_default_calendar() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let timestamp = "2000 JAN 01 12:00:00 TDB";
        let before = spice.time().string_to_et(timestamp)?;
        let invalid = DateTime::<Julian, _>::new(2000, 99, 99, 0, 0, 0.0, Tdb);
        assert!(spice.time().date_time_to_et(invalid).is_err());
        assert_eq!(spice.time().string_to_et(timestamp)?, before);
        Ok(())
    }

    #[test]
    fn negative_subhour_offset_round_trip() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let offset = Utc::negative(0, 30).unwrap();
        let local = DateTime::<Gregorian, _>::new(2000, 1, 1, 11, 30, 0.0, offset);
        let et = spice.time().string_to_et("2000 JAN 01 12:00:00 UTC")?;
        assert_eq!(spice.time().date_time_to_et(local)?, et);
        assert_eq!(
            spice.time().et_to_date_time::<Gregorian, _>(et, offset)?,
            local
        );
        Ok(())
    }

    #[test]
    fn fractional_seconds_round_trip() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        for second in [0.1, 1.123_456_789, 55.12345, 59.99] {
            let dt = DateTime::<Gregorian, _>::new(2000, 1, 1, 12, 0, second, Tdb);
            let et = spice.time().date_time_to_et(dt)?;
            assert_eq!(spice.time().et_to_date_time::<Gregorian, _>(et, Tdb)?, dt);
        }
        Ok(())
    }

    #[test]
    fn rounding_carries_into_next_day() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let et = Et::new(43_200.0 - 0.2e-9);
        assert_eq!(
            spice.time().et_to_date_time::<Gregorian, _>(et, Tdb)?,
            DateTime::new(2000, 1, 2, 0, 0, 0.0, Tdb)
        );
        Ok(())
    }

    #[test]
    fn extended_years_round_trip() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        for year in [-40_000, -1, 0, 1, 99, 999, 1000, 11_000, 40_000, 1_000_000] {
            let dt = DateTime::<Gregorian, _>::new(year, 1, 1, 0, 0, 0.0, Tdb);
            let et = spice.time().date_time_to_et(dt)?;
            assert_eq!(spice.time().et_to_date_time::<Gregorian, _>(et, Tdb)?, dt);
        }
        Ok(())
    }

    #[test]
    fn test_jd_to_date_time() -> Result<(), Error> {
        let spice = cspice_with_test_kernels();
        let jd = JulianDate::<Tdb>::new(1502273.5);
        let et = spice.time().convert_uniform_time(jd)?;
        let dt = spice.time().et_to_date_time::<Mixed, _>(et, Tdb)?;
        assert_eq!(dt, DateTime::new(-599, 1, 1, 0, 0, 0.0, Tdb));
        Ok(())
    }
}
