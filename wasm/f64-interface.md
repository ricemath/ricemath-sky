# Numeric WebAssembly interface audit

Rust/C expose 49 numeric functions plus the host callback; the approved Excel
series is absent, so Excel aliases cannot be verified. Arguments/results are f64;
annotated integers convert exactly or return 100. Wrong counts/indices return 100.
Core/C units, validation order and details are preserved; failures clear results.
Indices 0–26 retain the [existing ABI](../docs/wasm.md); additions follow below.
Flags use 0/1. Lunar eclipse kinds: penumbral=0, partial=1, total=2;
solar: partial=0, annular=1, total=2. Absent daily events retain NaN/zero flags.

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

`equatorial_to_ecliptic` takes right_ascension, declination, obliquity in both
Rust and C and returns longitude, latitude. Each validates nonfinite right ascension,
then declination, then obliquity. The binding calls the C implementation unchanged.

Validation: `src/lib.rs` covers all calls, error details, integer boundaries, legacy
numbers and generated inverse-frame inputs. `tests/replay.mjs` checks oracle rows
and 46 native/WebAssembly comparisons from `examples/fixture_results.rs --appended`.
The default fixture stream stays compatible; replay respects `CARGO_TARGET_DIR`.
The packaged JavaScript wrapper exposes these 49 non-callback functions under
`sky.f64`, with numeric snake_case fields and the same error semantics. The
original 27 camelCase members, including the host callback, remain available.
Excel files and their gate steps belong to the separate Excel task.

The existing gate entry point `wasm/tests/check-types.mjs` also runs
`tests/f64-wrapper.mjs` and `tests/f64-fixtures.mjs`. These check all 49 runtime
and TypeScript argument/return contracts and replay every numeric row in the
existing generated oracle tables through `sky.f64`: 9,510 rows, including 386
errors and 120 absent events. Route O and X checks use each table's tolerance
and periodic-angle rules. Repeated field rows share a call to keep event
searches within the one-minute acceptance-test limit, which the test checks.
`tests/replay.mjs` compares the packaged numeric results bit for bit with the
native Rust stream as well as the raw ABI, including positioned error codes,
fields and cleared results after failure.

Run the checks through `nice -n 10 tools/gate.sh`; it builds and packages the
artifact before the Node checks. No reference values are handwritten or changed.
