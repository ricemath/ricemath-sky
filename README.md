# ricemath-sky

Practical astronomy in Rust for `f64`: the Julian day of a calendar date and back, the difference
`TT - UT1` (delta T) of a stated rule, the obliquity, the nutation, coordinate changes and the sidereal
time, the positions of the Sun and the Moon, the parallax and the refraction, the times of rise, transit
and set and of twilight, and the illumination and the quarters of the Moon. `no_std`, no allocation, no
unsafe code, no ephemeris file, results bit-identical on every platform (all transcendental math through
`libm`).

## Status: started, nothing published

The repository is seeded: the shared API, the time and frame functions, the oracle fixtures of every
planned function and the gate. The SkyBuild factory writes the other functions row by row (`PLAN.md`).
Nothing is on crates.io; the crate has `publish = false`.

Every function is checked against an mpmath oracle of its stated model at 40 digits, with an independent
second calculation in the generator (for example the Kepler equation for the solar series, a second
lunar series, rotation matrices, Python's calendar), against numpy float64 where a textbook form exists,
and by properties. The accuracy of the models themselves is stated, not measured against an ephemeris:
the Sun to about 0.01 degree, the Moon to about 10 arcseconds. There is no comparison with another
astronomy package yet.

```rust
use ricemath_sky::{calendar_date, greenwich_mean_sidereal_time, julian_day};

let jd = julian_day(2024, 3, 20.5).unwrap(); // 2460390.0
let date = calendar_date(jd).unwrap(); // 2024-03-20.5
let gmst = greenwich_mean_sidereal_time(jd).unwrap(); // radians in [0, 2 pi)
```

Units: angles in radians, times as Julian days (the argument name gives the time scale: `jd_tt` is TT,
`jd_ut1` is UT1), delta T in seconds, distances in kilometres (Moon, observer) or astronomical units
(Sun). Longitudes are positive to the east; azimuths are measured from the north towards the east.

## Functions

The release row fills this table (function, what it gives, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
