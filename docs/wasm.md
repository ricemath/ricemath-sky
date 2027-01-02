# WebAssembly module and JavaScript wrapper

`wasm/` exposes a plain C ABI over the C library, without wasm-bindgen or wasm-pack.
The module build does not use npm.
One instance serves one thread; a Rust panic is a WebAssembly trap.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Crate wasm/: call export for the 26 functions without a callback | done |
| 2 | Host import for rise_transit_set | done |
| 3 | JavaScript wrapper wasm/js/ with types | done |
| 4 | Gate step: build, types check, fixture replay under Node with equal bits | done |
| 5 | Document, Node example, README | done |

## Install from npm

Install the package:

```sh
npm install @ricemath/sky
```

Use Node 22 or later.
The package is an ES module.
See the [npm page](https://www.npmjs.com/package/@ricemath/sky).
To build the module from source, use the next section.

## Build

Add the target once (an owner step; the gate does not install it):

```sh
rustup target add wasm32-unknown-unknown
cargo build --release --target wasm32-unknown-unknown -p ricemath-sky-wasm
```

The module is `target/wasm32-unknown-unknown/release/ricemath_sky_wasm.wasm`.
The build uses no wasm-bindgen, no wasm-pack and no npm.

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

## JavaScript wrapper

`wasm/js/sky.js` is an ES module for Node 22 and browsers, with declarations in `sky.d.ts`.
It exports `load`, `SkyError`, and the frozen constants `KIND`, `QUARTER` (NEW=0,
FIRST_QUARTER=1, FULL=2, LAST_QUARTER=3), and `TWILIGHT` (CIVIL=0, NAUTICAL=1,
ASTRONOMICAL=2). `KIND` names the seven ABI kinds and BAD_CALL=100.
`await load(source)` accepts an ArrayBuffer, typed array (including a Node Buffer), or
WebAssembly.Module. Supply the bytes yourself; the wrapper performs no network access.
The returned object has `version`, raw `exports`, frozen `functionNames`, `call`, and
these 27 members. Dispatch numbers are discovered from the module by name.

| Member | Arguments in order | Result | Unit |
|---|---|---|---|
| calendarDate | jd | { year, month, day } | Gregorian date; fractional day |
| deltaT | year | number | seconds |
| ttFromUt1 | jdUt1, deltaT | number | TT Julian day; deltaT in seconds |
| ut1FromTt | jdTt, deltaT | number | UT1 Julian day; deltaT in seconds |
| meanObliquity | jdTt | number | radians |
| nutation | jdTt | { longitude, obliquity } | radians |
| eclipticToEquatorial | longitude, latitude, obliquity | { rightAscension, declination } | radians |
| equatorialToHorizontal | hourAngle, declination, latitude | { azimuth, altitude } | radians |
| greenwichMeanSiderealTime | jdUt1 | number | radians |
| greenwichApparentSiderealTime | jdUt1, jdTt | number | radians |
| angularSeparation | ra1, dec1, ra2, dec2 | number | radians |
| sunPosition | jdTt | { trueLongitude, apparentLongitude, distance, rightAscension, declination } | radians; distance in au |
| moonPosition | jdTt | { longitude, latitude, distance, parallax, apparentLongitude, rightAscension, declination } | radians; distance in km |
| geocentricObserver | latitude, heightM | { rhoSin, rhoCos } | radians, metres in; equatorial radii out |
| topocentricEquatorial | rightAscension, declination, distanceKm, latitude, heightM, localSiderealTime | { rightAscension, declination } | radians; km; metres |
| refractionFromApparent | altitude, pressureHpa, temperatureC | number | radians; hPa; degrees C |
| refractionFromTrue | altitude, pressureHpa, temperatureC | number | radians; hPa; degrees C |
| phaseAngle | elongation, sunDistanceKm, moonDistanceKm | number | radians; km |
| illuminatedFraction | phaseAngle | number | radians in; fraction out |
| brightLimbAngle | sunRightAscension, sunDeclination, moonRightAscension, moonDeclination | number | radians |
| moonIllumination | jdTt | { elongation, phaseAngle, illuminatedFraction } | radians; fraction |
| nextMoonQuarter | jdTt | { quarter, jdTt } | QUARTER code; TT Julian day |
| sunRiseSet | jdUt1Start, deltaT, latitude, longitude | { rise, transit, set } | UT1 Julian days; seconds; radians |
| moonRiseSet | jdUt1Start, deltaT, latitude, longitude | { rise, transit, set } | UT1 Julian days; seconds; radians |
| twilight | jdUt1Start, deltaT, latitude, longitude, kind | { rise, transit, set } | UT1 Julian days; seconds; radians; TWILIGHT code |
| julianDay | year, month, day | number | Gregorian date in; Julian day out |
| riseTransitSet | jdUt1Start, deltaT, latitude, longitude, body | { rise, transit, set } | UT1 Julian days; seconds; radians |

Absent events are `null`. `call(name, args)` accepts an ABI function name and a number
array in ABI order, returning an independent Float64Array copy in ABI result order.
An unknown name throws code 100 without dispatching a module call.
`riseTransitSet` calls synchronous `body(jdTt)` functions returning numeric
`{ rightAscension, declination, standardAltitude }` in radians. Each invocation owns a
new handle, removed in `finally`. Body functions may call other members, including
`riseTransitSet`; nested calls keep separate handles. A thrown exception or malformed
state produces `SkyError` code 1281 with the exception as `cause`. Numeric domain
validation remains in the module.

`SkyError` exposes `code`, `kind`, `kindName`, `position` (-1 if unpositioned), `field`,
and `reason`. Its message is `kindName (code N)` followed by nonempty detail texts.
For example, an invalid month gives code 513, kindName `invalid_input`, position 1,
and field `month`. Detail strings end at the first NUL byte.

```js
import { load } from './wasm/js/sky.js';
// bytes is an ArrayBuffer or typed array supplied by the application.
const sky = await load(bytes);
console.log(sky.calendarDate(sky.julianDay(2024, 6, 21)));
```

## Measured calls: both calls side by side

Each function that has a measured form takes the same name and the same arguments in the same order.
A plain call and a measured call look like this:

```js
// The plain call: numbers in, the plain result out.
console.log(sky.deltaT(2024.5)); // prints: 74.16796225

// The measured call: the same name, with { value, stdDev } records in place of numbers.
const measured = sky.deltaT({ value: 2024.5, stdDev: 0.1 });
console.log(measured.value, measured.stdDev, measured.gradient); // prints: 74.16796225 0.0596031 [ 0.596031 ]
```

- **Plain calls do not change.** A call with only numbers has the same signature, the same result bits and the same errors as before, and it needs no new argument.
- **Mixed arguments.** Each real input is a number or a `{ value, stdDev }` record. A number is an exact input. Integer inputs such as `year` and `month` of `julianDay` stay numbers.
- **The result** holds `value`, `stdDev` and `gradient`. The gradient lists the slope of the output for each real input, in argument order. A function with named outputs returns one such object for each name, and the keys `warnings` and `unavailable`.
- **Independence.** The inputs are independent by default, so `stdDev` is the square root of the sum of `gradient[i] * stdDev[i]` squared. If your inputs are correlated, compute the variance yourself from the gradient: the sum over `i` and `j` of `g[i] * g[j] * u[i] * u[j] * r[i][j]`, where `u` are the deviations and `r` is your correlation matrix.
- **Limits.** An input within two standard deviations of its range, or of a corner, adds a `near_limit` entry that names the input to `warnings` and calls `console.warn`. An output that has a jump is `null`, with its reason in `unavailable`. If every output is lost, the call throws `SkyError`.
- **Errors.** A negative or non-finite `stdDev` throws `SkyError` with `field` equal to `std_dev`. A RiceMath `Uncertain` object throws `TypeError`, because its correlation would be lost: pass `{ value, stdDev }` records and use the gradient.

```js
// Two correlated inputs: use the gradient with your own correlation.
const r = sky.ttFromUt1({ value: 2460000.5, stdDev: 0.5 }, { value: 69, stdDev: 0.25 });
const g = r.gradient;
const u = [0.5, 0.25];
const rho = [[1, -1], [-1, 1]];
let variance = 0;
for (const i of [0, 1]) for (const j of [0, 1]) variance += g[i] * g[j] * u[i] * u[j] * rho[i][j];
console.log(Math.sqrt(variance) < r.stdDev); // prints: true
```

The module exports `rm_sky_wasm_call_u`, `rm_sky_wasm_u_function_count` and `rm_sky_wasm_u_function_name` for these calls. The inputs are the integer inputs, then the values, then the standard deviations. The result holds, for each output, the value, the standard deviation, the note and the gradient. `wasm/js/measured-table.js` and `wasm/src/uncertain.rs` are made by `python3 -I tools/gen_wasm_measured.py`.

## Batch calls

`sky.batch` has five calls that take arrays and return an array. Each call runs the C batch function once; there is no loop over the scalar call. Export `rm_sky_wasm_batch_call(function, rows)` runs it on the input list, which holds the input arrays end to end, each with `rows` values. `rm_sky_wasm_batch_count` and `rm_sky_wasm_batch_name` give the names.

Each call returns `{ values, error }`. `values` is a `Float64Array` with one result for each input. An element with an invalid input gives NaN and the other elements are still computed. `error` is `null` when every element is valid. Otherwise it is `{ index, error }`: the position of the first invalid element and its `SkyError`. Arrays of different lengths throw a `RangeError`.

| Call | Arrays | Result unit |
|---|---|---|
| `mean_obliquity_batch` | `jdTt` | Radians |
| `greenwich_mean_sidereal_time_batch` | `jdUt1` | Radians |
| `illuminated_fraction_batch` | `phaseAngle` | Fraction |
| `tt_from_ut1_batch` | `jdUt1`, `deltaT` | TT Julian days |
| `ut1_from_tt_batch` | `jdTt`, `deltaT` | UT1 Julian days |

`wasm/tests/batch.mjs` compares each call with the scalar `f64` function bit for bit for lengths 0, 1, 64 and 65, and checks one invalid element.

## Tests and proof of equal bits

`tools/gate.sh` has one step for the module (skipped with a `SKIPPED:` line when `node` or the
target `wasm32-unknown-unknown` is missing). It builds the module, copies it to
`target/wasm/ricemath_sky_wasm.wasm` and runs three files:

- `wasm/tests/check-types.mjs <module>`: compares the export lines of `wasm/js/sky.js` with the module keys,
  the value declarations and the members of `interface Sky` in `wasm/js/sky.d.ts` with the exports and with
  `Object.keys` of the loaded module, and checks `wasm/js/package.json`. It prints
  `types check: <n> exports, <m> declarations, <k> members match`.
- `wasm/examples/fixture_results.rs` (native): calls `call` for every data row of `tests/fixtures/values.tsv`,
  checks the outcome against the `error` column and prints one line per row:
  `R`, function, row id (`values.tsv:<line>`), arguments (16 hex digits of the f64 bits, joined by `,`; for
  `rise_transit_set` the 4 values and the body state), code, results (hex, or `-`), detail field (or `-`).
  The last line is `END <count>`.
- `wasm/tests/replay.mjs <module> < results`: checks the one import `env.rm_sky_host`, replays each R line through
  the export layer under Node, and compares the code, the bits of the results and the detail field. It fails on
  any difference, on a count that is not the END count, or on a function with no R line. Then it checks
  the named members of the wrapper. It prints
  `wasm replay: <n> fixture rows with equal bits, <c> wrapper checks`.

## Use from Node

Read the bytes of the module and pass them to `load`:

```js
import { readFileSync } from 'node:fs';
import { load } from './wasm/js/sky.js';
const sky = await load(readFileSync('target/wasm/ricemath_sky_wasm.wasm'));
console.log(sky.julianDay(2024, 6, 21));
```

## npm package

`wasm/js/` is the npm package `@ricemath/sky`. `wasm/build-npm.sh` builds the module for
`wasm32-unknown-unknown` and copies it to `wasm/js/sky.wasm`, with `LICENSE-MIT`, `LICENSE-APACHE` and
`NOTICE` (these copies are git-ignored). In the package, `load()` with no argument reads `sky.wasm` next to
`sky.js` (Node: `node:fs/promises`; browser: `fetch`); `load(bytes)` works as before.

```js
import { load } from '@ricemath/sky';
const sky = await load();
console.log(sky.julianDay(2024, 6, 21));
```

`wasm/tests/package.mjs` (`node --test`) runs `npm pack` in `wasm/js`, installs the tarball in a temporary
folder, checks the file list against `"files"`, and compares `load()` and `load(bytes)` results with the
recorded fixture results. `.github/workflows/npm.yml` publishes on a tag `npm-v*` with npm trusted
publishing (OIDC, `id-token: write`); it uses no token secret.

## Rules

- One instance is for one thread.
- The one import `env.rm_sky_host` is supplied by the wrapper.
- A body function runs on the calling thread and may call the module again.
- Units: angles in radians; Julian days carry the scale in the name (`jdUt1`, `jdTt`); delta T in seconds; distances in km (au for the Sun); height in metres; pressure in hPa; temperature in degrees C.
- A Rust panic is a `WebAssembly.RuntimeError`.
- `@ricemath/sky` in `wasm/js/package.json` is published only by `.github/workflows/npm.yml`.
- A browser example page is not made yet.

## Example

The program is `wasm/js/example.mjs`. It prints the lines of `capi/examples/example.c`.
The gate runs it with the module it built and compares the output with the block below:

```sh
node wasm/js/example.mjs target/wasm/ricemath_sky_wasm.wasm
```

<!-- expected output of wasm/js/example.mjs -->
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

`local_solar_eclipse_u`: not exported; this Rust uncertainty form requires a separate wasm binding task.
