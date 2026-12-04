# C API

`capi/` is a thin, stateless C layer over the Rust crate. It has no formulas of
its own: each numerical result has the bits of the Rust result. The core allocates
nothing and forbids unsafe code; the C library uses unsafe code at the boundary.
The library is not published.

## Build and link

From the repository root, build the static and shared host libraries:

```sh
cargo build --release -p ricemath-sky-capi
```

For Linux, include `ricemath_sky.h` in `prog.c` and link the static library:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_sky_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link and run with the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_sky_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

With the Rust target installed, build a microcontroller static library without `std`:

```sh
cargo rustc --release -p ricemath-sky-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

This library holds a panic handler; firmware must link only one Rust static library.
The archive is in `target/thumbv7em-none-eabihf/release/`.
The C99 header `capi/include/ricemath_sky.h` is generated from the boundary by
`python3 -I tools/gen_capi.py`; the gate checks that it is current.

## Names, types and units

Functions are named `rm_sky_<function>`. Arguments follow the Rust function's
order, then `out`, then `detail`. The generic event function also takes `ctx`
after `body`. All real inputs and outputs are `double` (`f64`), as in the crate.
The three helpers `rm_sky_error_kind`, `rm_sky_error_kind_name` and `rm_sky_version`
have no `out` or `detail` argument.

Angles are radians; right ascension, azimuth and sidereal time are in `[0, 2*pi)`.
Latitude-type coordinates are in `[-pi/2, pi/2]`. Times are Julian days in the
scale named by the argument: TT or UT1, not UTC. Delta T means TT minus UT1 in
seconds. See the [Rust input rules](../README.md#handle-errors-and-inputs) for domains
and the stated model's limits. All structs have C layout; fields below are in order.

| Struct | Fields and units |
|---|---|
| `rm_sky_equatorial` | `right_ascension`, `declination`: rad |
| `rm_sky_horizontal` | `azimuth`, `altitude`: rad |
| `rm_sky_nutation_values` | `longitude`, `obliquity`: rad |
| `rm_sky_calendar_date_values` | `year`: int32 astronomical year (year 0 exists); `month`: uint32, 1–12; `day`: fractional day of month, days |
| `rm_sky_sun_position_values` | `true_longitude`, `apparent_longitude`: rad; `distance`: au; `right_ascension`, `declination`: rad |
| `rm_sky_moon_position_values` | `longitude`, `latitude`: rad; `distance`: km; `parallax`, `apparent_longitude`, `right_ascension`, `declination`: rad |
| `rm_sky_observer_position` | `rho_sin`, `rho_cos`: equatorial radii (distance from equator plane and polar axis) |
| `rm_sky_moon_illumination_values` | `elongation`, `phase_angle`: rad; `illuminated_fraction`: dimensionless |
| `rm_sky_moon_quarter` | `quarter`: int32 code below (dimensionless; -1 for an unknown quarter); `jd_tt`: TT days |
| `rm_sky_body_state` | `right_ascension`, `declination`, `standard_altitude`: rad |
| `rm_sky_day_events` | `rise`, `transit`, `set`: UT1 days; `has_rise`, `has_transit`, `has_set`: int32 flags, 0 or 1 |
| `rm_sky_error_detail` | Status, presence bits, optional numbers and text; layout below |

An absent event has `has_* = 0` and its time is NaN. A present event has flag 1.
An absent rise or set is a successful call, including polar day and night.
Transit is upper transit. Searches use hourly samples over one UT1 day; two
crossings within an hour can be missed.

| Rust enum | C constant | Code | Meaning |
|---|---|---|---|
| Quarter | `RM_SKY_QUARTER_NEW` | 0 | New Moon |
| Quarter | `RM_SKY_QUARTER_FIRST_QUARTER` | 1 | First quarter |
| Quarter | `RM_SKY_QUARTER_FULL` | 2 | Full Moon |
| Quarter | `RM_SKY_QUARTER_LAST_QUARTER` | 3 | Last quarter |
| Twilight | `RM_SKY_TWILIGHT_CIVIL` | 0 | Sun at -6 degrees |
| Twilight | `RM_SKY_TWILIGHT_NAUTICAL` | 1 | Sun at -12 degrees |
| Twilight | `RM_SKY_TWILIGHT_ASTRONOMICAL` | 2 | Sun at -18 degrees |

## The 50 functions

All names in this table have prefix `rm_sky_`. Arguments list inputs only;
append a pointer to the result as `out` and an optional error detail pointer.
Unless specified otherwise, numerical inputs are doubles, angles are radians,
`jd_tt` is TT days, `jd_ut1` and `jd_ut1_start` are UT1 days, and `delta_t` is seconds.
Result struct fields use the units in the preceding table.

| Module | Function | Inputs in order | Result through `out` |
|---|---|---|---|
| time | `julian_day` | `year` (int32), `month` (uint32), `day` (fractional days) | double, Julian days |
| time | `calendar_date` | `jd` (Julian days) | `rm_sky_calendar_date_values` |
| time | `delta_t` | `year` (decimal years) | double, seconds |
| time | `tt_from_ut1` | `jd_ut1`, `delta_t` | double, TT days |
| time | `ut1_from_tt` | `jd_tt`, `delta_t` | double, UT1 days |
| time | `day_of_week` | `jd` (Julian days) | uint32, Sunday = 0 through Saturday = 6 |
| time | `day_of_year` | `year` (int32), `month`, `day` (uint32) | uint32, ordinal day 1 through 366 |
| time | `gregorian_easter` | `year` (int32, 1583 through 9999) | separate uint32 `month` and `day` pointers |
| time | `jd_from_unix` | `seconds` (Unix, excluding leap seconds) | double, Julian days |
| time | `unix_from_jd` | `jd` (Unix calendar scale) | double, Unix seconds |
| moon | `moon_topocentric` | `jd_ut1`, `delta_t`, `latitude`, `longitude`, `height_m` (m) | `rm_sky_equatorial`, rad |
| moon | `moon_horizontal` | `jd_ut1`, `delta_t`, `latitude`, `longitude`, `height_m` (m) | `rm_sky_horizontal`, rad, no refraction |
| sun | `equation_of_time` | `jd_tt` | double, rad, apparent minus mean solar time |
| sun | `sun_hour_angle` | `jd_ut1`, `delta_t`, `longitude` | double, rad westward in [0, 2 pi) |
| frames | `mean_obliquity` | `jd_tt` | double, rad |
| frames | `nutation` | `jd_tt` | `rm_sky_nutation_values` |
| frames | `ecliptic_to_equatorial` | `longitude`, `latitude`, `obliquity` | `rm_sky_equatorial` |
| frames | `equatorial_to_horizontal` | `hour_angle`, `declination`, `latitude` | `rm_sky_horizontal` |
| frames | `greenwich_mean_sidereal_time` | `jd_ut1` | double, rad |
| frames | `greenwich_apparent_sidereal_time` | `jd_ut1`, `jd_tt` | double, rad |
| frames | `angular_separation` | `ra1`, `dec1`, `ra2`, `dec2` | double, rad |
| sun | `sun_position` | `jd_tt` | `rm_sky_sun_position_values` |
| moon | `moon_position` | `jd_tt` | `rm_sky_moon_position_values` |
| parallax | `geocentric_observer` | `latitude`, `height_m` (m) | `rm_sky_observer_position` |
| parallax | `topocentric_equatorial` | `right_ascension`, `declination`, `distance_km` (km), `latitude`, `height_m` (m), `local_sidereal_time` | `rm_sky_equatorial` |
| refraction | `refraction_from_apparent` | `altitude`, `pressure_hpa` (hPa), `temperature_c` (degrees C) | double, correction in rad |
| refraction | `refraction_from_true` | `altitude`, `pressure_hpa` (hPa), `temperature_c` (degrees C) | double, correction in rad |
| illumination | `phase_angle` | `elongation`, `sun_distance_km` (km), `moon_distance_km` (km) | double, rad |
| illumination | `illuminated_fraction` | `phase_angle` | double, dimensionless |
| illumination | `bright_limb_angle` | `sun_right_ascension`, `sun_declination`, `moon_right_ascension`, `moon_declination` | double, rad |
| riseset | `rise_transit_set` | `jd_ut1_start`, `delta_t`, `latitude`, `longitude`, `body` (`rm_sky_body_fn`), `ctx` (`void *`) | `rm_sky_day_events` |
| sun_events | `sun_rise_set` | `jd_ut1_start`, `delta_t`, `latitude`, `longitude` | `rm_sky_day_events` |
| sun_events | `twilight` | `jd_ut1_start`, `delta_t`, `latitude`, `longitude`, `kind` (int32 code) | `rm_sky_day_events` |
| moon_events | `moon_rise_set` | `jd_ut1_start`, `delta_t`, `latitude`, `longitude` | `rm_sky_day_events` |
| phases | `moon_illumination` | `jd_tt` | `rm_sky_moon_illumination_values` |
| phases | `next_moon_quarter` | `jd_tt` | `rm_sky_moon_quarter` |
| sun | `sun_horizontal` | `jd_ut1`, `delta_t`, `latitude`, `longitude` | `rm_sky_horizontal`, rad, no refraction |
| phases | `next_moon_apsis` | `jd_tt` | `rm_sky_moon_apsis`: int32 `perigee` flag (0/1), TT `jd_tt`, `distance` in km |
| phases | `next_moon_node` | `jd_tt` | `rm_sky_moon_node`: int32 `ascending` flag (0/1), TT `jd_tt` |
| phases | `lunar_shadow_radii` | `jd_tt` | separate double `umbra`, `penumbra` pointers, rad |
| phases | `next_lunar_eclipse` | `jd_tt` | `rm_sky_lunar_eclipse`: int32 `kind` (0 penumbral, 1 partial, 2 total), TT `jd_tt`, `separation` in rad, `umbral_magnitude`, `penumbral_magnitude` in lunar diameters |
| phases | `next_solar_eclipse` | `jd_tt` | `rm_sky_solar_eclipse`: int32 `kind` (0 partial, 1 annular, 2 total), TT `jd_tt`, `axis_distance` in Earth equatorial radii |
| sun_events | `next_solar_longitude` | `jd_tt`, `longitude` | double, TT days |
| sun_events | `equinox_solstice` | `year` (int32), `k` (uint32: 0 March, 1 June, 2 September, 3 December) | double, TT days |

| sun | `sun_horizontal` | `jd_ut1`, `delta_t`, `latitude`, `longitude` | `rm_sky_horizontal` |
| phases | `next_moon_apsis` | `jd_tt` | `rm_sky_moon_apsis`: `perigee` int32 1 or 0, `jd_tt`, `distance` km |
| phases | `next_moon_node` | `jd_tt` | `rm_sky_moon_node`: `ascending` int32 1 or 0, `jd_tt` |
| phases | `lunar_shadow_radii` | `jd_tt` | `rm_sky_shadow_radii`: `umbra`, `penumbra` rad |
| phases | `next_lunar_eclipse` | `jd_tt` | `rm_sky_lunar_eclipse`: `kind` (`RM_SKY_LUNAR_ECLIPSE_*`, -1 unknown), `jd_tt`, `separation`, `umbral_magnitude`, `penumbral_magnitude` |
| phases | `next_solar_eclipse` | `jd_tt` | `rm_sky_solar_eclipse`: `kind` (`RM_SKY_SOLAR_ECLIPSE_*`, -1 unknown), `jd_tt`, `axis_distance` |
| sun_events | `next_solar_longitude` | `jd_tt`, `longitude` | double, TT days |
| sun_events | `equinox_solstice` | `year`, `k` (0 to 3) | double, TT days |

`rm_sky_month_day` has `month` and `day`, both uint32. Lunar kinds: 0 penumbral,
1 partial, 2 total. Solar kinds: 0 partial, 1 annular, 2 total.

For `rm_sky_rise_transit_set`, supply a callback of type:

```c
int32_t body(void *ctx, double jd_tt, rm_sky_body_state *out);
```

`rm_sky_body_fn` is a pointer to such a function. It runs on the calling thread,
receives `ctx` unchanged (null is allowed), writes a complete body state and returns
0 on success. Any nonzero return stops the search with code 1281 (invalid input at
C argument position 4, `body`). The callback must not unwind across the C boundary
or retain the temporary `out` pointer. Its context must remain valid for the call.

## Status and error details

Every fallible function returns int32 status: 0 (`RM_SKY_OK`) on success, otherwise
`kind + 256 * (position + 1)` when a C argument is identified. Positions are
zero-based, including `out`; a code with no position is the kind alone.
For example, month 13 gives 513: kind 1 at position 1.
For a positioned error, `code / 256 - 1` gives the position; do not use it for
unpositioned errors. `rm_sky_error_kind(code)` returns `code & 255`.

| Kind | Constant | `rm_sky_error_kind_name(code)` |
|---|---|---|
| 1 | `RM_SKY_INVALID_INPUT` | `invalid_input` |
| 2 | `RM_SKY_NO_VALUE` | `no_value` |
| 3 | `RM_SKY_NO_CONVERGENCE` | `no_convergence` |
| 4 | `RM_SKY_NULL_POINTER` | `null_pointer` |
| 5 | `RM_SKY_PANIC` | `panic` |
| 6 | `RM_SKY_UNKNOWN_ERROR` | `unknown_error` |

The name helper returns `ok` for 0 and `unknown` for an unrecognized kind.
`rm_sky_version(void)` returns the crate version string. Both string helpers return
static, zero-terminated text: do not modify or free it.

`detail` is caller-owned, null is allowed, and the library writes the whole struct
once per call. On success every byte is zero. On failure `code` is the returned
status, `field` is the core input name, and `reason` is the core reason or a fixed
C layer text (for example, `the pointer is null`). The status identifies the C
argument; `field` can name an input internal to the core. Strings are UTF-8,
zero-terminated and truncated at a character boundary to fit their arrays.

`rm_sky_error_detail` has size 208 bytes on every target:

| Field | Type / unit | Byte offset |
|---|---|---|
| `code` | int32 status | 0 |
| `set` | uint32 presence bit mask | 4 |
| `expected` | uint64 optional integer | 8 |
| `found` | uint64 optional integer | 16 |
| `index` | uint64 optional index | 24 |
| `expected_value` | double optional value | 32 |
| `found_value` | double optional value | 40 |
| `field` | char[32] core input name | 48 |
| `reason` | char[128] explanation | 80 |

Presence bits are `RM_SKY_DETAIL_EXPECTED` (1), `RM_SKY_DETAIL_FOUND` (2),
`RM_SKY_DETAIL_INDEX` (4), `RM_SKY_DETAIL_EXPECTED_VALUE` (8), and
`RM_SKY_DETAIL_FOUND_VALUE` (16). This library gives no numeric error values:
`set` is always 0 and all optional numeric fields are zero.

## Outputs, pointers, panics and threads

The library checks null pointers, converts inputs, calls the core, writes `out`
only on success, writes `detail`, then returns the status. On failure, `out`
is unchanged. A null `out` or body callback gives kind 4 with its C argument
position; a null `detail` is never an error. Other non-null pointers must be
valid, aligned and writable for their types; the library cannot validate them.
`detail` must not overlap any other argument; overlap is not checked.

Each call in progress needs its own detail struct. There is no stored error state;
calls can run concurrently on any thread. Callers synchronize shared outputs and
callback contexts. With `std`, an unwinding internal Rust panic is caught and
returns kind 5. Abort panics cannot be caught. Without `std`, there is no unwind
catch; the microcontroller panic handler loops. Callbacks must never unwind.

## Example

The complete C99 program is [capi/examples/example.c](../capi/examples/example.c).
It computes midsummer events at Greenwich and prints an invalid month's detail.
The gate compiles it with both static and shared libraries and compares each run
with the following output, captured from the program:

<!-- expected output of capi/examples/example.c -->
```text
julian_day 2460482.500000000
delta_t 74.167962250
tt_from_ut1 2460482.500858426
sun_position 1.5732137487582 0.409079942063666 1.01624172756435
sun_rise 2460482.654742879
sun_transit 2460483.001340760
sun_set 2460483.347923171
twilight_rise none
twilight_transit 2460483.001340760
twilight_set none
next_moon_quarter 2 2460483.548077075
error 513 1 invalid_input 1 month
```
