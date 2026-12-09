# ricemath-sky

`ricemath-sky` calculates Sun and Moon positions, sunrise, sunset, twilight and lunar phases in Rust.
It is for engineers and scientists.
It uses short solar and truncated lunar series, IAU 1980 obliquity and IAU 1982 sidereal time.
Angles are in radians, and times are Julian days.

- It works with `no_std`.
- It allocates no memory.
- It has no unsafe code.
- It uses `f64`.
- All transcendental math uses `libm`, so results have the same bits on every platform.
- It reads no ephemeris file.

## Install

```sh
cargo add ricemath-sky
```

As an alternative, add this line to the `[dependencies]` table of `Cargo.toml`:

```toml
ricemath-sky = "0.1"
```

For `no_std`, disable the default `std` feature: `ricemath-sky = { version = "0.1", default-features = false }`.

For JavaScript (Node 22 or later, and browsers), install the npm package:

```sh
npm install @ricemath/sky
```

See [docs/wasm.md](docs/wasm.md).

## Example

This example calculates sunrise, solar noon and sunset at Greenwich.
It uses the delta-T estimate of the crate.
The calendar date is a UT1 date, not a UTC date.
The crate does not convert UTC to UT1.

```rust
use ricemath_sky::{delta_t, julian_day, sun_rise_set};
let start = julian_day(2024, 3, 20.0).unwrap();
let latitude = 51.48_f64.to_radians();
let events = sun_rise_set(start, delta_t(2024.0).unwrap(), latitude, 0.0).unwrap();
let sunrise = events.rise.unwrap();
let noon = events.transit.unwrap();
let sunset = events.set.unwrap();
assert!(start <= sunrise && sunrise < noon);
assert!(noon < sunset && sunset <= start + 1.0);
// Each event is a UT1 Julian day; an absent event is None.
```

A test runs this block: `readme_sunrise_block_1` in [`tests/doc_examples.rs`](tests/doc_examples.rs).
An event can be absent at some locations or dates, so handle the `Option` value.

## What you can calculate

Use the [guide index and “Which function do I need?” map](docs/guide/index.md) to choose a calculation.

- [Convert Gregorian dates, Julian days, UT1 and TT](docs/guide/gregorian-date-julian-day-and-time-scales.md): proleptic Gregorian calendar and the Espenak–Meeus delta-T rule.
- [Convert celestial coordinates and calculate sidereal time](docs/guide/celestial-coordinates-and-sidereal-time.md): obliquity, nutation, horizontal coordinates and angular separation.
- [Calculate Sun and Moon positions](docs/guide/sun-and-moon-positions.md): geocentric longitude, latitude, right ascension, declination and distance.
- [Correct topocentric parallax and atmospheric refraction](docs/guide/topocentric-parallax-and-atmospheric-refraction.md): observer position, Bennett and Saemundsson formulas.
- [Calculate sunrise, sunset, twilight and moonrise](docs/guide/sunrise-sunset-twilight-and-moonrise.md): rise, upper transit and set, including a caller-supplied body.
- [Calculate lunar illumination and the next Moon phase](docs/guide/lunar-illumination-and-next-moon-phase.md): elongation, illuminated fraction, bright limb and principal quarters.

## Find a function

The table shows each function that [`src/lib.rs`](src/lib.rs) re-exports at the crate root.
The public modules contain more functions.
All functions in the table return `Result<value, Error>`.
RA means right ascension, and au means astronomical units.
Angles are radians.
Longitudes are positive east.
Azimuth starts at north and increases towards east.
RA, azimuth and sidereal time are in `[0, 2π)`.
Latitude-type outputs are in `[-π/2, π/2]`.
TT is Terrestrial Time.
UT1 is Universal Time, which follows the rotation of the Earth.

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| `angular_separation` | Separation (rad) | Two RA/declination pairs (rad) | Vincenty atan2 form. |
| `ecliptic_to_equatorial` | Equatorial: RA, declination (rad) | Ecliptic longitude, latitude, obliquity (rad) | Vector rotation. |
| `equatorial_to_horizontal` | Horizontal: azimuth, altitude (rad) | Hour angle, declination, geodetic latitude (rad) | Altitude above the horizon. |
| `greenwich_apparent_sidereal_time` | Greenwich apparent sidereal time (rad) | UT1 and TT Julian days (days) | Adds the equation of the equinoxes. |
| `greenwich_mean_sidereal_time` | Greenwich mean sidereal time (rad) | UT1 Julian day (days) | IAU 1982; whole turns split off. |
| `mean_obliquity` | Mean obliquity (rad) | TT Julian day (days) | IAU 1980 polynomial. |
| `nutation` | Nutation: longitude and obliquity corrections (rad) | TT Julian day (days) | Four-term series. |
| `bright_limb_angle` | Bright-limb position angle (rad, north towards east) | Sun and Moon RA/declination (rad) | Wrapped to [0, 2π). |
| `illuminated_fraction` | Illuminated disc fraction (dimensionless, 0 to 1) | Phase angle (rad) | cos² of half angle; 0 is new Moon, 1 is full Moon. |
| `phase_angle` | Lunar phase angle (rad) | Elongation (rad), Sun and Moon distances (km) | Geocentric illumination geometry. |
| `moon_position` | MoonPosition: longitude, latitude, apparent longitude, parallax, RA, declination (rad), distance (km) | TT Julian day (days) | 60 longitude/distance terms and 60 latitude terms; equinox of date. |
| `moon_rise_set` | DayEvents: optional moonrise, transit, moonset (UT1 Julian days) | UT1 start (days), delta T (s), latitude/longitude (rad) | Standard altitude includes lunar parallax; set may precede rise. |
| `geocentric_observer` | ObserverPosition: rho_sin, rho_cos (Earth equatorial radii) | Geodetic latitude (rad), ellipsoid height (m) | Components relative to the equator plane and polar axis. |
| `topocentric_equatorial` | Equatorial: topocentric RA, declination (rad) | RA, declination (rad), distance (km), latitude (rad), height (m), local sidereal time (rad) | Subtracts observer vector from body vector. |
| `moon_illumination` | MoonIllumination: elongation, phase angle (rad), fraction (dimensionless) | TT Julian day (days) | Uses the apparent Sun and Moon positions. |
| `next_moon_quarter` | MoonQuarter: Quarter kind, TT Julian day (days) | TT start (days) | Next new Moon, first quarter, full Moon or last quarter. |
| `refraction_from_apparent` | Refraction correction (rad) | Apparent altitude (rad), pressure (hPa), temperature (°C) | Bennett; subtract from apparent altitude for true altitude. |
| `refraction_from_true` | Refraction correction (rad) | True altitude (rad), pressure (hPa), temperature (°C) | Saemundsson; add to true altitude for apparent altitude. |
| `rise_transit_set` | DayEvents: optional rise, transit, set (UT1 Julian days) | UT1 start (days), delta T (s), latitude/longitude (rad), body callback at TT (days) | Callback returns BodyState: RA, declination, standard altitude (rad). |
| `sun_position` | SunPosition: true/apparent longitude, RA, declination (rad), distance (au) | TT Julian day (days) | Equation of the centre through sin 3M; equinox of date. |
| `sun_rise_set` | DayEvents: optional sunrise, solar noon, sunset (UT1 Julian days) | UT1 start (days), delta T (s), latitude/longitude (rad) | Standard solar altitude −50 arcminutes. |
| `twilight` | DayEvents: optional dawn, solar noon, dusk (UT1 Julian days) | UT1 start (days), delta T (s), latitude/longitude (rad), Twilight kind | Civil −6°, nautical −12°, astronomical −18°. |
| `calendar_date` | CalendarDate: year, month, fractional day (days) | Julian day (days) | Inverse Gregorian conversion. |
| `delta_t` | TT − UT1 (s) | Decimal year (years) | Espenak–Meeus segments and long-term parabola; an estimate. |
| `julian_day` | Gregorian date as Julian day (days) | Year, month, fractional day (days) | Proleptic Gregorian, including year zero. |
| `tt_from_ut1` | TT Julian day (days) | UT1 Julian day (days), delta T (s) | Adds delta T / 86400. |
| `ut1_from_tt` | UT1 Julian day (days) | TT Julian day (days), delta T (s) | Subtracts delta T / 86400. |

## Handle errors and inputs

[`Error`](src/error.rs) is a non-exhaustive enum.
It implements `Display` and `core::error::Error`.
Numeric inputs must be finite.
The checks run in argument order and report the first invalid argument.

- `InvalidInput { name, reason }`: a function rejects a value outside its domain.
- `NoValue { reason }`: `rise_transit_set` rejects a non-finite body state or an out-of-range body declination.
  Its Sun and Moon wrappers pass on that error.
  An error from the body callback passes through unchanged.
- `NoConvergence { reason }`: `next_moon_quarter` cannot bracket a phase crossing within ten days.
  A search that leaves the model date range returns `InvalidInput`.

The input ranges are as follows. See [`spec/`](spec/) for each domain.

- Calendar years are −9999 to 9999, and months are 1 to 12.
  A fractional day must exist in its month.
- Model dates are within 365250 days of J2000.0, approximately years 1000 to 3000.
  `tt_from_ut1` and `ut1_from_tt` only need finite dates.
- For conversion and event functions, the magnitude of delta T is at most 1e6 s.
  `delta_t` accepts decimal years in [−9999, 9999].
- Latitude and declination inputs are in [−π/2, π/2].
  Ecliptic conversion also limits obliquity to this range.
- The magnitude of event longitude is at most 2π.
- Observer height is [−10000, 100000] m.
  Topocentric distance is at least 10000 km.
- Refraction accepts altitude [−2°, 90°], pressure ≥ 0 hPa and temperature > −273°C.
- Illumination geometry needs positive distances, and elongation and phase angle in [0, π].

An absent rise or set is not an error.
The result is `Ok(DayEvents { ... })` with `None` in that field, also for polar day or polar night.
Event functions take 25 hourly samples across one UT1 day and bisect each crossing that they find.
They can miss two crossings within one hour.
The delta-T function of the crate is a fixed estimate.
Give measured delta T to event functions when you have it.

## Number types

The API uses `f64` only.
Convert an `f32` input with `f64::from` before the call.
Near a Julian day of 2.46e6, the resolution of `f32` is only 0.25 day ([design point C1](PLAN.md)).

## Accuracy and validation

The [validation report](docs/validation-report.json) covers the 27 functions in the table above.
It has 3484 fixture rows, with 262 error rows and 140 absent-event rows.
Route O compares with mpmath at 40 digits.
The largest absolute error divided by its row tolerance is 0.9229, and the limit is 1.
Route X supplies 1242 numpy float64 reference rows.
Route S supplies separate generator calculations.
Route P checks properties in Rust tests ([route definitions](PLAN.md)).
The report records no test count for route S or route P.
These checks show agreement with the stated models.
No one measured the accuracy against a real ephemeris.
No one compared the results with an independent astronomy package.

## Other languages

### Python

The repository of this crate also contains a binding over the C library for Python, the package `pyrmathsky` with 27 functions.
Status: partial.
See [docs/python.md](docs/python.md).

### C

The repository of this crate also contains a binding over the C library for C, which also works without `std` and uses `unsafe` only at the C boundary.
Status: complete, not yet published.
See [docs/c-api.md](docs/c-api.md).

### WebAssembly and JavaScript

The repository of this crate also contains a binding over the C library for Node and browsers, with the bits of the native build.
Install it with `npm install @ricemath/sky`.
Status: complete, published on npm.
See [docs/wasm.md](docs/wasm.md).

### Go

The repository of this crate also contains a complete port for Go, the package `sky`, which uses only the standard library.
Status: complete, not yet published.
See [docs/go.md](docs/go.md).

### Perl

The repository of this crate also contains a binding over the C library for Perl, the module `Math::RiceMath::Sky`, which uses FFI::Platypus.
Status: complete, not yet published.
See [docs/perl.md](docs/perl.md).

### Excel (Office add-in)

The repository of this crate also contains a binding over the C library for Excel, with custom functions `SKY.*` over the WebAssembly module.
Status: complete, not yet published.
See [docs/excel.md](docs/excel.md).

### Excel (XLL add-in)

The repository of this crate also contains a binding over the C library for 64-bit Excel for Windows, as a native XLL add-in.
Status: partial.
See [docs/excel-xll.md](docs/excel-xll.md).

### MATLAB and Octave

The repository of this crate also contains a binding over the C library for MATLAB and Octave, with functions in `ricemath.sky`.
Status: complete, not yet published.
See [docs/matlab.md](docs/matlab.md).

## Citations and licence

The [specifications](spec/) record all the citations below as `read: none`.
No one read the mathematical texts.
The coefficients and formulas come from memory, and the module documentation states them.
The locators for these mathematical sources are `missing`.
This page gives no page reference and no equation reference.

- Meeus, J., *Astronomical Algorithms*: practical astronomy series and geometry.
- Lieske et al. (1977), IAU 1980 obliquity; Aoki et al. (1982), IAU 1982 sidereal time.
- Espenak, F. and Meeus, J. (NASA, 2006), delta-T polynomials; Morrison, L. V. and Stephenson, F. R. (2004), long-term parabola.
- Bennett, G. G. (1982), refraction from apparent altitude; Saemundsson, T. (1986), refraction from true altitude.
- mpmath 1.3.0 (BSD-3-Clause) and numpy 2.3.5 (BSD-3-Clause): oracle values only, source not read.
- Python standard library `datetime` (PSF): calendar route S only, source not read.
- Astronomy Engine (MIT): named by the original plan, not installed; no code or test data read or copied.

See [provenance](PROVENANCE.md) for the records of source use.
Licence: **MIT OR Apache-2.0**, as `Cargo.toml` declares.
