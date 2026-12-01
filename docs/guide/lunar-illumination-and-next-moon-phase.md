# Compute lunar illumination and the next Moon phase

Compute the Moon's illuminated fraction, elongation and phase angle in radians at a TT Julian day, and find the next new Moon, first quarter, full Moon or last quarter in TT days. The crate uses Meeus-style illumination geometry and roots of the apparent Sun–Moon longitude difference.

## Find the lit fraction, bright limb and next quarter

Use `moon_illumination` for phase geometry at an instant. Use `next_moon_quarter` for the next principal phase strictly after that instant. Compute the bright-limb position angle from apparent equatorial Sun and Moon positions.

```rust
use ricemath_sky::{
    bright_limb_angle, illuminated_fraction, julian_day, moon_illumination, moon_position,
    next_moon_quarter, sun_position,
};
use std::io::Write;
let jd_tt = julian_day(2024, 3, 20.0).unwrap(); // calendar date already in TT
let light = moon_illumination(jd_tt).unwrap();
assert!((0.0..=1.0).contains(&light.illuminated_fraction));
let sun = sun_position(jd_tt).unwrap();
let moon = moon_position(jd_tt).unwrap();
let limb = bright_limb_angle(
    sun.right_ascension,
    sun.declination,
    moon.right_ascension,
    moon.declination,
)
.unwrap();
assert!((0.0..core::f64::consts::TAU).contains(&limb));
let next = next_moon_quarter(jd_tt).unwrap();
assert!(next.jd_tt > jd_tt);
assert!(next_moon_quarter(next.jd_tt + 1.0).unwrap().jd_tt > next.jd_tt);
assert!(illuminated_fraction(f64::NAN).is_err());
writeln!(
    std::io::stdout(),
    "light={light:?}; limb={limb} rad; next={next:?}"
)
.unwrap();
```

The block runs as `lunar_illumination_and_next_moon_phase_block_1` in [tests/doc_examples.rs](../../tests/doc_examples.rs).

## Inputs

All floating inputs must be finite. The lower-level geometry functions accept caller-supplied positions and distances.

| Name | Unit | Valid range | Outside it |
|---|---|---|---|
| `jd_tt` | TT Julian days | within 365250 days of J2000.0 (JD 2451545.0) | `Error::InvalidInput` named `jd_tt` |
| `elongation` in `phase_angle`; `phase_angle` in `illuminated_fraction` | rad | [0, π] | `Error::InvalidInput` named after argument |
| `sun_distance_km`, `moon_distance_km` in `phase_angle` | km | strictly positive | `Error::Invalid interpersonalInput` named after argument |
| Sun/Moon right ascensions in `bright_limb_angle` | rad | any finite value | `Error::InvalidInput` named after argument |
| Sun/Moon declinations in `bright_limb_angle` | rad | [−π/2, π/2] | `Error::InvalidInput` named after argument |

The phase search needs up to ten more days inside the model range. `MoonQuarter` returns `quarter` (`Quarter::New`, `FirstQuarter`, `Full` or `LastQuarter`) and `jd_tt`.

## Handle errors

Propagate with `?`, or match `Error` with a fallback arm because it is non-exhaustive. Input checks follow argument order. The phase search returns `InvalidInput` if a sampled date leaves the model range, or `NoConvergence` if no crossing is bracketed within ten days. Position errors propagate unchanged.

## Accuracy

The [validation report](../validation-report.json) gives worst absolute error / fixture tolerance of 2.140e−2 for `moon_illumination` and 4.657e−2 for `next_moon_quarter`. The geometry ratios are 4.441e−4 for `phase_angle`, 6.250e−2 for `illuminated_fraction` and 7.336e−2 for `bright_limb_angle`. A ratio at most 1 passes.

[Design point C9](../../PLAN.md) states 1e−12 rad for phase angle, `16 × f64::EPSILON × k` for illuminated fraction `k`, and 1e−8 day for quarter times. The [phase spec](../../spec/phases.yaml) defines longitude-difference roots with day steps and bisection to 2^−30 day. These checks measure agreement with the stated models, not a real ephemeris.

## Pitfalls

- Elongation is the Sun–Earth–Moon angle; phase angle is the Sun–Moon–Earth angle. A phase angle of zero means full illumination; π means new Moon. `illuminated_fraction` uses cos² of the half angle.
- `phase_angle` expects both distances in kilometres. `sun_position` returns distance in au; convert with the public constant `ricemath_sky::constants::ASTRONOMICAL_UNIT_KM`.
- The bright-limb angle runs from north towards east in [0, 2π). Coincident or opposite directions have no unique limb orientation.
- Quarters use longitude differences, not an exact illuminated fraction. A fraction alone does not distinguish waxing from waning.
- Times are TT, not UTC or UT1. Keep Julian days in `f64`; convert a returned time with `ut1_from_tt` only when delta T is known.

## Related

[Convert time scales](gregorian-date-julian-day-and-time-scales.md), [compute Sun and Moon positions](sun-and-moon-positions.md), or [find moonrise](sunrise-sunset-twilight-and-moonrise.md). See [illumination rustdoc](../../src/illumination.rs), [illumination spec](../../spec/illumination.yaml), [phase rustdoc](../../src/phases.rs) and the [guide index](index.md).
