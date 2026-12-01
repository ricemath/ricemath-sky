# ricemath-sky

Practical astronomy in Rust for `f64`: the Julian day of a calendar date and back, the difference
`TT - UT1` (delta T) of a stated rule, the obliquity, the nutation, coordinate changes and the sidereal
time, the positions of the Sun and the Moon, the parallax and the refraction, the times of rise, transit
and set and of twilight, and the illumination and the quarters of the Moon. `no_std`, no allocation, no
unsafe code, no ephemeris file, results bit-identical on every platform (all transcendental math through
`libm`).

## Status: release 0.1 ready for the owner

Release 0.1.0 is ready for the owner to publish. Nothing is on crates.io yet; the crate keeps
`publish = false`. See the [release checklist](docs/release-checklist-0.1.md).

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

For sunrise, solar noon and sunset at Greenwich (51.48° N, 0° E):

```rust
use ricemath_sky::{delta_t, julian_day, sun_rise_set};

let jd_ut1_start = julian_day(2024, 3, 20.0).unwrap();
let latitude = 51.48 * core::f64::consts::PI / 180.0;
let events = sun_rise_set(jd_ut1_start, delta_t(2024.0).unwrap(), latitude, 0.0).unwrap();
// Each event is an Option<f64>: a UT1 Julian day, or None if absent that day.
let sunrise_jd_ut1 = events.rise.unwrap();
let noon_jd_ut1 = events.transit.unwrap();
let sunset_jd_ut1 = events.set.unwrap();
assert!(jd_ut1_start <= sunrise_jd_ut1);
assert!(sunrise_jd_ut1 < noon_jd_ut1 && noon_jd_ut1 < sunset_jd_ut1);
assert!(sunset_jd_ut1 <= jd_ut1_start + 1.0);
```

Units: angles in radians, times as Julian days (the argument name gives the time scale: `jd_tt` is TT,
`jd_ut1` is UT1), delta T in seconds, distances in kilometres (Moon, observer) or astronomical units
(Sun). Longitudes are positive to the east; azimuths are measured from the north towards the east.

## Functions

Ranges abbreviate the `summary` and `range_note` fields in `spec/`. Model dates are finite Julian
days within 365250 days of J2000.0 (about years 1000–3000). Event inputs are model dates (UT1 start),
delta T magnitude ≤ 1e6 seconds, latitude in [-π/2, π/2] and longitude magnitude ≤ 2π.
All numeric inputs must be finite. RA means right ascension.

The last column is the largest route O error divided by the fixture tolerance (`tol`), copied from
[`docs/validation-report.json`](docs/validation-report.json). It measures agreement with the stated
model, not accuracy against an ephemeris. Zero means exact agreement on the reported fixtures.

| Function | What it gives | Stated range (short form) | Largest O error / tol |
|---|---|---|---:|
| `julian_day` | Julian day of a proleptic Gregorian date | Years -9999–9999; months 1–12; valid fractional day | 0.000e+00 |
| `calendar_date` | Proleptic Gregorian date from a Julian day | Dates in years -9999–9999 | 0.000e+00 |
| `delta_t` | Delta T (TT − UT1) under the crate rule | Finite year in [-9999, 9999] | 2.842e-04 |
| `tt_from_ut1` | TT from UT1 | Model dates; delta T magnitude ≤ 1e6 s | 0.000e+00 |
| `ut1_from_tt` | UT1 from TT | Model dates; delta T magnitude ≤ 1e6 s | 0.000e+00 |
| `mean_obliquity` | Mean obliquity (IAU 1980) | Model dates | 5.551e-03 |
| `nutation` | Four-term nutation | Model dates | 1.984e-03 |
| `ecliptic_to_equatorial` | Equatorial coordinates from ecliptic coordinates | Latitude and obliquity in [-π/2, π/2]; finite longitude | 7.527e-02 |
| `equatorial_to_horizontal` | Horizontal coordinates from equatorial coordinates | Declination and latitude in [-π/2, π/2]; finite hour angle | 7.542e-02 |
| `greenwich_mean_sidereal_time` | Mean sidereal time (IAU 1982) | Model dates (UT1) | 2.262e-01 |
| `greenwich_apparent_sidereal_time` | Apparent sidereal time | Model dates (UT1 and TT) | 2.256e-01 |
| `angular_separation` | Angle between two directions | Declinations in [-π/2, π/2]; finite right ascensions | 1.597e-01 |
| `sun_position` | True/apparent ecliptic longitude, distance, apparent RA and declination of Sun | Model dates (TT) | 1.308e-01 |
| `moon_position` | Geocentric ecliptic longitude/latitude, distance, parallax, apparent RA and declination of Moon | Model dates (TT) | 9.229e-01 |
| `geocentric_observer` | Observer geocentric position (ρ sin φ′, ρ cos φ′) | Latitude in [-π/2, π/2]; height in [-1e4, 1e5] m | 1.110e-01 |
| `topocentric_equatorial` | Topocentric RA and declination at a known distance | Latitude/declination in [-π/2, π/2]; distance ≥ 1e4 km; finite others | 6.002e-02 |
| `refraction_from_apparent` | Refraction from apparent altitude, scaled by pressure/temperature | Altitude [-2°, π/2]; pressure ≥ 0 hPa; temperature > -273°C | 4.685e-02 |
| `refraction_from_true` | Refraction from true altitude, scaled by pressure/temperature | Altitude [-2°, π/2]; pressure ≥ 0 hPa; temperature > -273°C | 2.296e-02 |
| `rise_transit_set` | First rise, upper transit and set of a supplied body within one day | Event inputs; absent event is None | 4.656e-02 |
| `sun_rise_set` | Sunrise, solar transit and sunset within one day | Event inputs; None in polar day/night | 4.656e-02 |
| `twilight` | Civil, nautical or astronomical dawn and dusk within one day | Event inputs; None in polar day/night | 4.656e-02 |
| `moon_rise_set` | Moonrise, lunar upper transit and moonset within one day | Event inputs; absent event is None | 4.656e-02 |
| `phase_angle` | Lunar phase angle from elongation and two distances | Elongation [0, π]; finite distances > 0 | 4.441e-04 |
| `illuminated_fraction` | Illuminated fraction from phase angle | Phase angle [0, π] | 6.250e-02 |
| `bright_limb_angle` | Position angle of the bright limb | Finite right ascensions; declinations [-π/2, π/2] | 7.336e-02 |
| `moon_illumination` | Lunar elongation, phase angle and illuminated fraction | Model dates (TT) | 2.140e-02 |
| `next_moon_quarter` | Next new Moon, first quarter, full Moon or last quarter | Model dates (TT); allow up to 10 more days within range | 4.657e-02 |

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
