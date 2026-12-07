# Compute sunrise, sunset, twilight and moonrise

Compute sunrise, solar noon, sunset, civil dawn and dusk, moonrise and moonset as UT1 Julian days using hourly samples and bisection. The same search finds rise, upper transit and set for a caller-supplied body.

## Find daily Sun, Moon and custom-body events

Choose the start of a UT1 day and supply delta T (`TT − UT1`) in seconds. The result contains optional `rise`, `transit` and `set` times. For twilight, `rise` means dawn and `set` means dusk.

```rust
use ricemath_sky::{
    BodyState, Twilight, delta_t, julian_day, moon_rise_set, rise_transit_set, sun_rise_set,
    twilight,
};
use std::io::Write;
let start = julian_day(2024, 3, 20.0).unwrap(); // UT1 days, midnight
let offset_s = delta_t(2024.0).unwrap();
let latitude = 51.48_f64.to_radians();
let sun = sun_rise_set(start, offset_s, latitude, 0.0).unwrap();
let civil = twilight(start, offset_s, latitude, 0.0, Twilight::Civil).unwrap();
assert!(civil.rise.unwrap() < sun.rise.unwrap());
assert!(sun.rise.unwrap() < sun.transit.unwrap());
assert!(sun.transit.unwrap() < sun.set.unwrap());
assert!(sun.set.unwrap() < civil.set.unwrap());
let moon = moon_rise_set(start, offset_s, latitude, 0.0).unwrap();
for time in [moon.rise, moon.transit, moon.set].into_iter().flatten() {
    assert!((start..=start + 1.0).contains(&time));
}
let fixed = rise_transit_set(start, offset_s, 0.0, 0.0, |_jd_tt| {
    Ok(BodyState {
        right_ascension: 0.0,
        declination: 0.0,
        standard_altitude: 0.0, // geometric centre at the horizon, radians
    })
})
.unwrap();
assert!(fixed.rise.is_some() && fixed.set.is_some());
let winter = julian_day(2024, 12, 21.0).unwrap();
let polar = sun_rise_set(winter, offset_s, 78.2_f64.to_radians(), 0.0).unwrap();
assert!(polar.rise.is_none() && polar.set.is_none());
assert!(sun_rise_set(start, offset_s, f64::NAN, 0.0).is_err());
writeln!(std::io::stdout(), "Sun={sun:?}; Moon={moon:?} (UT1 days)").unwrap();
```

The block runs as `sunrise_sunset_twilight_and_moonrise_block_1` in [tests/doc_examples.rs](../../tests/doc_examples.rs).

## Inputs

All numeric inputs must be finite. The event functions check inputs in argument order.

| Name | Unit | Valid range | Outside it |
|---|---|---|---|
| `jd_ut1_start` | UT1 Julian days | within 365250 days of J2000.0 (JD 2451545.0) | `Error::InvalidInput` |
| `delta_t` | seconds | [−1e6, 1e6] | `Error::InvalidInput` |
| `latitude` | geodetic radians | [−π/2, π/2] | `Error::InvalidInput` |
| `longitude` | radians, positive east | [−2π, 2π] | `Error::InvalidInput` |
| body callback | TT Julian days to `Result<BodyState, Error>` | finite RA and standard altitude; declination in [−π/2, π/2] rad | invalid state gives `Error::NoValue` |

Keep the whole search day and its TT conversions inside the model range. `Twilight::Civil`, `Nautical` and `Astronomical` select solar centre altitudes −6°, −12° and −18°. Sunrise and sunset use −50 arcminutes. Moonrise and moonset use `0.7275 × parallax − 0.5667°`, with parallax in radians after converting the degree term.

## Handle errors

Propagate with `?`, or match the non-exhaustive `Error` with a fallback arm. `InvalidInput` names the first invalid argument or sampled date. Callback errors propagate unchanged. Non-finite body fields or an out-of-range declination give `NoValue`.

A missing crossing gives `None`, including polar day or night. It is not an error. The example unwraps solar events only for its fixed equinox location; it handles optional lunar times separately.

## Accuracy

The [validation report](../validation-report.json) records worst absolute error / fixture tolerance of 4.656e−2 for each of `rise_transit_set`, `sun_rise_set`, `twilight` and `moon_rise_set`. A ratio at most 1 passes. [Design point C9](../../PLAN.md) gives the event fixture tolerance as `1e−8 + 1e−11 / |g′|` day, where `g` is altitude minus standard altitude.

The [search](../../spec/riseset.yaml), [solar events](../../spec/sun_events.yaml) and [lunar events](../../spec/moon_events.yaml) specs define hourly sampling followed by bisection to a bracket of 2^−30 day. Formula agreement does not measure accuracy against a real ephemeris or local weather.

## Pitfalls

- UT1 is not UTC or local civil time. Convert returned days with `calendar_date` while retaining their UT1 meaning.
- Each field is the first event in the chosen day. Moonset can precede moonrise; the fields need not describe one passage above the horizon.
- Two crossings within one hour can be missed, especially for a grazing body at high latitude.
- The wrappers use their stated standard altitudes. Use a callback for a different horizon definition; do not add parallax or refraction again to wrapper results.
- The callback receives TT, not UT1. Supply apparent equatorial coordinates in radians in the same frame as apparent sidereal time.

## Related

[Convert time scales](gregorian-date-julian-day-and-time-scales.md), [compute positions](sun-and-moon-positions.md), or [apply parallax and refraction](topocentric-parallax-and-atmospheric-refraction.md). See [search rustdoc](../../src/riseset.rs), [solar event rustdoc](../../src/sun_events.rs), [lunar event rustdoc](../../src/moon_events.rs) and the [guide index](index.md).
