# Convert Gregorian dates, Julian days, UT1 and TT

Convert a proleptic Gregorian date to a Julian day in days, then convert UT1 to Terrestrial Time (TT) using delta T (`TT − UT1`) in seconds. `delta_t` implements the crate's fixed Espenak–Meeus polynomial rule and Morrison–Stephenson long-term parabola.

## Compute a TT Julian day from a UT1 date

This date denotes UT1. Calendar conversion alone preserves the time scale. The example prints the UT1 and TT Julian days and converts back to calendar fields.

```rust
use ricemath_sky::{calendar_date, delta_t, julian_day, tt_from_ut1, ut1_from_tt};
use std::io::Write;
let jd_ut1 = julian_day(2000, 1, 1.5).unwrap(); // UT1, January 1 at noon
let offset_s = delta_t(2000.0).unwrap(); // decimal year -> TT - UT1, seconds
let jd_tt = tt_from_ut1(jd_ut1, offset_s).unwrap();
let date = calendar_date(ut1_from_tt(jd_tt, offset_s).unwrap()).unwrap();
assert_eq!((date.year, date.month), (2000, 1));
assert!((date.day - 1.5).abs() <= f64::EPSILON);
assert!(jd_tt > jd_ut1);
assert!(julian_day(1900, 2, 29.0).is_err()); // not a Gregorian leap year
writeln!(
    std::io::stdout(),
    "UT1={jd_ut1} d; TT={jd_tt} d; date={date:?}"
)
.unwrap();
```

The block runs as `gregorian_date_julian_day_and_time_scales_block_1` in [tests/doc_examples.rs](../../tests/doc_examples.rs).

## Inputs

All floating inputs must be finite. Each out-of-range input returns `Error::InvalidInput`.

| Name | Unit | Valid range | Outside it |
|---|---|---|---|
| `year` in `julian_day` | astronomical year | −9999 through 9999, integer | Error named `year` |
| `month` | month number | 1 through 12 | Error named `month` |
| `day` | day of month, with fraction | [1, days in month + 1) | Error named `day` |
| `jd` in `calendar_date` | days | dates in calendar years −9999 through 9999 | Error named `jd` |
| `year` in `delta_t` | decimal year | [−9999, 9999] | Error named `year` |
| `jd_ut1` / `jd_tt` in scale conversion | days | any finite value | Error named after argument |
| `delta_t` in scale conversion | seconds | [−1e6, 1e6] | Error named `delta_t` |

## Handle errors

Use `?` in a function returning `Result`, or match `Error::InvalidInput { name, reason }` to correct an input. Checks follow argument order. `Error` is non-exhaustive, so include a fallback arm when matching it. The example unwraps known valid inputs only.

## Accuracy

The [validation report](../validation-report.json) records these worst absolute errors divided by each fixture's tolerance: `julian_day`, `calendar_date`, `tt_from_ut1`, `ut1_from_tt`: 0; `delta_t`: 2.842e−4. A ratio at most 1 passes. This measures agreement with the stated models, not measured Earth rotation.

[spec/time.yaml](../../spec/time.yaml) gives tolerances of 4 ε |JD| days for Julian day, exact year/month, 2 ε |jd| days for calendar day, and 1e−12 seconds for delta T; ε is `f64::EPSILON`. Delta T is an estimate; supply measured `TT − UT1` when available.

## Pitfalls

- This is the Gregorian calendar even before 1582; year zero is 1 BC. The fractional day starts at midnight, but integer Julian days start at noon.
- UT1 is not UTC. The crate provides no UTC-to-UT1 conversion; delta T is not `TT − UTC`.
- Keep dates in `f64`; near JD 2.46e6, `f32` resolves only 0.25 day ([C1](../../PLAN.md)). Converting an already rounded `f32` cannot recover its lost time.
- The delta-T rule has a 3.27-second step at 1900. Calendar range is wider than the position models' range.

## Related

Use TT for [Sun and Moon positions](sun-and-moon-positions.md) and UT1 for [sidereal time](celestial-coordinates-and-sidereal-time.md). See [time function rustdoc](../../src/time.rs) for all five functions and [PLAN.md](../../PLAN.md) for the delta-T segments.
