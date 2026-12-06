# Numeric WebAssembly interface audit

Rust/C expose 49 numeric functions plus the existing host callback. The approved
Excel series is absent from this checkout; Excel aliases cannot be verified here.
All dispatch arguments and results are f64. The table annotates exact integer
conversions: fractional, nonfinite or overflowing values return 100 (`bad_call`).
Other validation follows the C/core input order, units and error detail unchanged.
Failures clear results; unknown indices and wrong argument counts return 100.
Indices 0–26 keep the [existing ABI](../docs/wasm.md); additions use 27–49 below.
Flags are 0/1; quarter, twilight and season codes retain core enum order.
Lunar eclipse kinds: penumbral=0, partial=1, total=2; solar: partial=0, annular=1,
total=2. Missing daily events retain NaN times and zero presence flags.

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

Validation: `src/lib.rs` tests cover all calls, complete core error details, integer
boundaries, legacy numbers and generated inverse-frame inputs. `tests/replay.mjs`
checks oracle rows and 46 supplemental native/WebAssembly success/error comparisons.
`examples/fixture_results.rs --appended` emits supplemental results; its default
27-function stream stays compatible with other bindings. The replay respects
`CARGO_TARGET_DIR`. Named JavaScript/Excel wrapper additions are outside this change.
