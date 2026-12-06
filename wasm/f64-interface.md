# Numeric WebAssembly interface audit

The checkout contains 50 public astronomical functions: 49 numeric functions and
`rise_transit_set`, which requires the existing host callback. No separate approved
Excel series or wrapper contract is present in this checkout. This audit uses the
Rust module signatures and C interfaces as the available contract; approval-specific
Excel aliases or conventions cannot be independently verified here.

All arguments and flattened result elements cross the dispatch interface as `f64`.
Integer annotations below identify exact conversions before C calls. Fractional,
nonfinite and overflowing integer arguments return `100` (`bad_call`), as in the
existing calendar and twilight bindings. Other inputs preserve the C/core validation
order. Core failures return the C code and complete error detail; every failed call
clears the result vector. Invalid dispatch numbers and argument counts return `100`.
Angles remain radians; Julian days, time scales and distance units remain those of
the Rust interfaces. No rounding to `f32` is introduced.
Boolean flags use 0/1; lunar quarters use 0 new, 1 first, 2 full, 3 last.
Lunar eclipse kinds use 0 penumbral, 1 partial, 2 total; solar eclipse kinds use
0 partial, 1 annular, 2 total. Twilight uses 0 civil, 1 nautical, 2 astronomical;
season k uses 0 March, 1 June, 2 September, 3 December. Absent daily events retain
NaN values with zero presence flags. Core invalid-input codes are 1 plus 256 times
the one-based argument position; no-value and no-convergence codes remain 2 and 3.

Indices 0–26 retain their names, argument order, result order and callback behavior.
New functions occupy indices 27–49. The existing generic JavaScript `call` can use
all names; adding named JavaScript/Excel wrapper methods is outside this change.

Legacy argument and result orders are in [the existing ABI table](../docs/wasm.md).
The appended functions are audited below.

| Index | Function | Arguments in order (unannotated: f64) | Result fields in order (all f64) |
|---|---|---|---|
| 27 | `equatorial_to_ecliptic` | `right_ascension, declination, obliquity` | `longitude, latitude` |
| 28 | `horizontal_to_equatorial` | `azimuth, altitude, latitude` | `hour_angle, declination` |
| 29 | `parallactic_angle` | `hour_angle, declination, latitude` | `value` |
| 30 | `precess_equatorial` | `right_ascension, declination, jd_tt_from, jd_tt_to` | `right_ascension, declination` |
| 31 | `equatorial_to_galactic` | `right_ascension, declination` | `longitude, latitude` |
| 32 | `galactic_to_equatorial` | `longitude, latitude` | `right_ascension, declination` |
| 33 | `day_of_week` | `jd` | `weekday (Sunday = 0)` |
| 34 | `jd_from_unix` | `seconds` | `value` |
| 35 | `unix_from_jd` | `jd` | `value` |
| 36 | `equation_of_time` | `jd_tt` | `value` |
| 37 | `sun_hour_angle` | `jd_ut1, delta_t, longitude` | `value` |
| 38 | `sun_horizontal` | `jd_ut1, delta_t, latitude, longitude` | `azimuth, altitude` |
| 39 | `moon_topocentric` | `jd_ut1, delta_t, latitude, longitude, height_m` | `right_ascension, declination` |
| 40 | `moon_horizontal` | `jd_ut1, delta_t, latitude, longitude, height_m` | `azimuth, altitude` |
| 41 | `next_moon_apsis` | `jd_tt` | `perigee, jd_tt, distance` |
| 42 | `next_moon_node` | `jd_tt` | `ascending, jd_tt` |
| 43 | `next_lunar_eclipse` | `jd_tt` | `kind, jd_tt, separation, umbral_magnitude, penumbral_magnitude` |
| 44 | `next_solar_eclipse` | `jd_tt` | `kind, jd_tt, axis_distance` |
| 45 | `next_solar_longitude` | `jd_tt, longitude` | `value` |
| 46 | `day_of_year` | `year: i32, month: u32, day: u32` | `value` |
| 47 | `gregorian_easter` | `year: i32` | `month, day` |
| 48 | `equinox_solstice` | `year: i32, k: u32` | `value` |
| 49 | `lunar_shadow_radii` | `jd_tt` | `umbra, penumbra` |

`equatorial_to_ecliptic` parity: Rust accepts `(right_ascension, declination,
obliquity)` as `f64` and returns `Ecliptic { longitude, latitude }`. The C function
uses the same argument order and `RmSkyEcliptic` field order. Both reject a nonfinite
right ascension first, then invalid declination, then invalid obliquity. The binding
calls that C function unchanged. Tests compare complete error details with the core
error mapping and replay the existing generated inverse-frame input rows.

Validation is in the unit tests in `src/lib.rs` (contract, parity, integer boundaries,
frame errors, stable legacy numbers), the existing unit tests (all legacy calls and
host callbacks), and `examples/fixture_results.rs` plus `tests/replay.mjs`
(existing oracle inputs and 46 supplemental native/WebAssembly success/error comparisons).
The native example preserves its default 27-function fixture stream for other
bindings. Node requests the supplemental stream with `--appended` from that same
compiled example, respecting `CARGO_TARGET_DIR`, and verifies both stream counts.
