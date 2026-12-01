# Convert celestial coordinates and compute sidereal time

Convert ecliptic longitude and latitude to equatorial right ascension (RA) and declination, then to horizontal azimuth and altitude in radians. Use IAU 1980 mean obliquity and IAU 1982 Greenwich mean sidereal time (GMST); apparent sidereal time (GAST) adds the equation of the equinoxes.

## Compute an airless horizontal direction

This example rotates a mean ecliptic direction using mean obliquity and GMST. Local sidereal time is Greenwich sidereal time plus east longitude; hour angle is local sidereal time minus RA.

```rust
use ricemath_sky::{
    angular_separation, ecliptic_to_equatorial, equatorial_to_horizontal,
    greenwich_mean_sidereal_time, julian_day, mean_obliquity, tt_from_ut1,
};
use std::io::Write;
let jd_ut1 = julian_day(2000, 1, 1.5).unwrap(); // UT1 days
let jd_tt = tt_from_ut1(jd_ut1, 63.86).unwrap(); // delta T in seconds
let equatorial = ecliptic_to_equatorial(0.0, 0.0, mean_obliquity(jd_tt).unwrap()).unwrap();
let local_sidereal = greenwich_mean_sidereal_time(jd_ut1).unwrap() + 0.0; // east longitude, rad
let horizontal = equatorial_to_horizontal(
    local_sidereal - equatorial.right_ascension,
    equatorial.declination,
    51.48_f64.to_radians(),
)
.unwrap();
let separation = angular_separation(
    equatorial.right_ascension,
    equatorial.declination,
    equatorial.right_ascension,
    equatorial.declination,
)
.unwrap();
assert!(separation.abs() <= f64::EPSILON);
assert!((0.0..core::f64::consts::TAU).contains(&horizontal.azimuth));
writeln!(
    std::io::stdout(),
    "azimuth={} rad; altitude={} rad",
    horizontal.azimuth,
    horizontal.altitude
)
.unwrap();
```

The block runs as `celestial_coordinates_and_sidereal_time_block_1` in [tests/doc_examples.rs](../../tests/doc_examples.rs).

## Inputs

All floating inputs must be finite; invalid inputs return `Error::InvalidInput`.

| Name | Unit | Valid range | Outside it |
|---|---|---|---|
| `jd_tt`, `jd_ut1` for frame models | Julian days, named scale | within 365250 days of J2000.0 (JD 2451545.0) | Error named after argument |
| `latitude`, `declination`, `dec1`, `dec2`, `obliquity` | rad | [−π/2, π/2] | Error named after argument |
| `longitude`, `hour_angle`, `ra1`, `ra2` | rad | any finite value | Error named after argument |

## Handle errors

Propagate with `?`, or match `Error::InvalidInput { name, reason }` and a fallback arm because `Error` is non-exhaustive. Correct the first invalid input in argument order. The example's `unwrap` calls assume its fixed inputs.

## Accuracy

The [validation report](../validation-report.json) gives worst absolute error / fixture tolerance, with ratios at most 1 passing:

| Function | Worst ratio |
|---|---|
| `mean_obliquity` / `nutation` | 5.551e−3 / 1.984e−3 |
| `ecliptic_to_equatorial` / `equatorial_to_horizontal` | 7.527e−2 / 7.542e−2 |
| `greenwich_mean_sidereal_time` / `greenwich_apparent_sidereal_time` | 2.262e−1 / 2.256e−1 |
| `angular_separation` | 1.597e−1 |

[spec/frames.yaml](../../spec/frames.yaml) states 1e−14 rad tolerance, with a conditioning term for RA/azimuth near poles and 1e−10 rad for sidereal time. These are formula agreement checks; they do not measure accuracy against a real ephemeris.

## Pitfalls

- Convert degrees to radians before calling. RA, azimuth and sidereal time return in [0, 2π); azimuth starts at north and increases eastward.
- For apparent coordinates, use `nutation` and `greenwich_apparent_sidereal_time(jd_ut1, jd_tt)`. Do not mix mean and apparent frames or replace UT1 with TT.
- At a pole, RA or azimuth is ill-conditioned. `angular_separation` uses the Vincenty atan2 form for very small and nearly opposite separations.
- Keep Julian days in `f64`; `f32` resolves only 0.25 day near JD 2.46e6 ([C1](../../PLAN.md)).

## Related

[Convert time scales](gregorian-date-julian-day-and-time-scales.md), [compute Sun and Moon positions](sun-and-moon-positions.md), or [apply parallax and refraction](topocentric-parallax-and-atmospheric-refraction.md). See [frame function rustdoc](../../src/frames.rs) for `nutation`, `mean_obliquity` and the coordinate functions.
