# @ricemath/sky

This package calculates positions of the Sun and the Moon, time scales, coordinate frames, rise, transit, set, twilight and Moon phases.
Every number comes from the packaged .wasm file (`sky.wasm`).
The JavaScript wrapper calculates nothing itself.

## Install

```sh
npm install @ricemath/sky
```

Use Node 22 or later, or a browser.
The package is an ES module only.
Use `import`, not `require`.

## Example (Node)

Save this program as `example.mjs`.
Run it with `node example.mjs`.

```js
import { load } from '@ricemath/sky';

const sky = await load();
const jd = sky.julianDay(2024, 6, 21);
console.log(jd); // prints: 2460482.5
console.log(sky.deltaT(2024.5).toFixed(3)); // prints: 74.168
console.log(sky.sunPosition(jd).distance.toFixed(6)); // prints: 1.016242
```

## Example (browser)

With no argument, `load()` fetches `sky.wasm` from the same folder as `sky.js`.
Keep the two files together.

```js
import { load } from '@ricemath/sky';

const sky = await load();
console.log(sky.julianDay(2024, 6, 21));
```

A bundler can move the `.wasm` file.
In that case, give `load` the bytes or a compiled `WebAssembly.Module`.
Set `wasmUrl` to the address that your bundler gives to `sky.wasm`.

```js
import { load } from '@ricemath/sky';

const response = await fetch(wasmUrl);
const sky = await load(await response.arrayBuffer());

// As an alternative, compile the module first.
const compiled = await WebAssembly.compileStreaming(fetch(wasmUrl));
const sky2 = await load(compiled);
```

## Functions

The package exports these names.

| Export | Use |
|---|---|
| `load` | Loads the module and returns a `Sky` object. |
| `SkyError` | The error class of the module. |
| `KIND` | The status kind codes. |
| `QUARTER` | The Moon quarter codes. |
| `TWILIGHT` | The twilight codes: `CIVIL`, `NAUTICAL`, `ASTRONOMICAL`. |

The `Sky` object has these members.

| Member | Use |
|---|---|
| `julianDay` | Converts a Gregorian date to a Julian day. |
| `calendarDate` | Converts a Julian day to a Gregorian date. |
| `deltaT` | Estimates delta T for a decimal year. |
| `ttFromUt1` | Converts a UT1 Julian day to TT. |
| `ut1FromTt` | Converts a TT Julian day to UT1. |
| `meanObliquity` | Gives the mean obliquity of the ecliptic. |
| `nutation` | Gives the nutation in longitude and obliquity. |
| `eclipticToEquatorial` | Converts ecliptic coordinates to equatorial coordinates. |
| `equatorialToHorizontal` | Converts an hour angle and a declination to azimuth and altitude. |
| `greenwichMeanSiderealTime` | Gives Greenwich mean sidereal time. |
| `greenwichApparentSiderealTime` | Gives Greenwich apparent sidereal time. |
| `angularSeparation` | Gives the angle between two positions. |
| `sunPosition` | Gives the position of the Sun. |
| `moonPosition` | Gives the position of the Moon. |
| `geocentricObserver` | Gives the geocentric components of an observer. |
| `topocentricEquatorial` | Corrects equatorial coordinates for the observer position. |
| `refractionFromApparent` | Gives refraction from an apparent altitude. |
| `refractionFromTrue` | Gives refraction from a true altitude. |
| `phaseAngle` | Gives the phase angle of the Moon. |
| `illuminatedFraction` | Gives the lit fraction of the disc from the phase angle. |
| `brightLimbAngle` | Gives the position angle of the bright limb. |
| `moonIllumination` | Gives elongation, phase angle and lit fraction. |
| `nextMoonQuarter` | Finds the next Moon quarter. |
| `sunRiseSet` | Finds sunrise, transit and sunset. |
| `moonRiseSet` | Finds moonrise, transit and moonset. |
| `twilight` | Finds dawn, transit and dusk for a twilight kind. |
| `riseTransitSet` | Finds rise, transit and set for your body function. |
| `call` | Calls a module function by its ABI name with a number array. |
| `f64` | Numeric interface with snake_case names. |
| `version` | The version text of the module. |
| `functionNames` | The ABI function names of the module. |
| `exports` | The raw WebAssembly exports. |

`f64` has the calculation members above, except `riseTransitSet`, under snake_case names.
It also has these functions, which have no camelCase member.

| `f64` group | Functions |
|---|---|
| Coordinates | `equatorial_to_ecliptic`, `horizontal_to_equatorial`, `parallactic_angle`, `precess_equatorial`, `equatorial_to_galactic`, `galactic_to_equatorial` |
| Calendar and time | `day_of_week`, `day_of_year`, `jd_from_unix`, `unix_from_jd`, `gregorian_easter` |
| Sun | `equation_of_time`, `sun_hour_angle`, `sun_horizontal`, `next_solar_longitude`, `equinox_solstice` |
| Moon | `moon_topocentric`, `moon_horizontal`, `next_moon_apsis`, `next_moon_node` |
| Eclipses | `next_lunar_eclipse`, `next_solar_eclipse`, `lunar_shadow_radii` |

## Errors

A function throws `SkyError` when the module rejects a call.
`SkyError` has `code`, `kind`, `kindName`, `position`, `field` and `reason`.
After a body function failure, it can also have `cause`.
`position` is the zero-based argument position, or -1.
The message is `kindName (code N)`, followed by the detail texts that are not empty.
For example, month 13 gives code 513, `kindName` `invalid_input`, position 1 and field `month`.

| `KIND` | Code | `kindName` |
|---|---|---|
| `OK` | 0 | `ok` |
| `INVALID_INPUT` | 1 | `invalid_input` |
| `NO_VALUE` | 2 | `no_value` |
| `NO_CONVERGENCE` | 3 | `no_convergence` |
| `NULL_POINTER` | 4 | `null_pointer` |
| `PANIC` | 5 | `panic` |
| `UNKNOWN_ERROR` | 6 | `unknown_error` |
| `BAD_CALL` | 100 | `bad_call` |

A positioned error has the code kind + 256 * (position + 1).
A body function that throws, or returns a wrong state, gives code 1281.
An argument of the wrong JavaScript type can throw `TypeError`.
A Rust panic is a `WebAssembly.RuntimeError`.
An absent rise, transit or set is not an error.
Its value is `null`.
In `f64`, an absent event is `NaN` with a zero `has_*` flag.

## Numbers and accuracy

Inputs and results are JavaScript numbers (64-bit floating point).
Angles are in radians.
Julian days name their time scale (`jdUt1`, `jdTt`).
Delta T is in seconds.
Distances are in km, but the Sun distance is in au.
Height is in metres.
Pressure is in hPa.
Temperature is in degrees C.

The repository tests replay the fixture rows through the module under Node.
The results have the same bits as the native build.
These tests show agreement with the stated models.
No one measured the accuracy against a real ephemeris.

## Documentation

Read [docs/wasm.md](https://github.com/ricemath/ricemath-sky/blob/HEAD/docs/wasm.md) for the units, the errors and the tests.

## Licence

MIT OR Apache-2.0, at your option. See `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
