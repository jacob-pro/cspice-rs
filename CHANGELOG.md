# Changelog

## 0.2.0

This release includes a significant reworking of the API to support opt-out locking.

### Breaking changes

- Replace `with_spice_lock` and `try_with_spice_lock` with `let spice = CSpice::acquire();`.
  Acquisition blocks while another thread holds the lock. The lock is reentrant
  and stays held until the thread drops its last handle. Error handling is still 
  configured automatically.
- Call CSPICE operations through the handle:

  | 0.1.0 | 0.2.0 |
  | --- | --- |
  | `data::furnish(file)` | `spice.kernels().furnish(file)` |
  | `Et::from_string(text)` | `spice.time().string_to_et(text)` |
  | `spk::easier_reader(...)` | `spice.spk().easier_reader(...)` |
  | `gf::separation_search(...)` | `spice.gf().separation_search(...)` |
  | `RaDec::from(rect)` | `spice.coordinates().rect_to_radec(rect)` |
  | `a.separation_angle(&b)` | `spice.vectors().separation_angle(&a, &b)` |
  | `cell.append(42)` | `spice.cells().append_int(&mut cell, 42)` |
  | `window.window_cardinality()` | `spice.windows().cardinality(&mut window)` |

- Use `spice.time()` for conversions between `Et`, `DateTime` and `JulianDate`.
  `DateTime::year` is now `i32`. 
- Construct UTC offsets with `Utc::positive` or `Utc::negative` and handle
  invalid offsets with `UtcError`.
- With the `chrono` feature, conversions between Gregorian UTC dates and
  `chrono::DateTime<FixedOffset>` now use `TryFrom` and return `ChronoError` on failure.
- Import `AberrationCorrection` from the crate root. 
  Use `window::Endpoint` in place of `cell::Side` and import `ComparisonOperator` from `window`.
- Use `&'a SpiceStr` in place of `SpiceStr<'a>`, pass buffers by reference to
  `SpiceString::from_buffer` and replace `StringParam` variants with `StringParam::from`.

### Added

- Applications that guarantee exclusive access to CSPICE can call the unsafe
  `CSpice::initialize()` once before using `CSpice::acquire_unchecked()` to
  acquire handles without locking.
- Full coverage of Kernel management functions.
- Functions accepting `StringParam` now accept `&SpiceStr` directly without copying.

### Fixes

- Failed date conversions now return an error and restore the previous default
  calendar so subsequent conversions use the correct calendar.
- UTC offsets between −01:00 and 00:00 now retain their sign, including −00:30.
- Dates with years outside the `i16` range, such as 40,000, now round-trip
  through ephemeris time without truncating the year.
- Conversions to `chrono` now return errors for invalid dates and times instead
  of panicking. Conversions from `chrono` reject offsets with fractional minutes
  instead of silently rounding them.
