# Correct topocentric parallax and atmospheric refraction

Correct geocentric right ascension and declination for topocentric parallax, then add atmospheric refraction to an airless altitude in radians using Saemundsson's formula. Bennett's formula removes refraction from an observed apparent altitude; both use pressure in hectopascals and temperature in degrees Celsius.

## Compute an observer's apparent altitude

Subtract the observer vector with `topocentric_equatorial`, rotate to the local horizon, then add refraction. This equatorial observer sees the Moon on the meridian; longitude is east-positive.

```rust
use ricemath_sky::{
    equatorial_to_horizontal, geocentric_observer, moon_position, refraction_from_apparent,
    refraction_from_true, topocentric_equatorial,
};
use std::io::Write;
let moon = moon_position(2_451_545.0).unwrap(); // TT Julian days
let (latitude, height_m) = (0.0, 0.0); // geodetic radians, ellipsoid metres
let observer = geocentric_observer(latitude, height_m).unwrap();
let local_sidereal = moon.right_ascension; // choose the instant's meridian longitude
let top = topocentric_equatorial(
    moon.right_ascension,
    moon.declination,
    moon.distance,
    latitude,
    height_m,
    local_sidereal,
)
.unwrap();
let horizontal = equatorial_to_horizontal(
    local_sidereal - top.right_ascension,
    top.declination,
    latitude,
)
.unwrap();
let apparent =
    horizontal.altitude + refraction_from_true(horizontal.altitude, 1_010.0, 10.0).unwrap();
let recovered = apparent - refraction_from_apparent(apparent, 1_010.0, 10.0).unwrap();
assert!((recovered - horizontal.altitude).abs() < (0.1_f64 / 60.0).to_radians());
assert!(refraction_from_true(0.0, 0.0, 10.0).unwrap().abs() <= f64::EPSILON);
writeln!(
    std::io::stdout(),
    "observer={observer:?}; top={top:?}; apparent altitude={apparent} rad"
)
.unwrap();
```

The block runs as `topocentric_parallax_and_atmospheric_refraction_block_1` in [tests/doc_examples.rs](../../tests/doc_examples.rs).

## Inputs

All floating inputs must be finite. Invalid inputs return `Error::InvalidInput` named after the argument.

| Name | Unit | Valid range | Outside it |
|---|---|---|---|
| `latitude`, `declination` | rad | [−π/2, π/2] | Error |
| `height_m` | m above ellipsoid | [−10000, 100000] | Error |
| `distance_km` | km, geocentric | at least 10000 | Error |
| `right_ascension`, `local_sidereal_time` | rad | any finite value | Error |
| `altitude` (true or apparent, per function) | rad | [−2° converted to radians, π/2] | Error |
| `pressure_hpa` | hPa | at least 0 | Error |
| `temperature_c` | °C | greater than −273 | Error |

## Handle errors

Use `?` to propagate errors or match `Error::InvalidInput { name, reason }`, with a fallback for the non-exhaustive enum. Checks follow argument order. Do not apply refraction below its altitude range: return the airless direction or report that the correction is unavailable. The example unwraps fixed valid inputs.

## Accuracy

The [validation report](../validation-report.json) gives worst absolute error / fixture tolerance: `geocentric_observer` 1.110e−1; `topocentric_equatorial` 6.002e−2; `refraction_from_apparent` 4.685e−2; `refraction_from_true` 2.296e−2. Ratios at most 1 pass. These measure agreement with the stated formulas, not atmospheric or observational accuracy.

[spec/refraction.yaml](../../spec/refraction.yaml) checks that the two correlations are inverse to 0.1 arcminute at 1010 hPa and 10 °C; they are separate approximations. [spec/parallax.yaml](../../spec/parallax.yaml) defines the observer-vector subtraction and its geometric checks.

## Pitfalls

- Use geodetic latitude and ellipsoid height, not geocentric latitude or height in kilometres. Observer `rho_sin` and `rho_cos` are in Earth equatorial radii.
- Add Saemundsson's correction to true altitude; subtract Bennett's correction from apparent altitude. Pass Celsius, not kelvin. At zero pressure the correction is zero; negative formula values near the zenith are clipped to zero.
- Compute local sidereal time from Greenwich sidereal time plus east longitude. Use an apparent sidereal frame with the apparent lunar RA. The example chooses the meridian directly.
- Use `f64` for angles and Julian days; `f32` dates near JD 2.46e6 resolve only 0.25 day ([C1](../../PLAN.md)).

## Related

[Compute Sun and Moon positions](sun-and-moon-positions.md), [compute sidereal time and horizontal coordinates](celestial-coordinates-and-sidereal-time.md), and [convert time scales](gregorian-date-julian-day-and-time-scales.md). See [parallax rustdoc](../../src/parallax.rs) and [refraction rustdoc](../../src/refraction.rs) for the four correction functions.
