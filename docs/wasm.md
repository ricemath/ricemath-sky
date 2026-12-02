# WebAssembly module and JavaScript wrapper

`wasm/` exposes a plain C ABI over the C library, without wasm-bindgen, wasm-pack or npm.
One instance serves one thread; a Rust panic is a WebAssembly trap.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Crate wasm/: call export for the 26 functions without a callback | done |
| 2 | Host import for rise_transit_set | done |
| 3 | JavaScript wrapper wasm/js/ with types | planned |
| 4 | Gate step: build, types check, fixture replay under Node with equal bits | planned |
| 5 | Document, Node example, README | planned |

## Module ABI

Build with `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-sky-wasm`.
The module imports only `env.rm_sky_host(handle, jd_tt, state) -> i32` and exports linear `memory` and these functions (addresses are u32 byte offsets; zero means address conversion failed):

| Export | Arguments | Result |
|---|---|---|
| `rm_sky_wasm_args` | count: u32 | address of count zeroed f64 inputs |
| `rm_sky_wasm_call` | function: u32 | i32 status |
| `rm_sky_wasm_result_ptr` | none | result address |
| `rm_sky_wasm_result_len` | none | u32 result count |
| `rm_sky_wasm_detail_ptr` | none | last detail address |
| `rm_sky_wasm_function_count` | none | 27 |
| `rm_sky_wasm_function_name` | function: u32 | static NUL-terminated name address, zero above 26 |
| `rm_sky_wasm_kind_name` | code: i32 | static NUL-terminated kind name address |
| `rm_sky_wasm_version` | none | static NUL-terminated version address |

Call `args(count)`, write f64 inputs into memory at its returned address, then call `call(number)` and read the result count, result address and detail address. Recreate memory views after calls that can grow memory; results last until the next call and inputs until the next `args`. Strings are immutable. Every failure clears results. Detail is 208 bytes: code i32 at 0; presence bits u32 at 4; expected, found and index u64 at 8, 16 and 24; expected_value and found_value f64 at 32 and 40; field char[32] at 48; reason char[128] at 80. Text is NUL-terminated; numeric details and success details are zero.
Status kinds are 0 `ok`, 1 `invalid_input`, 2 `no_value`, 3 `no_convergence`, 4 `null_pointer`, 5 `panic`, 6 `unknown_error`. A positioned C error is kind + 256 * (zero-based argument position + 1), otherwise the kind alone. Code 100 is `bad_call`: reserved number 26, unknown number, wrong count or invalid integer conversion; field is empty and reason names the fault. For example, month 13 returns 513 with field `month`.
All inputs and results below are f64, including flags and enum codes. Year and twilight kind must be whole i32 values; month must be a whole u32 value. Angles are radians, times Julian days with the named scale, delta_t seconds, distances km except Sun distance in au, height_m metres, pressure_hpa hPa and temperature_c degrees C. Absent events have NaN times and zero flags. Quarter codes are new=0, first=1, full=2, last=3; twilight codes are civil=0, nautical=1, astronomical=2. Event results E mean rise, transit, set, has_rise, has_transit, has_set, in that order.

| Number | Function | Arguments in order | Results in order |
|---|---|---|---|
| 0 | calendar_date | jd | year, month, day |
| 1 | delta_t | year | delta_t |
| 2 | tt_from_ut1 | jd_ut1, delta_t | jd_tt |
| 3 | ut1_from_tt | jd_tt, delta_t | jd_ut1 |
| 4 | mean_obliquity | jd_tt | obliquity |
| 5 | nutation | jd_tt | longitude, obliquity |
| 6 | ecliptic_to_equatorial | longitude, latitude, obliquity | right_ascension, declination |
| 7 | equatorial_to_horizontal | hour_angle, declination, latitude | azimuth, altitude |
| 8 | greenwich_mean_sidereal_time | jd_ut1 | sidereal_time |
| 9 | greenwich_apparent_sidereal_time | jd_ut1, jd_tt | sidereal_time |
| 10 | angular_separation | ra1, dec1, ra2, dec2 | separation |
| 11 | sun_position | jd_tt | true_longitude, apparent_longitude, distance, right_ascension, declination |
| 12 | moon_position | jd_tt | longitude, latitude, distance, parallax, apparent_longitude, right_ascension, declination |
| 13 | geocentric_observer | latitude, height_m | rho_sin, rho_cos |
| 14 | topocentric_equatorial | right_ascension, declination, distance_km, latitude, height_m, local_sidereal_time | right_ascension, declination |
| 15 | refraction_from_apparent | altitude, pressure_hpa, temperature_c | refraction |
| 16 | refraction_from_true | altitude, pressure_hpa, temperature_c | refraction |
| 17 | phase_angle | elongation, sun_distance_km, moon_distance_km | phase_angle |
| 18 | illuminated_fraction | phase_angle | illuminated_fraction |
| 19 | bright_limb_angle | sun_right_ascension, sun_declination, moon_right_ascension, moon_declination | bright_limb_angle |
| 20 | moon_illumination | jd_tt | elongation, phase_angle, illuminated_fraction |
| 21 | next_moon_quarter | jd_tt | quarter, jd_tt |
| 22 | sun_rise_set | jd_ut1_start, delta_t, latitude, longitude | E |
| 23 | moon_rise_set | jd_ut1_start, delta_t, latitude, longitude | E |
| 24 | twilight | jd_ut1_start, delta_t, latitude, longitude, kind | E |
| 25 | julian_day | year, month, day | jd |
| 26 | rise_transit_set | jd_ut1_start, delta_t, latitude, longitude, handle | E |

The import has WebAssembly type `(param i32 f64 i32) (result i32)`: `handle` is a u32 body-function handle, `jd_tt` is a TT Julian day, and `state` is a byte offset to three writable f64 values. The host calls the JavaScript body function identified by `handle`, writes right ascension, declination and standard altitude in that order (radians), and returns 0. A nonzero return stops the search with code 1281 and detail field `body`. The handle input to number 26 must be a whole number in the u32 range; otherwise the call returns 100 without calling the host.

During the C call, `run` holds no borrow of the instance state. A host body function may call the module again: the nested call changes the result list, and the outer call replaces it with its own results and detail at completion. Each callback uses a separate local state buffer initialized to NaN. Native builds use a thread-local callback set by `set_host_stand_in`; with no stand-in, the callback returns 1.
