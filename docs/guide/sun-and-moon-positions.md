# Compute Sun and Moon positions

Compute geocentric Sun and Moon right ascension, declination and ecliptic coordinates in radians at a TT Julian day, with Sun distance in astronomical units (au) and Moon distance in kilometres. The crate uses the short solar equation-of-centre series and a truncated lunar series associated with Meeus's practical astronomy formulas.

## Compute both positions at one instant

Both results use the equinox of date. RA and declination are apparent; the result structs also expose geometric ecliptic coordinates. This example prints the equatorial coordinates and distances.

```rust
use ricemath_sky::{julian_day, moon_position, sun_position};
use std::io::Write;
let jd_tt = julian_day(2000, 1, 1.5).unwrap(); // calendar date already in TT
let sun = sun_position(jd_tt).unwrap();
let moon = moon_position(jd_tt).unwrap();
assert!((0.983..=1.017).contains(&sun.distance));
assert!((356_000.0..=407_000.0).contains(&moon.distance));
assert!(sun_position(f64::NAN).is_err());
assert!(moon_position(jd_tt + 365_251.0).is_err());
writeln!(
    std::io::stdout(),
    "Sun: RA={} rad, dec={} rad, distance={} au",
    sun.right_ascension,
    sun.declination,
    sun.distance
)
.unwrap();
writeln!(
    std::io::stdout(),
    "Moon: RA={} rad, dec={} rad, distance={} km",
    moon.right_ascension,
    moon.declination,
    moon.distance
)
.unwrap();
```

The block runs as `sun_and_moon_positions_block_1` in [tests/doc_examples.rs](../../tests/doc_examples.rs).

## Inputs

| Name | Unit | Valid range | Outside it |
|---|---|---|---|
| `jd_tt` in both functions | TT Julian days | finite, within 365250 days of J2000.0 (JD 2451545.0) | `Error::InvalidInput` named `jd_tt` |

## Handle errors

Propagate errors with `?`, or match `Error::InvalidInput { name, reason }` to reject a bad date. Include a fallback match arm for the non-exhaustive `Error`. The example unwraps a fixed valid date and checks non-finite and out-of-range dates explicitly.

## Accuracy

The [validation report](../validation-report.json) records worst absolute error / fixture tolerance of 1.308e−1 for `sun_position` and 9.229e−1 for `moon_position`. Ratios at most 1 pass; both compare with the stated series in mpmath at 40 digits. These are numerical model checks, not measurements against a real ephemeris.

[spec/sun.yaml](../../spec/sun.yaml) specifies fixture tolerances of 1e−11 rad for angles and 2e−13 au for distance. The Sun model uses the equation of the centre through sin 3M. The [Moon model](../../spec/moon.yaml) has 60 longitude/distance terms and 60 latitude terms, plus additive terms. No independent astronomy package comparison is recorded for the Moon. The report does not establish observational accuracy for either model.

## Pitfalls

- Use TT, not UT1 or UTC. Convert UT1 with `tt_from_ut1`; `julian_day` alone does not change a time scale.
- Do not pass solar distance in au to a function expecting kilometres. Lunar `distance` is centre-to-centre; `parallax` is an angle in radians.
- These are geocentric positions. For an observer's direction, apply topocentric parallax before converting to horizontal coordinates.
- Sun `true_longitude` and Moon `longitude` are geometric; `apparent_longitude` includes each model's stated corrections. RA and longitude wrap to [0, 2π); declination and lunar latitude are signed.
- Use `f64` throughout. Near JD 2.46e6, `f32` resolves 0.25 day ([C1](../../PLAN.md)); widening it later cannot recover lost time.

## Related

[Convert time scales](gregorian-date-julian-day-and-time-scales.md), [convert celestial coordinates](celestial-coordinates-and-sidereal-time.md), and [apply parallax/refraction](topocentric-parallax-and-atmospheric-refraction.md). See [Sun rustdoc](../../src/sun.rs) and [Moon rustdoc](../../src/moon.rs) for every result field, and the [function index](../../README.md#find-a-function) for `sun_rise_set`, `moon_rise_set` and `moon_illumination`.
