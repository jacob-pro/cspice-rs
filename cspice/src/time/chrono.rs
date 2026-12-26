use super::{
    calendar::Gregorian,
    system::{Utc, UtcError},
    DateTime,
};
use chrono::{Datelike, FixedOffset, TimeDelta, TimeZone, Timelike};

/// Errors converting between CSPICE and Chrono date-times.
#[derive(Debug, thiserror::Error)]
pub enum ChronoError {
    #[error("Invalid or unrepresentable calendar date or time")]
    InvalidDateTime,
    #[error("UTC offset must be a whole number of minutes")]
    SubMinute,
    #[error(transparent)]
    Utc(#[from] UtcError),
}

impl TryFrom<chrono::DateTime<FixedOffset>> for DateTime<Gregorian, Utc> {
    type Error = ChronoError;

    fn try_from(c: chrono::DateTime<FixedOffset>) -> Result<Self, Self::Error> {
        let offset = c.offset().local_minus_utc();
        if offset % 60 != 0 {
            return Err(ChronoError::SubMinute);
        }
        let local = c
            .naive_utc()
            .checked_add_offset(*c.offset())
            .ok_or(ChronoError::InvalidDateTime)?;
        let ns = u64::from(local.second()) * 1_000_000_000 + u64::from(local.nanosecond());
        let seconds = ns as f64 / 1_000_000_000.0;
        let hours = (offset.unsigned_abs() / 3600) as u8;
        let minutes = (offset.unsigned_abs() / 60 % 60) as u8;
        let system = if offset < 0 {
            Utc::negative(hours, minutes)?
        } else {
            Utc::positive(hours, minutes)?
        };
        Ok(Self::new(
            local.year(),
            local.month() as u8,
            local.day() as u8,
            local.hour() as u8,
            local.minute() as u8,
            seconds,
            system,
        ))
    }
}

/// Seconds in `60.0..61.0` represent a leap second. This conversion does not
/// consult a leap seconds kernel to verify the date.
impl TryFrom<DateTime<Gregorian, Utc>> for chrono::DateTime<FixedOffset> {
    type Error = ChronoError;

    fn try_from(t: DateTime<Gregorian, Utc>) -> Result<Self, Self::Error> {
        if !(0.0..61.0).contains(&t.second) {
            return Err(ChronoError::InvalidDateTime);
        }
        let zone_seconds =
            i32::from(t.system.zone_hours()) * 3600 + i32::from(t.system.zone_minutes()) * 60;
        let offset = if t.system.is_negative() {
            FixedOffset::west_opt(zone_seconds)
        } else {
            FixedOffset::east_opt(zone_seconds)
        }
        .expect("CSPICE UTC offsets fit within Chrono’s fixed offset range");
        let ns = (t.second.fract() * 1_000_000_000.0).round() as i64;
        let dt = offset
            .with_ymd_and_hms(
                t.year,
                t.month as u32,
                t.day as u32,
                t.hour as u32,
                t.minute as u32,
                (t.second as u32).min(59),
            )
            .single()
            .ok_or(ChronoError::InvalidDateTime)?;
        // Chrono encodes leap seconds as extra nanoseconds on second 59.
        let dt = if t.second >= 60.0 {
            dt.with_nanosecond(1_000_000_000)
                .ok_or(ChronoError::InvalidDateTime)?
        } else {
            dt
        };
        dt.checked_add_signed(TimeDelta::nanoseconds(ns))
            .ok_or(ChronoError::InvalidDateTime)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chrono_offsets_round_trip() -> Result<(), ChronoError> {
        for seconds in [-46740, -9000, -1800, 0, 1800, 9000, 46740] {
            let offset = FixedOffset::east_opt(seconds).unwrap();
            let original = offset.timestamp_opt(0, 0).unwrap();
            let converted =
                chrono::DateTime::<FixedOffset>::try_from(DateTime::try_from(original)?)?;
            assert_eq!(converted.offset(), &offset);
            assert_eq!(converted, original);
        }
        Ok(())
    }

    #[test]
    fn chrono_rejects_invalid_dates_and_times() {
        let mut dt = DateTime::<Gregorian, _>::new(2023, 2, 29, 0, 0, 0.0, Utc::default());
        assert!(chrono::DateTime::<FixedOffset>::try_from(dt).is_err());
        dt.day = 28;
        for second in [f64::NAN, -0.5, 61.0] {
            dt.second = second;
            assert!(chrono::DateTime::<FixedOffset>::try_from(dt).is_err());
        }
    }

    #[test]
    fn extended_chrono_years_round_trip() -> Result<(), ChronoError> {
        let offset = FixedOffset::east_opt(0).unwrap();
        for year in [-40_000, 40_000] {
            let original = offset.with_ymd_and_hms(year, 1, 1, 0, 0, 0).unwrap();
            let dt = DateTime::try_from(original)?;
            assert_eq!(dt.year, year);
            assert_eq!(chrono::DateTime::<FixedOffset>::try_from(dt)?, original);
        }
        Ok(())
    }

    #[test]
    fn rejects_unrepresentable_chrono_offsets() {
        for seconds in [-13 * 3600, 14 * 3600] {
            let offset = FixedOffset::east_opt(seconds).unwrap();
            let dt = offset.timestamp_opt(0, 0).unwrap();
            assert!(matches!(
                DateTime::try_from(dt),
                Err(ChronoError::Utc(UtcError::OutOfRange))
            ));
        }
    }

    #[test]
    fn rejects_subminute_chrono_offsets() {
        let offset = FixedOffset::east_opt(1).unwrap();
        let dt = offset.timestamp_opt(0, 0).unwrap();
        assert!(matches!(
            DateTime::try_from(dt),
            Err(ChronoError::SubMinute)
        ));
    }

    #[test]
    fn rounds_subnanoseconds_into_next_minute() -> Result<(), ChronoError> {
        let dt =
            DateTime::<Gregorian, _>::new(2024, 1, 1, 12, 34, 59.999_999_999_8, Utc::default());
        assert_eq!(
            chrono::DateTime::<FixedOffset>::try_from(dt)?,
            chrono::DateTime::parse_from_rfc3339("2024-01-01T12:35:00Z").unwrap()
        );
        Ok(())
    }

    #[test]
    fn rounds_leap_second_into_next_day() -> Result<(), ChronoError> {
        let dt =
            DateTime::<Gregorian, _>::new(2016, 12, 31, 23, 59, 60.999_999_999_8, Utc::default());
        assert_eq!(
            chrono::DateTime::<FixedOffset>::try_from(dt)?,
            chrono::DateTime::parse_from_rfc3339("2017-01-01T00:00:00Z").unwrap()
        );
        Ok(())
    }

    #[test]
    fn test_chrono_conversions() -> Result<(), ChronoError> {
        let cases = [
            (
                "2016-12-31T23:59:60Z",
                DateTime::new(2016, 12, 31, 23, 59, 60.0, Utc::default()),
            ),
            (
                "2016-12-31T23:59:60.500Z",
                DateTime::new(2016, 12, 31, 23, 59, 60.5, Utc::default()),
            ),
            (
                "2016-12-31T23:59:60.999999999Z",
                DateTime::new(2016, 12, 31, 23, 59, 60.999_999_999, Utc::default()),
            ),
            (
                "2017-01-01T05:29:60.500+05:30",
                DateTime::new(2017, 1, 1, 5, 29, 60.5, Utc::positive(5, 30)?),
            ),
            (
                "2024-01-01T12:34:59.999999999Z",
                DateTime::new(2024, 1, 1, 12, 34, 59.999_999_999, Utc::default()),
            ),
            (
                "2024-02-29T00:15:56.5+05:30",
                DateTime::<Gregorian, _>::new(2024, 2, 29, 0, 15, 56.5, Utc::positive(5, 30)?),
            ),
            (
                "2023-12-31T23:59:59.125-03:30",
                DateTime::new(2023, 12, 31, 23, 59, 59.125, Utc::negative(3, 30)?),
            ),
            (
                "2000-01-01T11:30:00-00:30",
                DateTime::new(2000, 1, 1, 11, 30, 0.0, Utc::negative(0, 30)?),
            ),
            (
                "2000-01-01T12:00:00Z",
                DateTime::new(2000, 1, 1, 12, 0, 0.0, Utc::default()),
            ),
        ];

        for (timestamp, local) in cases {
            let expected = chrono::DateTime::parse_from_rfc3339(timestamp).unwrap();
            assert_eq!(DateTime::try_from(expected)?, local);

            let converted = chrono::DateTime::<FixedOffset>::try_from(local)?;
            assert_eq!(converted, expected);
            assert_eq!(converted.offset(), expected.offset());
        }
        Ok(())
    }
}
