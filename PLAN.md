# PLAN: ricemath-sky

Status 2026-12-01: all rows of release 0.1 are done; release 0.1.0 is ready for the owner to publish.
Nothing is published; `publish = false` remains set. The row keys below use their tails (the service
adds the project prefix `SKY-`). Plan source: the owner's `ricemathplan` directory
(domains/astro-astronomy-astrodynamics.md row ASTRO-1; 04, 10, 14, 29).

## Scope of release 0.1

Practical astronomy for `f64`, small on purpose (seed brief of 2026-12-01: time scales, Sun and Moon
positions, rise/set/twilight, Moon phases):

- Time: Julian day of a proleptic Gregorian date and back; delta T (`TT - UT1`) by a fixed rule that the
  crate states; UT1 and TT.
- Frames: mean obliquity (IAU 1980), a four-term nutation, ecliptic to equatorial and equatorial to
  horizontal coordinates, mean and apparent sidereal time (IAU 1982), the angle between two directions.
- The Sun: a short series (equation of the centre to `sin 3M`), about 0.01 degree.
- The Moon: a truncated lunar series (60 terms in longitude and distance, 60 in latitude, plus the
  additive terms), about 10 arcseconds; horizontal parallax; apparent right ascension and declination.
- The observer: geocentric position on the ellipsoid, topocentric parallax; atmospheric refraction.
- Events: one search for the rise, upper transit and set of any body within one day; sunrise and sunset,
  civil, nautical and astronomical twilight; moonrise and moonset.
- The Moon's phase: elongation, phase angle, illuminated fraction, the position angle of the bright
  limb; the time of the next new Moon, first quarter, full Moon or last quarter.

Owner rules: licence `MIT OR Apache-2.0`, copyright holder Kevin J. Rice; all transcendental math through
`libm`; `no_std` with the default feature `std`; no allocation; no unsafe code (`#![forbid(unsafe_code)]`);
`publish = false` until the owner publishes; dependency `libm` only, no dev-dependency, no other ricemath
crate; lint standard v1 from day one.

Adjustments to the plan row and the seed brief (2026-12-01; the owner may want to change these):

1. **f64 only, no `Float` trait.** A Julian day near 2.46e6 needs about 40 bits for a resolution of 1 ms;
   in `f32` it resolves 0.25 day. An `f32` API would give wrong times, so the crate has none.
2. **Not a port of Astronomy Engine.** The plan row says "port of Astronomy Engine with its test data".
   Astronomy Engine is not installed on the machines and nothing may be downloaded, so the crate uses the
   classical short series (written in the seed session, stated in the stub docs) instead of VSOP87 and
   the full ELP. A later release can add a comparison with Astronomy Engine values when the owner
   installs it (route X), or replace the series.
3. **Delta T rule.** Polynomial segments for 1900 to 2050, a linear blend to 2150, and the long-term
   parabola `-20 + 32 u^2` elsewhere (design point C5). Every event function takes delta T as an input,
   so a caller can give a measured value.
4. **Proleptic Gregorian calendar for every date** (no switch to the Julian calendar before 1582).
5. **Events are defined by hourly samples** over one day (design point C8): two crossings within one
   hour (a grazing body at a high latitude) are not found. This keeps the result exactly defined.
6. Model date range: ten Julian centuries around J2000.0 (years 1000 to 3000) for every model function;
   the calendar functions take the years -9999 to 9999.

Added to the scope above by later rows, and present in the tree (the specs in `spec/` are all
`status: implemented`): calendar helpers, inverse frame transforms, precession and galactic coordinates,
local Sun and Moon places, lunar and solar eclipses, lunar apsides and nodes, equinoxes and solstices.
Bindings present: the C library (`capi/`), WebAssembly (`wasm/`), Go (`go/`), Perl (`perl/`),
MATLAB/Octave (`matlab/`), Excel (`excel/`, `excel-xll/`) and Python (`python/`).

Later, not in 0.1: planets (VSOP87), planetary transits, constellation lookup, a higher-accuracy solar
series, the full lunar theory, topocentric events with refraction models of the caller, a comparison with
Astronomy Engine or another independent package, the platform matrix (owner decision 2026-11-28).

## Design points

| # | Point |
|---|---|
| C1 | `f64` only (adjustment 1). All transcendental math through `libm`; `crate::math::deg_to_rad` (`fmod(x, 360)` first) and `wrap_tau`. |
| C2 | Units: angles in radians (right ascension, azimuth, sidereal time in `[0, 2 pi)`; latitude-type values in `[-pi/2, pi/2]`); times as Julian days with the scale in the name (`jd_tt`, `jd_ut1`, `jd_ut1_start`); delta T in seconds; distances in km (Moon, observer) or au (Sun). East longitude positive, azimuth from the north towards the east. Constants in `src/constants.rs` (J2000, the century, the radius 6378.14 km and flattening 1/298.257 of the parallax formulas, the au, the standard altitude -50 arcmin). |
| C3 | `Error` (one `#[non_exhaustive]` enum, `Display`, `core::error::Error`): `InvalidInput { name, reason }`, `NoValue { reason }`, `NoConvergence { reason }`. Inputs are checked first, in the order of the arguments; the name is the argument name. Helpers: `crate::error::{invalid, check_finite, check_latitude, check_jd, check_delta_t}`. Model dates: finite and within 365250 days of J2000.0. A search with a body function that gives a non-finite state gives `NoValue`. An event that does not happen is `Ok` with `None`. |
| C4 | Free functions with unique names, so the crate root can re-export all of them. Result structs (`Equatorial`, `Horizontal`, `Nutation`, `CalendarDate` in the seed; `SunPosition`, `MoonPosition`, `ObserverPosition`, `BodyState`, `DayEvents`, `Twilight`, `MoonIllumination`, `Quarter`, `MoonQuarter` in their rows) have public fields. |
| C5 | The delta-T rule (`src/time.rs`): segments 1900-1920, 1920-1941, 1941-1961, 1961-1986, 1986-2005, 2005-2050 (polynomials, Horner), 2050-2150 `-20 + 32 u^2 - 0.5628 (2150 - y)`, else `-20 + 32 u^2`, `u = (y - 1820) / 100`. Joins continuous to 0.06 s after 1900; a step of 3.27 s at 1900. |
| C6 | Integer calendar arithmetic with floor division (`div_euclid`); the float-to-integer step is a bisection on the integers (`floor_to_i32`), so no lossy cast is needed (lint standard v1 has no exception in the seed). |
| C7 | Stable forms: every latitude-type output is `atan2(z, hypot(x, y))` of a unit vector (not `asin`); the sidereal time splits `360 d` into whole turns; the angular separation uses the `atan2` (Vincenty) form; the illuminated fraction is `cos(i/2)^2` (not `(1 + cos i) / 2`); the topocentric place is a vector difference in the hour-angle frame (no quadrant fault for a near body). `tests/replay_guard.rs` shows the textbook forms failing the seed bounds (asin declination, unsplit sidereal time). |
| C8 | Events (`src/riseset.rs`): 25 hourly samples over `[start, start + 1]` UT1; rise at the first `g < 0 <= g'`, set at the first `g >= 0 > g'`, transit at the first hour angle step from negative to non-negative (not across `pi`); bisection to a bracket of `2^-30` day; the result is the bracket middle. `g` = altitude (from `equatorial_to_horizontal`, apparent sidereal time) minus the standard altitude of the body. Sun: -50 arcmin; twilight -6, -12, -18 degrees; Moon: `0.7275 parallax - 0.5667 degree`. |
| C9 | Accuracy: each fixture row holds an absolute bound `tol` (`|y - o| <= tol`, reduced modulo `2 pi` for angles in `[0, 2 pi)`). Rules: Julian days `4 eps |JD|`; calendar day `2 eps max(|jd|, 1)`; year, month, quarter exact; delta T `1e-12 max(|dT|, 100)` s; frame angles `1e-14` rad, plus `8 eps / cos(latitude-type output)` for a right ascension or azimuth (its condition near a pole), plus the rounding of `0.9856 d` for the sidereal time; Sun `1e-11` rad and `2e-13` au (a float64 mirror of the stated method meets a quarter of it); Moon `2e-10` rad (longitudes, right ascension), `1e-10` rad (latitude, declination), `1e-6` km, `1e-14` rad (parallax); observer `1e-15`; refraction `1e-17 + 64 eps R`; phase angle `1e-12` rad; fraction `16 eps k`; events `1e-8 + 1e-11 / |g'|` day; quarters `1e-8` day; illumination `3e-10` rad and `2e-10`. The bounds of the stub functions were set from the analysis of the stated methods (not measured on Rust code: no code exists yet), except the Sun (float64 mirror). |
| C10 | Fixtures: one file `tests/fixtures/values.tsv` (3484 rows, 27 functions), columns `function variant a1 .. a7 error o o_dec tol period x`. A result struct is replayed field by field (`variant` = field name; twilight `kind/field`). Grids: dates over the whole model range and its two ends; 9 places from the equator to 78 N and 78 S (polar day and night); 18 Moon dates (days without a moonrise); poles, zenith-near altitudes, tiny and near-pi separations; input error rows for every argument. |
| C11 | One public module per row (`sun`, `moon`, `parallax`, `refraction`, `riseset`, `illumination`, `sun_events`, `moon_events`, `phases`), declared in the seed. A stub holds only its doc (row, signatures, types, method). Only the seed functions are re-exported at the crate root now; the report row adds the others, so no function row edits `src/lib.rs`. `tests/common/mod.rs` keeps every helper live by its own test, so a test file needs no lint exception. |

## Sources and validation routes

No source text was read in the seed session, and nothing was downloaded. The series, the coefficients
and the expressions were written in the seed session from the classical literature of practical
astronomy (Meeus, Astronomical Algorithms; the IAU 1980 and 1982 expressions; Bennett and Saemundsson;
the delta-T polynomials of Espenak and Meeus), all cited `read: none` with no locator. The lunar tables
were checked in the seed session against a worked example of the textbook that the session remembered:
the three sums agreed to the last printed unit (a strong check of 180 coefficients; the example is not in
the repository). No code of Astronomy Engine or another astronomy library was read or copied
(`PROVENANCE.md`).

| Route | What | Where |
|---|---|---|
| O | The stated model of each function in mpmath at 40 digits; for an event, the same hourly samples and an Illinois root solve in mpmath | `tools/oracle/formulas.py`, the `o` column |
| S | An independent mpmath calculation: Python `datetime` ordinals (calendar), Horner order (delta T), rotation matrices (coordinates), the chord form (separation), the Kepler equation of the same mean orbit (Sun, 1e-6 rad and 5e-8 au), the same lunar terms in reverse order (1e-25) and a second, smaller lunar series (0.5 degree, 0.3 degree, 1500 km), the ellipse by the prime vertical radius and the equatorial vector difference (parallax), the inverse pair of the refraction formulas (0.1 arcmin), the vector geometry of the phase angle and the limb, a secant solve from another start for every event and quarter (1e-15 day). The generator stops when O and S differ by more than these bounds | the generator only |
| X | numpy float64 of the textbook forms (asin, tan and acos forms, the unsplit sidereal time, `(1 + cos i) / 2`, the refraction forms), a float64 mirror of the solar method, and for a fixed object the closed-form hour angle with Newton steps: a coarse check (an `x` farther than 1e-6 from `o` is dropped) | the `x` column |
| P | Properties in the test files: round trips, leap years, the delta-T joins, inverse rotations, the meridian altitude, the sidereal day, the symmetry of the separation, and per row the properties of its spec | `tests/` |

There is no independent astronomy package route: astropy, skyfield, ephem and Astronomy Engine are not
installed on the machines (checked 2026-12-01, also in the oracle venv).

Hard cases in the fixtures: latitudes at `pi/2` (the asin forms fail; a right ascension near a pole has a
bound from its condition); dates ten centuries from J2000.0 (the unsplit sidereal time fails); a
separation of 1e-10 and of `pi - 1e-9`; an illuminated fraction near 1e-13; the year 0, negative years,
Feb 29 of 1900 (error), 2000 and 0; the delta-T joins; polar day and night, twilight that never ends,
days without a moonrise; a body at 10000 km (parallax quadrant); refraction at -2 degrees and at the
zenith (clipped to 0).

## Fixture rule for the rows

The rows of 0.1 may NOT change a fixture, the generator, `tests/common/` or `tools/`. The bounds of the
stub functions come from the stated methods, not from the code of the row. If a row cannot meet a bound
with the method of its stub doc, the author does not change the fixture and writes in the commit message:
the function, the fixture rows (variant, arguments), the largest error in units of the row's `tol`, and
the method used. The owner then decides on a new generator run.

## Rows

| Row (key tail) | Content | Depends on |
|---|---|---|
| seed | Shared API, `time`, `frames`, oracle, fixtures, stubs, specs, lint, gate | - |
| SUN-POSITION | `sun`: `sun_position` | - |
| MOON-POSITION | `moon`: `moon_position` | - |
| TOPOCENTRIC-PARALLAX | `parallax`: 2 functions | - |
| REFRACTION | `refraction`: 2 functions | - |
| RISE-TRANSIT-SET-SEARCH | `riseset`: `rise_transit_set`, `BodyState`, `DayEvents` | - |
| ILLUMINATION-GEOMETRY | `illumination`: 3 functions | - |
| SUN-RISE-SET-TWILIGHT | `sun_events`: `sun_rise_set`, `twilight` | Sun, search rows |
| MOON-RISE-SET | `moon_events`: `moon_rise_set` | Moon, search rows |
| MOON-PHASES | `phases`: `moon_illumination`, `next_moon_quarter` | Sun, Moon, illumination rows |
| ROOT-RE-EXPORTS-AND-VALIDATION-REPORT | Root re-exports, `examples/validation_report.rs`, `docs/validation-report.json`, gate step | all rows above |
| RELEASE-0-1-DRY-RUN | README table, CHANGELOG, PLAN status, version 0.1.0, `docs/release-checklist-0.1.md` (the owner publishes) | report row |
| C-LIBRARY-1 to -7 | C library `capi/`: C functions for all 27 functions, error details, generated header, C test, fixture replay through C, thread test, docs/c-api.md | RELEASE-0-1-DRY-RUN |
| WASM-1 to -5 | WebAssembly module `wasm/` with a plain C ABI and one host import, JavaScript wrapper `wasm/js/` with `.d.ts`, types check, fixture replay under Node with equal bits, docs/wasm.md | C-LIBRARY-1 to -7 |

Each function row edits only its own module file and spec file and creates its own test file, so the six
rows without a dependency run in parallel without a shared file.

## Not measured or not done in the seed

- The accuracy of the models against a real ephemeris is stated from the literature, not measured (no
  ephemeris and no independent package on the machines).
- The bounds of the stub functions are not yet met by crate code; the seed tests prove that the oracle
  values meet them (`tests/replay_guard.rs`) and that wrong values fail.
- `tools/lint/ruff-baseline.toml` lists 36 (file, code) pairs of the Python tools (long lines, docstring
  mood, complexity of the generator); the Rust baseline `tools/lint/baseline.txt` is empty.
- The MSRV (1.85) is declared and kept by clippy's `incompatible_msrv` lint; no 1.85 toolchain build.
- No CI workflow file: adding one is an owner step. Speed is not measured.
