# ricemath-sky

<!-- factory-progress:start -->
## Factory progress

Updated: 2026-12-07 17:48:43 UTC
Development branch: `dev-002`
Commits main..dev-002: 9
Commits to the 500 close: 491

| Done | Ready | Blocked | In work |
| ---: | ---: | ---: | ---: |
| 121 | 0 | 1 | 2 |

Last 10 merged tasks:
- None recorded.

In work now:
- `SKY-SVERIF-4-RECHECK-2`
- `SKY-SVERIF-FIX-R2-4-DOCUMENTATION`

Last cycle close: dev-001 → dev-002 at 2026-12-07 04:54:08 UTC
<!-- factory-progress:end -->

Compute Sun and Moon positions, sunrise, sunset and lunar phases in Rust for engineers and scientists, using short solar and truncated lunar series, IAU 1980 obliquity and IAU 1982 sidereal time, with angles in radians and times in Julian days.

## What you can compute

Use the [guide index and “Which function do I need?” map](docs/guide/index.md) to choose a calculation.

- [Convert Gregorian dates, Julian days, UT1 and TT](docs/guide/gregorian-date-julian-day-and-time-scales.md): proleptic Gregorian calendar and the Espenak–Meeus delta-T rule.
- [Convert celestial coordinates and compute sidereal time](docs/guide/celestial-coordinates-and-sidereal-time.md): obliquity, nutation, horizontal coordinates and angular separation.
- [Compute Sun and Moon positions](docs/guide/sun-and-moon-positions.md): geocentric longitude, latitude, right ascension, declination and distance.
- [Correct topocentric parallax and atmospheric refraction](docs/guide/topocentric-parallax-and-atmospheric-refraction.md): observer position, Bennett and Saemundsson formulas.
- [Compute sunrise, sunset, twilight and moonrise](docs/guide/sunrise-sunset-twilight-and-moonrise.md): rise, upper transit and set, including a caller-supplied body.
- [Compute lunar illumination and the next Moon phase](docs/guide/lunar-illumination-and-next-moon-phase.md): elongation, illuminated fraction, bright limb and principal quarters.

## Install and compute sunrise

Version 0.1.0 is ready for the owner to publish; it is not on crates.io yet and keeps `publish = false`.
For a local checkout at `../ricemath-sky-rust`, add this dependency to your application's `Cargo.toml`:

```toml
[dependencies]
ricemath-sky = { path = "../ricemath-sky-rust" }
```

Compute sunrise, solar noon and sunset at Greenwich, using the crate's delta-T estimate.
The calendar date here denotes UT1, not UTC; no UTC-to-UT1 conversion is provided.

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

This block runs in [`tests/doc_examples.rs`](tests/doc_examples.rs) as `readme_sunrise_block_1`.
Use `Option` handling for locations or dates where an event can be absent.

## Find a function

Every public function re-exported by [`src/lib.rs`](src/lib.rs) appears below.
All return `Result<value, Error>`. RA means right ascension; au means astronomical units.
Angles are radians, longitudes are positive east, and azimuth is measured from north towards east.
RA, azimuth and sidereal time lie in `[0, 2π)`; latitude-type outputs lie in `[-π/2, π/2]`.
TT is Terrestrial Time; UT1 is Universal Time based on Earth's rotation.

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

[`Error`](src/error.rs) is a non-exhaustive enum implementing `Display` and `core::error::Error`.
Numeric inputs must be finite. Checks run in argument order and report the first invalid argument.

- `InvalidInput { name, reason }`: any function rejects values outside its domain. Calendar years are −9999 to 9999, months 1 to 12, and fractional days must exist in that month. Model dates are within 365250 days of J2000.0, approximately years 1000 to 3000. `tt_from_ut1` and `ut1_from_tt` only require finite dates. Delta T has magnitude at most 1e6 s for conversion and event functions; `delta_t` accepts decimal years in [−9999, 9999].
- Latitude and declination inputs are in [−π/2, π/2]; ecliptic conversion also bounds obliquity there. Event longitude has magnitude at most 2π. Observer height is [−10000, 100000] m; topocentric distance is at least 10000 km. Refraction accepts altitude [−2°, 90°], pressure ≥ 0 hPa and temperature > −273°C. Illumination geometry requires positive distances and elongation/phase angle in [0, π]. See [`spec/`](spec/) for each domain.
- `NoValue { reason }`: `rise_transit_set` rejects a non-finite body state or out-of-range body declination; its Sun and Moon wrappers propagate that error. Errors returned by the body callback propagate unchanged.
- `NoConvergence { reason }`: `next_moon_quarter` cannot bracket a phase crossing within ten days. Searches that leave the model date range return `InvalidInput`.

An absent rise or set is `Ok(DayEvents { ... })` with the corresponding field `None`, including polar day or night.
Events use 25 hourly samples across one UT1 day and bisect detected crossings. Two crossings within one hour can be missed.
Supply measured delta T to event functions when available; the crate's delta-T function is a fixed estimate.

The API uses `f64` only. Convert `f32` inputs with `f64::from` before calling it.
Near a Julian day of 2.46e6, `f32` resolves only 0.25 day ([design point C1](PLAN.md)).
The crate allocates nothing and forbids unsafe code. All transcendental math uses `libm`.
For `no_std`, disable the default `std` feature:

```toml
[dependencies]
ricemath-sky = { path = "../ricemath-sky-rust", default-features = false }
```

## Accuracy and validation

The [validation report](docs/validation-report.json) covers 27 functions and 3484 fixture rows: 262 error rows and 140 absent-event rows.
Route O compares against mpmath at 40 digits; the largest absolute error divided by its row tolerance is 0.9229, within the bound of 1.
Route X supplies 1242 numpy float64 reference rows; route S supplies separate generator calculations, and route P checks properties in Rust tests ([route definitions](PLAN.md)).
These checks establish agreement with the stated models; accuracy against a real ephemeris has not been measured, and no independent astronomy package was compared.
No route S or P test count is recorded in the report.

## C library

The C library `capi/` gives every function to C with the bits of the Rust result, also without `std`.
It uses `unsafe` only at the C boundary; the Rust crate has no unsafe code.
It is not published; see [docs/c-api.md](docs/c-api.md) for building, linking and calling it.

A pure Go port of every function is in `go/` (package `sky`, standard library only); see [docs/go.md](docs/go.md).
The Perl binding `Math::RiceMath::Sky` uses FFI::Platypus and the C library; see [docs/perl.md](docs/perl.md).

## JavaScript and WebAssembly

The module `wasm/` and the JavaScript wrapper `wasm/js/` give the functions to Node and browsers with the bits of the native build.
The wrapper is not published.
See [docs/wasm.md](docs/wasm.md) for building the module and calling it.

## Python

The package `pyrmathsky` in `python/` (on PyPI as `pyrmathsky`, platform wheels) binds the C library with ctypes (standard library only).
It exposes all 27 functions, replayed bit for bit against the fixtures. It is not published.
See [docs/python.md](docs/python.md) for setup, the API and a checked example.

- MATLAB/Octave functions in `ricemath.sky`: see [docs/matlab.md](docs/matlab.md).
- [Excel add-in](docs/excel.md): custom functions `SKY.*` over the WebAssembly module (not published).
- [Excel XLL](docs/excel-xll.md)
## Citations and licence

The [specifications](spec/) record all citations below as `read: none`.
The mathematical texts were not read for the seed; coefficients and formulas were written from memory and stated in the module docs.
Locators for these mathematical sources are recorded as `missing`; no page or equation reference is asserted here.

- Meeus, J., *Astronomical Algorithms*: practical astronomy series and geometry.
- Lieske et al. (1977), IAU 1980 obliquity; Aoki et al. (1982), IAU 1982 sidereal time.
- Espenak, F. and Meeus, J. (NASA, 2006), delta-T polynomials; Morrison, L. V. and Stephenson, F. R. (2004), long-term parabola.
- Bennett, G. G. (1982), refraction from apparent altitude; Saemundsson, T. (1986), refraction from true altitude.
- mpmath 1.3.0 (BSD-3-Clause) and numpy 2.3.5 (BSD-3-Clause): oracle values only, source not read.
- Python standard library `datetime` (PSF): calendar route S only, source not read.
- Astronomy Engine (MIT): named by the original plan, not installed; no code or test data read or copied.

See [provenance](PROVENANCE.md) for source-use records and the [release checklist](docs/release-checklist-0.1.md) for publication status.
Licence: **MIT OR Apache-2.0**, as declared in `Cargo.toml`.
Development cycle dev-002 starts from main commit b4b1a201bbff645e516a6944d184b40cd92cecd7.
