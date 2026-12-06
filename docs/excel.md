# Excel add-in (Office.js custom functions)

`excel/` gives the functions to Excel as custom functions in the namespace `SKY`.
The add-in runs the WebAssembly module of `wasm/` in a shared runtime page; no Excel is needed to test it.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Add-in layout, engine and error mapping | done |
| 2 | Custom functions of the time, coordinate and Moon-phase modules | done |
| 3 | Custom functions of the Moon, Sun, event and eclipse modules | done |
| 4 | `functions.json` from the JSDoc, manifest, shared runtime page, add-in build | done |
| 5 | This document, a checked Node example, README line | done |

Nothing is published: no AppSource entry and no npm package.
The XLL chain (a native add-in for desktop Excel) follows in a later row.

## Functions

Every function has the Excel name `SKY.<ID>`, the id in upper case.
All arguments and results are double precision numbers (`number`); a cell with text or a date is not converted.
Angles are radians, Julian days carry the scale in the argument name (`jd_tt`, `jd_ut1`), delta T is in seconds, distances are in km, heights in metres, pressure in hPa and temperature in degrees C.
A function that returns several values returns one row; enter it in Excel as a dynamic array (spill) or pick a cell with `INDEX`.
An absent rise, transit or set is `NaN` with its flag `0`.
The Rust function of an id is the id in lower case; the Excel function calls the matching member of the wasm wrapper.

The function `rise_transit_set` takes a body function as a callback. A cell cannot hold a function, so it has no Excel form.
The other callback uses of the wrapper (`riseTransitSet` with a body function) are also left out; use `SUN_RISE_SET`, `MOON_RISE_SET` and `TWILIGHT` instead.

| Excel name | Arguments (units, range) | Result | Rust function |
|---|---|---|---|
| `SKY.MEAN_OBLIQUITY` | jd_tt (TT Julian day, within 365250 days of 2451545) | obliquity, radians | `mean_obliquity` |
| `SKY.NUTATION` | jd_tt | row: longitude, obliquity (radians) | `nutation` |
| `SKY.ECLIPTIC_TO_EQUATORIAL` | longitude, latitude, obliquity (radians; latitude and obliquity in [-pi/2, pi/2]) | row: right_ascension, declination | `ecliptic_to_equatorial` |
| `SKY.EQUATORIAL_TO_ECLIPTIC` | right_ascension, declination, obliquity (radians) | row: longitude, latitude | `equatorial_to_ecliptic` |
| `SKY.EQUATORIAL_TO_HORIZONTAL` | hour_angle, declination, latitude (radians) | row: azimuth, altitude | `equatorial_to_horizontal` |
| `SKY.HORIZONTAL_TO_EQUATORIAL` | azimuth, altitude, latitude (radians) | row: hour_angle, declination | `horizontal_to_equatorial` |
| `SKY.PARALLACTIC_ANGLE` | hour_angle, declination, latitude (radians) | angle, radians | `parallactic_angle` |
| `SKY.GREENWICH_MEAN_SIDEREAL_TIME` | jd_ut1 (UT1 Julian day, within 365250 days of 2451545) | radians in [0, 2 pi) | `greenwich_mean_sidereal_time` |
| `SKY.GREENWICH_APPARENT_SIDEREAL_TIME` | jd_ut1, jd_tt | radians in [0, 2 pi) | `greenwich_apparent_sidereal_time` |
| `SKY.ANGULAR_SEPARATION` | ra1, dec1, ra2, dec2 (radians; declinations in [-pi/2, pi/2]) | radians in [0, pi] | `angular_separation` |
| `SKY.PRECESS_EQUATORIAL` | right_ascension, declination (radians), jd_tt_from, jd_tt_to (TT Julian days) | row: right_ascension, declination | `precess_equatorial` |
| `SKY.EQUATORIAL_TO_GALACTIC` | right_ascension, declination (radians) | row: longitude, latitude | `equatorial_to_galactic` |
| `SKY.GALACTIC_TO_EQUATORIAL` | longitude, latitude (radians) | row: right_ascension, declination | `galactic_to_equatorial` |
| `SKY.PHASE_ANGLE` | elongation (radians, [0, pi]), sun_distance_km, moon_distance_km (km, positive) | radians | `phase_angle` |
| `SKY.ILLUMINATED_FRACTION` | phase_angle (radians, [0, pi]) | fraction in [0, 1] | `illuminated_fraction` |
| `SKY.BRIGHT_LIMB_ANGLE` | sun_right_ascension, sun_declination, moon_right_ascension, moon_declination (radians) | radians | `bright_limb_angle` |
| `SKY.GEOCENTRIC_OBSERVER` | latitude (radians), height_m (metres) | row: rho_sin, rho_cos (Earth equatorial radii) | `geocentric_observer` |
| `SKY.TOPOCENTRIC_EQUATORIAL` | right_ascension, declination (radians), distance_km (km, positive), latitude (radians), height_m (metres), local_sidereal_time (radians) | row: right_ascension, declination | `topocentric_equatorial` |
| `SKY.REFRACTION_FROM_APPARENT` | altitude (radians), pressure_hpa (hPa, positive), temperature_c (degrees C) | radians | `refraction_from_apparent` |
| `SKY.REFRACTION_FROM_TRUE` | altitude (radians), pressure_hpa (hPa, positive), temperature_c (degrees C) | radians | `refraction_from_true` |
| `SKY.JULIAN_DAY` | year (whole, [-9999, 9999]), month (whole, [1, 12]), day (with fraction) | Julian day | `julian_day` |
| `SKY.CALENDAR_DATE` | jd (Julian day) | row: year, month, day (with fraction) | `calendar_date` |
| `SKY.DELTA_T` | year (decimal year) | seconds | `delta_t` |
| `SKY.TT_FROM_UT1` | jd_ut1, delta_t (seconds) | TT Julian day | `tt_from_ut1` |
| `SKY.UT1_FROM_TT` | jd_tt, delta_t (seconds) | UT1 Julian day | `ut1_from_tt` |
| `SKY.DAY_OF_WEEK` | jd (Julian day) | Sunday = 0 to Saturday = 6 | `day_of_week` |
| `SKY.DAY_OF_YEAR` | year (whole), month (whole, [1, 12]), day (whole, [1, 31]) | ordinal day in [1, 366] | `day_of_year` |
| `SKY.GREGORIAN_EASTER` | year (whole, [-9999, 9999]) | row: month, day | `gregorian_easter` |
| `SKY.JD_FROM_UNIX` | seconds (Unix time) | Julian day | `jd_from_unix` |
| `SKY.UNIX_FROM_JD` | jd (Julian day) | Unix time, seconds | `unix_from_jd` |
| `SKY.MOON_POSITION` | jd_tt | row: longitude, latitude, distance (km), parallax, apparent_longitude, right_ascension, declination | `moon_position` |
| `SKY.MOON_TOPOCENTRIC` | jd_ut1, delta_t (seconds), latitude, longitude (radians, east positive), height_m (metres) | row: right_ascension, declination | `moon_topocentric` |
| `SKY.MOON_HORIZONTAL` | jd_ut1, delta_t, latitude, longitude, height_m | row: azimuth, altitude | `moon_horizontal` |
| `SKY.MOON_RISE_SET` | jd_ut1_start (UT1 Julian day of the day start), delta_t, latitude, longitude | row: rise, transit, set (UT1 Julian days), has_rise, has_transit, has_set (1 or 0) | `moon_rise_set` |
| `SKY.SUN_POSITION` | jd_tt | row: true_longitude, apparent_longitude, distance (km), right_ascension, declination | `sun_position` |
| `SKY.EQUATION_OF_TIME` | jd_tt | radians | `equation_of_time` |
| `SKY.SUN_HOUR_ANGLE` | jd_ut1, delta_t, longitude (radians, east positive) | radians | `sun_hour_angle` |
| `SKY.SUN_HORIZONTAL` | jd_ut1, delta_t, latitude, longitude | row: azimuth, altitude | `sun_horizontal` |
| `SKY.MOON_ILLUMINATION` | jd_tt | row: elongation, phase_angle (radians), illuminated_fraction | `moon_illumination` |
| `SKY.NEXT_MOON_QUARTER` | jd_tt | row: quarter (0 new, 1 first, 2 full, 3 last), jd_tt | `next_moon_quarter` |
| `SKY.NEXT_MOON_APSIS` | jd_tt | row: perigee (1 or 0), jd_tt, distance (km) | `next_moon_apsis` |
| `SKY.NEXT_MOON_NODE` | jd_tt | row: ascending (1 or 0), jd_tt | `next_moon_node` |
| `SKY.LUNAR_SHADOW_RADII` | jd_tt | row: umbra, penumbra (radians) | `lunar_shadow_radii` |
| `SKY.NEXT_LUNAR_ECLIPSE` | jd_tt | row: kind, jd_tt, separation (radians), umbral_magnitude, penumbral_magnitude | `next_lunar_eclipse` |
| `SKY.NEXT_SOLAR_ECLIPSE` | jd_tt | row: kind, jd_tt, axis_distance | `next_solar_eclipse` |
| `SKY.SUN_RISE_SET` | jd_ut1_start, delta_t, latitude, longitude | row: rise, transit, set, has_rise, has_transit, has_set | `sun_rise_set` |
| `SKY.TWILIGHT` | jd_ut1_start, delta_t, latitude, longitude, kind (0 civil, 1 nautical, 2 astronomical) | row: rise, transit, set, has_rise, has_transit, has_set | `twilight` |
| `SKY.NEXT_SOLAR_LONGITUDE` | jd_tt, longitude (radians) | TT Julian day | `next_solar_longitude` |
| `SKY.EQUINOX_SOLSTICE` | year (whole), k (0 March equinox, 1 June solstice, 2 September equinox, 3 December solstice) | TT Julian day | `equinox_solstice` |

## Errors

The engine reports a failure as a `SkyError` with a kind. The add-in maps it to an Excel error:

| Kind of the engine | Excel error |
|---|---|
| `invalid_input` | `#NUM!` |
| `no_value` | `#NUM!` |
| any other kind (for example `bad_call` or `no_convergence`) | `#VALUE!` |

The message of the engine (kind, code, argument field and reason) is the hover text of the error cell.
For example, month 13 gives `#NUM!` with the text `invalid_input (code 513)` and the field `month`.
An error that is not a `SkyError` is not mapped and is a programming fault.

## How it works

- The shared runtime page `excel/src/functions.html` loads `register.ts`, which waits for `Office.onReady`, fetches the wasm module, loads it with the wrapper `wasm/js/sky.js` and associates every id with its function.
- The functions of `excel/src/functions.ts` are plain TypeScript. Each calls a member of the wrapper through `call`, which maps errors. Their JSDoc (`@customfunction`, `@param`, `@returns`) is the only source of `excel/generated/functions.json`.
- `node excel/tools/addin.mjs functions-json --check` fails when the file differs from the JSDoc. The manifest `excel/manifest.xml` holds the namespace `SKY` and placeholder URLs.
- The numbers come from the Rust functions through the C ABI of the wasm module, with the bits of the native build. One instance serves one thread; a Rust panic is a WebAssembly trap.

## Build and sideload

These are owner steps. The gate does not run them, and nothing here is published.

1. Build the add-in files: `node excel/tools/addin.mjs build target/excel/dist` (the gate runs this step too).
2. Serve `target/excel/dist` over HTTPS on `localhost:3000`, with a certificate that Excel trusts.
3. In Excel choose Insert > Add-ins > Upload My Add-in and select the manifest of the output folder.
4. Type a formula such as `=SKY.JULIAN_DAY(2024, 6, 21)`.

The URLs in the manifest are placeholders. The online check `office-addin-manifest validate` is an owner check; the gate only runs the local `check-manifest`.

## Lint and tests

The gate has these Excel steps (each is skipped with a `SKIPPED:` line when its tool is missing):

- `functions-json --check`: `functions.json` equals the JSDoc.
- `tsc --strict --noEmit` for `excel/` and for `excel/tests/*.test.ts`.
- `eslint` (typescript-eslint, strict and stylistic type-checked) on `excel/src` and `excel/tests`, and `prettier --check excel`.
- `check-manifest`.
- `node --experimental-strip-types --test excel/tests/*.test.ts` with the module of `RICEMATH_SKY_WASM`. No Excel is needed.
- `build target/excel/dist`.

The lint tools live outside the repository. Install them once with this host tool prefix:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
```

An exception for one line needs the rule names and a reason, on the line before it:

```ts
// eslint-disable-next-line <rule>[, <rule>] -- <reason>
```

The gate fails on any `eslint-disable` that has another form.

## Example

The program is `excel/examples/example.ts`. It prints a sheet as an Excel user sees it: five formulas with values of 12 significant digits and two error cells.
The test `excel/tests/docs.test.ts` runs it with the module of `RICEMATH_SKY_WASM` and compares the output with the block below, line by line:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/ricemath_sky_wasm.wasm
```

<!-- expected output of excel/examples/example.ts -->
```text
cell | formula | shown
A1 | =SKY.JULIAN_DAY(2024, 6, 21) | 2460482.5
A2 | =SKY.DELTA_T(2024.5) | 74.16796225
A3 | =SKY.MEAN_OBLIQUITY(2460482.5) | 0.409037266757
A4 | =SKY.GREGORIAN_EASTER(2024) | 3 | 31
A5 | =SKY.MOON_ILLUMINATION(2460482.5) | 2.9005680022 | 0.240422577304 | 0.985618720197
A6 | =SKY.JULIAN_DAY(2024, 13, 1) | #NUM!: invalid_input (code 513): month: must be in 1 ..= 12
A7 | engine call of an unknown name | #VALUE!: bad_call (code 100): unknown function
```

The source:

```ts
// Prints a small sheet as an Excel user sees it: formulas, values and two error cells.
// Run: node --experimental-strip-types excel/examples/example.ts <module.wasm>
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/sky.js";
import { call, engine, setEngine } from "../src/engine.ts";
import * as sky from "../src/functions.ts";

const path = process.argv[2];
if (!path) throw new Error("usage: example.ts <module.wasm>");
setEngine(await load(await readFile(path)));

const digits = (value: number): string => String(Number(value.toPrecision(12)));
const shown = (value: number | number[][]): string =>
  typeof value === "number" ? digits(value) : (value[0] ?? []).map(digits).join(" | ");

const jd = 2460482.5;
const badCall = (): number => call(() => engine().call("unknown_name", []))[0] ?? 0;
const cells: [string, () => number | number[][]][] = [
  ["=SKY.JULIAN_DAY(2024, 6, 21)", () => sky.julian_day(2024, 6, 21)],
  ["=SKY.DELTA_T(2024.5)", () => sky.delta_t(2024.5)],
  ["=SKY.MEAN_OBLIQUITY(2460482.5)", () => sky.mean_obliquity(jd)],
  ["=SKY.GREGORIAN_EASTER(2024)", () => sky.gregorian_easter(2024)],
  ["=SKY.MOON_ILLUMINATION(2460482.5)", () => sky.moon_illumination(jd)],
  ["=SKY.JULIAN_DAY(2024, 13, 1)", () => sky.julian_day(2024, 13, 1)],
  // An engine call with an unknown function name is a bad call: Excel shows #VALUE!.
  ["engine call of an unknown name", badCall],
];

console.log("cell | formula | shown");
cells.forEach(([formula, run], index) => {
  let text: string;
  try {
    text = shown(run());
  } catch (error: unknown) {
    text = error instanceof Error ? error.message : String(error);
  }
  console.log(`A${String(index + 1)} | ${formula} | ${text}`);
});
```
