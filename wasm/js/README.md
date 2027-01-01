# @ricemath/sky, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-sky/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sky/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sky/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sky/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sky/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-sky/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-sky/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sky/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sky/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sky/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sky/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sky/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sky/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sky/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sky/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sky/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sky/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sky/blob/main/vb/README.md)

`ricemath-sky` is a library of astronomy math. A library is a set of ready-made functions that a program can call. You give it a date, a place on Earth, or the position of a star. It gives you back an answer that you can use in your own program.

The library answers everyday questions about the sky. When does the Sun rise at my house? When does it get dark? Is the Moon full tonight? How high is the Moon above the horizon right now?

Weather apps, garden planners, photo planners, boat and hiking tools, and school projects use questions like these. The library reads no data file and needs no network. It is small, and it gives the same answer on every computer.

Example: you want to know when the Sun sets in Denver on a given day. You call `sunRiseSet` with the day, the latitude and the longitude of Denver. It gives you the time of sunrise, solar noon and sunset.

The library is a model, not a perfect copy of the sky. The Sun is correct to about 0.01 degree. The Moon is correct to about 10 arcseconds. That is good enough for planning, for display and for teaching.

This package is the JavaScript and TypeScript form of the library. It has type declarations (`sky.d.ts`).
Every number comes from the packaged WebAssembly file (`sky.wasm`). WebAssembly is a small program format that Node and every modern browser can run.
The JavaScript wrapper calculates nothing itself.

## Install

```sh
npm install @ricemath/sky
```

- The package is `@ricemath/sky` on npm. The first release is 0.1.1, from 2026-12-11.
- Use Node 22 or later, or a browser that runs WebAssembly. Any operating system that runs Node 22 works.
- The package is an ES module only. Use `import`, not `require`.
- The import line:

```js
import { load, SkyError, KIND, QUARTER, TWILIGHT } from '@ricemath/sky';
```

## Quick start

### Node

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

### An error

A call with a wrong input throws `SkyError`. Month 13 does not exist.

```js
import { load, SkyError } from '@ricemath/sky';

const sky = await load();
try {
  sky.julianDay(2024, 13, 1);
} catch (error) {
  console.log(error instanceof SkyError, error.code, error.kindName, error.position, error.field);
}
```

The program prints this:

```text
true 513 invalid_input 1 month
```

### Browser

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

Each function is a method of the `Sky` object that `load()` returns.
The examples below use `sky` from the Quick start and this import line:
`import { load, SkyError, KIND, QUARTER, TWILIGHT } from '@ricemath/sky';`.
Each example shows the real printed result.

| Function | Use |
|---|---|
| [`julianDay`](#julianday) | Turns a calendar date into a Julian day number. |
| [`calendarDate`](#calendardate) | Turns a Julian day number back into a calendar date. |
| [`deltaT`](#deltat) | Tells you how much the Earth's turning differs from a perfect clock in a given year. |
| [`ttFromUt1`](#ttfromut1) | Changes a time on the Earth-turning scale (UT1) to the smooth scale (TT). |
| [`ut1FromTt`](#ut1fromtt) | Changes a time on the smooth scale (TT) to the Earth-turning scale (UT1). |
| [`meanObliquity`](#meanobliquity) | Tells you the tilt of the Earth's axis at a given time. |
| [`nutation`](#nutation) | Tells you how much the Earth's axis wobbles at a given time. |
| [`eclipticToEquatorial`](#ecliptictoequatorial) | Changes a place on the sky from ecliptic coordinates to right ascension and declination. |
| [`equatorialToHorizontal`](#equatorialtohorizontal) | Tells you where in your own sky a body is: its compass direction and its height above the horizon. |
| [`greenwichMeanSiderealTime`](#greenwichmeansiderealtime) | Tells you which part of the sky is on the meridian at Greenwich, in star time. |
| [`greenwichApparentSiderealTime`](#greenwichapparentsiderealtime) | Tells you the star time at Greenwich with the wobble of the axis included. |
| [`angularSeparation`](#angularseparation) | Tells you how far apart two points on the sky are, as an angle. |
| [`sunPosition`](#sunposition) | Tells you where the Sun is on the sky at a given time. |
| [`moonPosition`](#moonposition) | Tells you where the Moon is on the sky at a given time, and how far away it is. |
| [`geocentricObserver`](#geocentricobserver) | Tells you where an observer stands, as seen from the centre of the Earth. |
| [`topocentricEquatorial`](#topocentricequatorial) | Tells you where a near body, such as the Moon, appears from your place, and not from the centre of the Earth. |
| [`refractionFromApparent`](#refractionfromapparent) | Tells you how much the air lifts a body that you see at a given height. |
| [`refractionFromTrue`](#refractionfromtrue) | Tells you how much the air lifts a body at a given true height. |
| [`riseTransitSet`](#risetransitset) | Finds when any body rises, crosses the meridian and sets in one day at one place. |
| [`sunRiseSet`](#sunriseset) | Tells you when the Sun rises, when it is highest and when it sets on a given day at a given place. |
| [`twilight`](#twilight) | Tells you when the sky becomes light in the morning and dark in the evening. |
| [`moonRiseSet`](#moonriseset) | Tells you when the Moon rises, when it is highest and when it sets on a given day at a given place. |
| [`phaseAngle`](#phaseangle) | Tells you the angle Sun-Moon-Earth, seen from the Moon. |
| [`illuminatedFraction`](#illuminatedfraction) | Tells you how much of the Moon's face is lit, from 0 (dark) to 1 (fully lit). |
| [`brightLimbAngle`](#brightlimbangle) | Tells you which way the lit edge of the Moon points in the sky. |
| [`moonIllumination`](#moonillumination) | Tells you how lit the Moon is at a given time. |
| [`nextMoonQuarter`](#nextmoonquarter) | Tells you the next new Moon, first quarter, full Moon or last quarter after a given time, and when it happens. |

The package also exports these names.

| Export | Use |
|---|---|
| `load` | Loads the module and returns a `Sky` object. |
| `SkyError` | The error class of the module. |
| `KIND` | The status kind codes. |
| `QUARTER` | The Moon quarter codes: `NEW`, `FIRST_QUARTER`, `FULL`, `LAST_QUARTER`. |
| `TWILIGHT` | The twilight codes: `CIVIL`, `NAUTICAL`, `ASTRONOMICAL`. |

The `Sky` object has these extra members:

- `call(name, args)` calls a module function by its ABI name with a number array.
- `f64` is a numeric interface with snake_case names (see Technical notes).
- `version` is the version text of the module.
- `functionNames` lists the ABI function names of the module.
- `exports` holds the raw WebAssembly exports.

### `julianDay`

- **In plain words:** Turns a calendar date into a Julian day number. You need it when you want to do math with dates. Use it first, before most other functions.

- **Call:** `sky.julianDay(year, month, day)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `year` | `number` | years | whole number, from -9999 to 9999 | Year 0 is 1 BC. |
| `month` | `number` | month number | whole number, from 1 to 12 | None beyond the meaning. |
| `day` | `number` | days | day of the month, with the fraction of the day after the decimal point (0.5 is noon) | From 1 up to, but not including, the number of days in the month plus 1. |

- **Result:** Type `number`. The Julian day, as a number of days. It has the same time scale as the date that you gave.
- **Errors:** `SkyError` with `code`, `kindName`, `position` and `field`, when the year is outside -9999 to 9999, the month is outside 1 to 12, or the day is not a number or is outside the days of that month. Correct the input that `field` names. A value that is not a number can also throw `TypeError`.
- **Example:**

```js
console.log(sky.julianDay(2024, 6, 21));
```

```text
2460482.5
```

- **Method:** It counts the days with the rules of the Gregorian calendar, which the library also uses for years before 1582.

### `calendarDate`

- **In plain words:** Turns a Julian day number back into a calendar date. You need it to show a result to a person.

- **Call:** `sky.calendarDate(jd)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd` | `number` | days (Julian day) | Julian day, in days | It must give a year from -9999 to 9999. |

- **Result:** Type `CalendarDate` (an object). A `CalendarDate` with `year`, `month` and `day`. The day has the fraction of the day.
- **Errors:** `SkyError` with `code`, `kindName`, `position` and `field`, when `jd` is not a number, or it is outside the years -9999 to 9999. Correct the input that `field` names. A value that is not a number can also throw `TypeError`.
- **Example:**

```js
const d = sky.calendarDate(2460482.5);
console.log(d.year, d.month, d.day);
```

```text
2024 6 21
```

- **Method:** It reverses the day count of `julianDay`.

### `deltaT`

- **In plain words:** Tells you how much the Earth's turning differs from a perfect clock in a given year. You need it for the time functions and for sunrise and moonrise.

- **Call:** `sky.deltaT(year)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `year` | `number` | years | year with a fraction (2026.5 is the middle of 2026) | From -9999 to 9999. |

- **Result:** Type `number`. Delta T, in seconds (TT minus UT1).
- **Errors:** `SkyError` with `code`, `kindName`, `position` and `field`, when `year` is not a number, or it is outside -9999 to 9999. Correct the input that `field` names. A value that is not a number can also throw `TypeError`.
- **Example:**

```js
console.log(sky.deltaT(2024.5).toFixed(3));
```

```text
74.168
```

- **Method:** It uses a fixed rule that is stated in the crate documentation. It is an estimate, and it is less sure for years far from today.

### `ttFromUt1`

- **In plain words:** Changes a time on the Earth-turning scale (UT1) to the smooth scale (TT). You need it when you have a clock time and a function asks for TT.

- **Call:** `sky.ttFromUt1(jdUt1, deltaT)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jdUt1` | `number` | days (Julian day) | Julian day in UT1, in days | None beyond the meaning. |
| `deltaT` | `number` | seconds | TT minus UT1, in seconds | At most 1000000 in size. |

- **Result:** Type `number`. The Julian day in TT, in days.
- **Errors:** `SkyError` with `code`, `kindName`, `position` and `field`, when `jdUt1` is not a number, or `deltaT` is not a number or is larger than 1000000 seconds in size. Correct the input that `field` names. A value that is not a number can also throw `TypeError`.
- **Example:**

```js
console.log(sky.ttFromUt1(2460482.5, 74.168).toFixed(8));
```

```text
2460482.50085843
```

- **Method:** It adds `deltaT`, changed to days, to the Julian day.

### `ut1FromTt`

- **In plain words:** Changes a time on the smooth scale (TT) to the Earth-turning scale (UT1). You need it to go back from an astronomy time to a clock time.

- **Call:** `sky.ut1FromTt(jdTt, deltaT)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jdTt` | `number` | days (Julian day) | Julian day in TT, in days | None beyond the meaning. |
| `deltaT` | `number` | seconds | TT minus UT1, in seconds | At most 1000000 in size. |

- **Result:** Type `number`. The Julian day in UT1, in days.
- **Errors:** `SkyError` with `code`, `kindName`, `position` and `field`, when `jdTt` is not a number, or `deltaT` is not a number or is larger than 1000000 seconds in size. Correct the input that `field` names. A value that is not a number can also throw `TypeError`.
- **Example:**

```js
console.log(sky.ut1FromTt(2460482.5, 74.168).toFixed(8));
```

```text
2460482.49914157
```

- **Method:** It subtracts `deltaT`, changed to days, from the Julian day.

### `meanObliquity`

- **In plain words:** Tells you the tilt of the Earth's axis at a given time. You need it to change between ecliptic and equatorial coordinates.

- **Call:** `sky.meanObliquity(jdTt)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jdTt` | `number` | days (Julian day) | Julian day in TT, in days | Within 365250 days of J2000.0. |

- **Result:** Type `number`. The mean tilt of the axis, in radians. It is about 0.409 radians.
- **Errors:** `SkyError` with `code`, `kindName`, `position` and `field`, when `jdTt` is not a number, or it is more than 365250 days from J2000.0. Correct the input that `field` names. A value that is not a number can also throw `TypeError`.
- **Example:**

```js
console.log(sky.meanObliquity(2460482.5).toFixed(8));
```

```text
0.40903727
```

- **Method:** It evaluates a polynomial in time that gives the slow change of the tilt.

### `nutation`

- **In plain words:** Tells you how much the Earth's axis wobbles at a given time. You need it when you want sky positions that are exact to a few arcseconds.

- **Call:** `sky.nutation(jdTt)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jdTt` | `number` | days (Julian day) | Julian day in TT, in days | Within 365250 days of J2000.0. |

- **Result:** Type `Nutation` (an object). A `Nutation` with `longitude` and `obliquity`, both small angles in radians.
- **Errors:** `SkyError` with `code`, `kindName`, `position` and `field`, when `jdTt` is not a number, or it is more than 365250 days from J2000.0. Correct the input that `field` names. A value that is not a number can also throw `TypeError`.
- **Example:**

```js
const n = sky.nutation(2460482.5);
console.log(n.longitude.toFixed(8), n.obliquity.toFixed(8));
```

```text
-0.00001697 0.00004003
```

- **Method:** It adds the terms of a short series of the wobble.

### `eclipticToEquatorial`

- **In plain words:** Changes a place on the sky from ecliptic coordinates to right ascension and declination. You need it when a position comes as a longitude along the Sun's path.

- **Call:** `sky.eclipticToEquatorial(longitude, latitude, obliquity)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `longitude` | `number` | radians | ecliptic longitude, in radians | Any finite number. |
| `latitude` | `number` | radians | ecliptic latitude, in radians | From -pi/2 to pi/2. |
| `obliquity` | `number` | radians | tilt of the axis, in radians | From -pi/2 to pi/2. Use `meanObliquity`. |

- **Result:** Type `Equatorial` (an object). An `Equatorial` with `rightAscension` (0 up to 2 pi) and `declination`, in radians.
- **Errors:** `SkyError` with `code`, `kindName`, `position` and `field`, when an input is not a number, `latitude` is outside -pi/2 to pi/2, or `obliquity` is outside -pi/2 to pi/2. Correct the input that `field` names. A value that is not a number can also throw `TypeError`.
- **Example:**

```js
const e = sky.eclipticToEquatorial(1.5, 0.1, 0.4091);
console.log(e.rightAscension.toFixed(6), e.declination.toFixed(6));
```

```text
1.490154 0.507965
```

- **Method:** It turns the coordinates about the axis by the angle of the tilt.

### `equatorialToHorizontal`

- **In plain words:** Tells you where in your own sky a body is: its compass direction and its height above the horizon. You need it to point a telescope or to know if a body is up.

- **Call:** `sky.equatorialToHorizontal(hourAngle, declination, latitude)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hourAngle` | `number` | radians | hour angle of the body, in radians | Any finite number. |
| `declination` | `number` | radians | declination of the body, in radians | From -pi/2 to pi/2. |
| `latitude` | `number` | radians | latitude of the observer, in radians | From -pi/2 to pi/2. |

- **Result:** Type `Horizontal` (an object). A `Horizontal` with `azimuth` (0 up to 2 pi, from the north to the east) and `altitude`, in radians.
- **Errors:** `SkyError` with `code`, `kindName`, `position` and `field`, when an input is not a number, or `declination` or `latitude` is outside -pi/2 to pi/2. Correct the input that `field` names. A value that is not a number can also throw `TypeError`.
- **Example:**

```js
const h = sky.equatorialToHorizontal(0.5, 0.3, 0.6936);
console.log(h.azimuth.toFixed(6), h.altitude.toFixed(6));
```

```text
4.119255 0.985604
```

- **Method:** It turns the equatorial coordinates into the local frame of the observer with spherical trigonometry.

### `greenwichMeanSiderealTime`

- **In plain words:** Tells you which part of the sky is on the meridian at Greenwich, in star time. You need it to find the hour angle of a body.

- **Call:** `sky.greenwichMeanSiderealTime(jdUt1)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jdUt1` | `number` | days (Julian day) | Julian day in UT1, in days | Within 365250 days of J2000.0. |

- **Result:** Type `number`. The mean sidereal time at Greenwich, in radians, from 0 up to 2 pi.
- **Errors:** `SkyError` with `code`, `kindName`, `position` and `field`, when `jdUt1` is not a number, or it is more than 365250 days from J2000.0. Correct the input that `field` names. A value that is not a number can also throw `TypeError`.
- **Example:**

```js
console.log(sky.greenwichMeanSiderealTime(2460482.5).toFixed(6));
```

```text
4.706873
```

- **Method:** It evaluates a polynomial in time that gives the angle of the Earth.

### `greenwichApparentSiderealTime`

- **In plain words:** Tells you the star time at Greenwich with the wobble of the axis included. Use it when you need the most exact answer.

- **Call:** `sky.greenwichApparentSiderealTime(jdUt1, jdTt)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jdUt1` | `number` | days (Julian day) | Julian day in UT1, in days | Within 365250 days of J2000.0. |
| `jdTt` | `number` | days (Julian day) | the same instant in TT, in days | Within 365250 days of J2000.0. |

- **Result:** Type `number`. The apparent sidereal time at Greenwich, in radians, from 0 up to 2 pi.
- **Errors:** `SkyError` with `code`, `kindName`, `position` and `field`, when `jdUt1` or `jdTt` is not a number, or is more than 365250 days from J2000.0. Correct the input that `field` names. A value that is not a number can also throw `TypeError`.
- **Example:**

```js
console.log(sky.greenwichApparentSiderealTime(2460482.5, 2460482.5008).toFixed(6));
```

```text
4.706858
```

- **Method:** It adds the effect of the nutation to the mean sidereal time.

### `angularSeparation`

- **In plain words:** Tells you how far apart two points on the sky are, as an angle. You need it to ask if two bodies are close.

- **Call:** `sky.angularSeparation()`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|


- **Result:** Type `number`. The angle between the two points, in radians, from 0 to pi.
- **Errors:** `SkyError` with `code`, `kindName`, `position` and `field`, when an input is not a number, or a declination is outside -pi/2 to pi/2. Correct the input that `field` names. A value that is not a number can also throw `TypeError`.
- **Example:**

```js
console.log(sky.angularSeparation(1.0, 0.2, 1.5, -0.1).toFixed(6));
```

```text
0.580919
```

- **Method:** It uses a formula of spherical trigonometry that stays exact for very small angles.

### `sunPosition`

- **In plain words:** Tells you where the Sun is on the sky at a given time. You need it for sunrise, shadows and solar panels.

- **Call:** `sky.sunPosition(jdTt)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jdTt` | `number` | days (Julian day) | Julian day in TT, in days | Within 365250 days of J2000.0. |

- **Result:** Type `SunPosition` (an object). A `SunPosition` with `trueLongitude`, `apparentLongitude`, `distance` (in astronomical units), `rightAscension` and `declination`. Angles are in radians. The error is about 0.01 degree.
- **Errors:** `SkyError` with `code`, `kindName`, `position` and `field`, when `jdTt` is not a number, or it is more than 365250 days from J2000.0. Correct the input that `field` names. A value that is not a number can also throw `TypeError`.
- **Example:**

```js
const s = sky.sunPosition(2460482.5);
console.log(s.apparentLongitude.toFixed(6), s.distance.toFixed(6), s.declination.toFixed(6));
```

```text
1.573000 1.016242 0.409080
```

- **Method:** It sums a short series for the orbit of the Earth and corrects the result for the wobble and for the speed of light.

### `moonPosition`

- **In plain words:** Tells you where the Moon is on the sky at a given time, and how far away it is. You need it for moonrise, eclipses and tides.

- **Call:** `sky.moonPosition(jdTt)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jdTt` | `number` | days (Julian day) | Julian day in TT, in days | Within 365250 days of J2000.0. |

- **Result:** Type `MoonPosition` (an object). A `MoonPosition` with ecliptic `longitude`, `latitude` and `apparentLongitude`, `rightAscension`, `declination`, `parallax` (all in radians) and `distance` (in kilometres). The error is about 10 arcseconds.
- **Errors:** `SkyError` with `code`, `kindName`, `position` and `field`, when `jdTt` is not a number, or it is more than 365250 days from J2000.0. Correct the input that `field` names. A value that is not a number can also throw `TypeError`.
- **Example:**

```js
const m = sky.moonPosition(2460482.5);
console.log(m.longitude.toFixed(6), m.latitude.toFixed(6), m.distance.toFixed(1));
```

```text
4.486737 -0.079221 384405.0
```

- **Method:** It sums the terms of a shortened lunar series.

### `geocentricObserver`

- **In plain words:** Tells you where an observer stands, as seen from the centre of the Earth. The Earth is a little flat, so this takes more than the latitude. You need it before `topocentric_equatorial`.

- **Call:** `sky.geocentricObserver(latitude, heightM)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `latitude` | `number` | radians | geodetic latitude, in radians | From -pi/2 to pi/2. |
| `heightM` | `number` | metres | height above sea level, in metres | From -10000 to 100000. |

- **Result:** Type `ObserverPosition` (an object). An `ObserverPosition` with `rhoSin` and `rhoCos`. They are lengths in units of the equatorial radius of the Earth.
- **Errors:** `SkyError` with `code`, `kindName`, `position` and `field`, when an input is not a number, `latitude` is outside -pi/2 to pi/2, or `heightM` is outside -10000 to 100000. Correct the input that `field` names. A value that is not a number can also throw `TypeError`.
- **Example:**

```js
const o = sky.geocentricObserver(0.6936, 1600);
console.log(o.rhoSin.toFixed(6), o.rhoCos.toFixed(6));
```

```text
0.636061 0.770197
```

- **Method:** It uses the flattened shape of the Earth to find the distances from the equator plane and from the polar axis.

### `topocentricEquatorial`

- **In plain words:** Tells you where a near body, such as the Moon, appears from your place, and not from the centre of the Earth. You need it when a body is close enough that your position matters.

- **Call:** `sky.topocentricEquatorial(rightAscension, declination, distanceKm, latitude, heightM, localSiderealTime)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rightAscension` | `number` | radians | right ascension seen from the centre of the Earth, in radians | None beyond the meaning. |
| `declination` | `number` | radians | declination seen from the centre of the Earth, in radians | From -pi/2 to pi/2. |
| `distanceKm` | `number` | km | distance of the body, in kilometres | It must be above 0. |
| `latitude` | `number` | radians | geodetic latitude of the observer, in radians | From -pi/2 to pi/2. |
| `heightM` | `number` | metres | height of the observer, in metres | From -10000 to 100000. |
| `localSiderealTime` | `number` | radians | sidereal time at the observer, in radians | None beyond the meaning. |

- **Result:** Type `Equatorial` (an object). An `Equatorial` with the new `rightAscension` and `declination`, in radians.
- **Errors:** `SkyError` with `code`, `kindName`, `position` and `field`, when an input is not a number or is outside its range. The error names the first input that fails. Correct the input that `field` names. A value that is not a number can also throw `TypeError`.
- **Example:**

```js
const t = sky.topocentricEquatorial(1.0, 0.2, 384400, 0.6936, 1600, 2.0);
console.log(t.rightAscension.toFixed(6), t.declination.toFixed(6));
```

```text
0.988950 0.190937
```

- **Method:** It subtracts the parallax shift that the position of the observer causes.

### `refractionFromApparent`

- **In plain words:** Tells you how much the air lifts a body that you see at a given height. Use it to find the true height from the height that you see.

- **Call:** `sky.refractionFromApparent(altitude, pressureHpa, temperatureC)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | `number` | radians | the height that you see above the horizon, in radians | From -2 degrees to pi/2. |
| `pressureHpa` | `number` | hPa | air pressure, in hectopascals | Zero or more. |
| `temperatureC` | `number` | degrees C | air temperature, in degrees Celsius | Above -273. |

- **Result:** Type `number`. The lift by the air, in radians.
- **Errors:** `SkyError` with `code`, `kindName`, `position` and `field`, when an input is not a number, `altitude` is outside its range, `pressureHpa` is below 0, or `temperatureC` is not above -273. Correct the input that `field` names. A value that is not a number can also throw `TypeError`.
- **Example:**

```js
console.log(sky.refractionFromApparent(0.1, 1013.25, 10).toFixed(6));
```

```text
0.002581
```

- **Method:** It uses an empirical formula for the bending of light, scaled for pressure and temperature.

### `refractionFromTrue`

- **In plain words:** Tells you how much the air lifts a body at a given true height. Use it to find the height that you will see from the true height.

- **Call:** `sky.refractionFromTrue(altitude, pressureHpa, temperatureC)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | `number` | radians | the true height above the horizon, in radians | From -2 degrees to pi/2. |
| `pressureHpa` | `number` | hPa | air pressure, in hectopascals | Zero or more. |
| `temperatureC` | `number` | degrees C | air temperature, in degrees Celsius | Above -273. |

- **Result:** Type `number`. The lift by the air, in radians.
- **Errors:** `SkyError` with `code`, `kindName`, `position` and `field`, when an input is not a number, `altitude` is outside its range, `pressureHpa` is below 0, or `temperatureC` is not above -273. Correct the input that `field` names. A value that is not a number can also throw `TypeError`.
- **Example:**

```js
console.log(sky.refractionFromTrue(0.1, 1013.25, 10).toFixed(6));
```

```text
0.002542
```

- **Method:** It uses an empirical formula for the bending of light, scaled for pressure and temperature.

### `riseTransitSet`

- **In plain words:** Finds when any body rises, crosses the meridian and sets in one day at one place. You need it for a body that the library has no ready function for. You give the body as a small function.

- **Call:** `sky.riseTransitSet(jdUt1Start, deltaT, latitude, longitude, body)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jdUt1Start` | `number` | days (Julian day) | start of the day, as a UT1 Julian day | Within 365250 days of J2000.0. |
| `deltaT` | `number` | seconds | TT minus UT1, in seconds | At most 1000000 in size. |
| `latitude` | `number` | radians | geodetic latitude, in radians | From -pi/2 to pi/2. |
| `longitude` | `number` | radians | longitude, in radians | East is positive. At most 2 pi in size. |
| `body` | `(jdTt: number) => BodyState` | function | a function that gives a `BodyState` (right ascension, declination and the standard altitude of the event) for a TT time | None beyond the meaning. |

- **Result:** Type `DayEvents` (an object). A `DayEvents` with `rise`, `transit` and `set`. Each is a time or `null` when the event does not happen that day. `null` is not an error.
- **Errors:** `SkyError` with `code`, `kindName`, `position` and `field`, when an input is not a number or is outside its range. It also fails when `body` gives a value that is not finite or a declination above pi/2 in size, or when `body` itself fails. Correct the input that `field` names. A value that is not a number can also throw `TypeError`. A throw inside `body` comes out as a `SkyError` with code 1281 and the original error in `cause`.
- **Example:**

```js
const body = () => ({ rightAscension: 1.0, declination: 0.2, standardAltitude: -0.0145 });
const r = sky.riseTransitSet(2460482.75, 74.168, 0.6936, -1.8325, body);
console.log(r.rise, r.transit, r.set);
```

```text
2460482.920471776 2460483.1997707025 2460483.47906963
```

- **Method:** It samples the height of the body through the day and refines each crossing of the standard altitude.

### `sunRiseSet`

- **In plain words:** Tells you when the Sun rises, when it is highest and when it sets on a given day at a given place.

- **Call:** `sky.sunRiseSet(jdUt1Start, deltaT, latitude, longitude)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jdUt1Start` | `number` | days (Julian day) | start of the day, as a UT1 Julian day | Within 365250 days of J2000.0. |
| `deltaT` | `number` | seconds | TT minus UT1, in seconds | At most 1000000 in size. |
| `latitude` | `number` | radians | geodetic latitude, in radians | From -pi/2 to pi/2. |
| `longitude` | `number` | radians | longitude, in radians | East is positive. At most 2 pi in size. |

- **Result:** Type `DayEvents` (an object). A `DayEvents` with `rise`, `transit` and `set` as UT1 Julian days. Near the poles, in polar day or night, `rise` and `set` can be `null`.
- **Errors:** `SkyError` with `code`, `kindName`, `position` and `field`, when an input is not a number or is outside its range, or the Sun position has no value. Correct the input that `field` names. A value that is not a number can also throw `TypeError`.
- **Example:**

```js
const r = sky.sunRiseSet(2460482.75, 74.168, 0.6936, -1.8325);
console.log(r.rise.toFixed(5), r.transit.toFixed(5), r.set.toFixed(5));
```

```text
2460482.98077 2460483.29304 2460483.60529
```

- **Method:** It calls `riseTransitSet` with the Sun and the standard altitude of -50 arcminutes.

### `twilight`

- **In plain words:** Tells you when the sky becomes light in the morning and dark in the evening. You choose how dark: civil, nautical or astronomical.

- **Call:** `sky.twilight(jdUt1Start, deltaT, latitude, longitude, kind)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jdUt1Start` | `number` | days (Julian day) | start of the day, as a UT1 Julian day | Within 365250 days of J2000.0. |
| `deltaT` | `number` | seconds | TT minus UT1, in seconds | At most 1000000 in size. |
| `latitude` | `number` | radians | geodetic latitude, in radians | From -pi/2 to pi/2. |
| `longitude` | `number` | radians | longitude, in radians | East is positive. At most 2 pi in size. |
| `kind` | `number` | code | twilight kind: `TWILIGHT.CIVIL` (Sun 6 degrees below the horizon), `TWILIGHT.NAUTICAL` (12 degrees) or `TWILIGHT.ASTRONOMICAL` (18 degrees) | One of the three `TWILIGHT` codes. |

- **Result:** Type `DayEvents` (an object). A `DayEvents`. `rise` is dawn, `transit` is solar noon and `set` is dusk. A missing event is `null`.
- **Errors:** `SkyError` with `code`, `kindName`, `position` and `field`, when an input is not a number or is outside its range, or the Sun position has no value. Correct the input that `field` names. A value that is not a number can also throw `TypeError`.
- **Example:**

```js
const r = sky.twilight(2460482.75, 74.168, 0.6936, -1.8325, TWILIGHT.CIVIL);
console.log(r.rise.toFixed(5), r.transit.toFixed(5), r.set.toFixed(5));
```

```text
2460482.95807 2460483.29304 2460483.62799
```

- **Method:** It calls `riseTransitSet` with the Sun, at the depression that you chose.

### `moonRiseSet`

- **In plain words:** Tells you when the Moon rises, when it is highest and when it sets on a given day at a given place. The Moon can rise late, so a day can have no moonrise.

- **Call:** `sky.moonRiseSet(jdUt1Start, deltaT, latitude, longitude)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jdUt1Start` | `number` | days (Julian day) | start of the day, as a UT1 Julian day | Within 365250 days of J2000.0. |
| `deltaT` | `number` | seconds | TT minus UT1, in seconds | At most 1000000 in size. |
| `latitude` | `number` | radians | geodetic latitude, in radians | From -pi/2 to pi/2. |
| `longitude` | `number` | radians | longitude, in radians | East is positive. At most 2 pi in size. |

- **Result:** Type `DayEvents` (an object). A `DayEvents` with `rise`, `transit` and `set`. A missing event is `null`.
- **Errors:** `SkyError` with `code`, `kindName`, `position` and `field`, when an input is not a number or is outside its range, or the Moon state is not finite. Correct the input that `field` names. A value that is not a number can also throw `TypeError`.
- **Example:**

```js
const r = sky.moonRiseSet(2460482.75, 74.168, 0.6936, -1.8325);
console.log(r.rise, r.transit, r.set);
```

```text
2460483.620828983 2460482.762264863 2460482.946008026
```

- **Method:** It calls `riseTransitSet` with the position of the Moon.

### `phaseAngle`

- **In plain words:** Tells you the angle Sun-Moon-Earth, seen from the Moon. It is small when the Moon looks full and large when it looks new.

- **Call:** `sky.phaseAngle(elongation, sunDistanceKm, moonDistanceKm)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elongation` | `number` | radians | angle between the Sun and the Moon in the sky, in radians | From 0 to pi. |
| `sunDistanceKm` | `number` | km | distance from the Earth to the Sun, in kilometres | Above 0. |
| `moonDistanceKm` | `number` | km | distance from the Earth to the Moon, in kilometres | Above 0. |

- **Result:** Type `number`. The phase angle, in radians, from 0 to pi.
- **Errors:** `SkyError` with `code`, `kindName`, `position` and `field`, when an input is not a number, `elongation` is outside 0 to pi, or a distance is not above 0. Correct the input that `field` names. A value that is not a number can also throw `TypeError`.
- **Example:**

```js
console.log(sky.phaseAngle(1.5, 149597870.7, 384400).toFixed(6));
```

```text
1.639029
```

- **Method:** It solves the triangle Earth-Moon-Sun.

### `illuminatedFraction`

- **In plain words:** Tells you how much of the Moon's face is lit, from 0 (dark) to 1 (fully lit). You need it to draw the Moon or to say how bright the night is.

- **Call:** `sky.illuminatedFraction(phaseAngle)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `phaseAngle` | `number` | radians | phase angle, in radians | From 0 to pi. |

- **Result:** Type `number`. The lit fraction, from 0 to 1.
- **Errors:** `SkyError` with `code`, `kindName`, `position` and `field`, when `phaseAngle` is not a number, or it is outside 0 to pi. Correct the input that `field` names. A value that is not a number can also throw `TypeError`.
- **Example:**

```js
console.log(sky.illuminatedFraction(1.0).toFixed(6));
```

```text
0.770151
```

- **Method:** It evaluates (1 + cos of the phase angle) divided by 2.

### `brightLimbAngle`

- **In plain words:** Tells you which way the lit edge of the Moon points in the sky. You need it to draw the Moon with the right tilt.

- **Call:** `sky.brightLimbAngle(sunRightAscension, sunDeclination, moonRightAscension, moonDeclination)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sunRightAscension` | `number` | radians | right ascension of the Sun, in radians | None beyond the meaning. |
| `sunDeclination` | `number` | radians | declination of the Sun, in radians | From -pi/2 to pi/2. |
| `moonRightAscension` | `number` | radians | right ascension of the Moon, in radians | None beyond the meaning. |
| `moonDeclination` | `number` | radians | declination of the Moon, in radians | From -pi/2 to pi/2. |

- **Result:** Type `number`. The angle of the lit edge, in radians. It is measured from the north point of the Moon to the east.
- **Errors:** `SkyError` with `code`, `kindName`, `position` and `field`, when an input is not a number, or a declination is outside -pi/2 to pi/2. Correct the input that `field` names. A value that is not a number can also throw `TypeError`.
- **Example:**

```js
console.log(sky.brightLimbAngle(1.5, 0.4, 1.6, 0.3).toFixed(6));
```

```text
5.545593
```

- **Method:** It uses a formula of spherical trigonometry on the positions of the Sun and the Moon.

### `moonIllumination`

- **In plain words:** Tells you how lit the Moon is at a given time. It gives the elongation, the phase angle and the lit fraction in one call.

- **Call:** `sky.moonIllumination(jdTt)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jdTt` | `number` | days (Julian day) | Julian day in TT, in days | Within 365250 days of J2000.0. |

- **Result:** Type `MoonIllumination` (an object). A `MoonIllumination` with `elongation`, `phaseAngle` (both in radians) and `illuminatedFraction` (from 0 to 1).
- **Errors:** `SkyError` with `code`, `kindName`, `position` and `field`, when `jdTt` is not a number, or it is more than 365250 days from J2000.0. Correct the input that `field` names. A value that is not a number can also throw `TypeError`.
- **Example:**

```js
const i = sky.moonIllumination(2460482.5);
console.log(i.elongation.toFixed(6), i.phaseAngle.toFixed(6), i.illuminatedFraction.toFixed(6));
```

```text
2.900568 0.240423 0.985619
```

- **Method:** It finds the Sun and the Moon with `sunPosition` and `moonPosition`, then it finds the phase from the angle between them.

### `nextMoonQuarter`

- **In plain words:** Tells you the next new Moon, first quarter, full Moon or last quarter after a given time, and when it happens.

- **Call:** `sky.nextMoonQuarter(jdTt)`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jdTt` | `number` | days (Julian day) | Julian day in TT, in days | Within 365250 days of J2000.0. The search needs up to ten more days inside that range. |

- **Result:** Type `MoonQuarter` (an object). A `MoonQuarter` with `quarter` (a `QUARTER` code: `NEW` 0, `FIRST_QUARTER` 1, `FULL` 2 or `LAST_QUARTER` 3) and `jdTt`, the time of the event in TT.
- **Errors:** `SkyError` with `code`, `kindName`, `position` and `field`, when `jdTt` is not a number, the search leaves the range, or the search finds no quarter in ten days. Correct the input that `field` names. A value that is not a number can also throw `TypeError`.
- **Example:**

```js
const q = sky.nextMoonQuarter(2460482.5);
console.log(q.quarter === QUARTER.FULL, q.quarter, q.jdTt.toFixed(4));
```

```text
true 2 2460483.5481
```

- **Method:** It steps forward in time and then bisects, which means it halves the search window, until the Moon and Sun longitudes have the angle of the quarter.

### `sunTimes`

- **In plain words:** Gives sunrise, solar noon, sunset, the three twilights and the length of the day for one day at one place, in one call.

- **Call:** `sky.sunTimes({ year, month, day, utcOffsetHours, latitudeDeg, longitudeDeg })`

- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `year` | `number` | year | calendar year of the local day | A whole number within the range of delta T. |
| `month` | `number` | month | month of the local day | A whole number from 1 to 12. |
| `day` | `number` | day | day of the month | A whole number that is a real day of that month. |
| `utcOffsetHours` | `number` | hours | local clock minus UTC, with summer time in it | At most 24 in size. |
| `latitudeDeg` | `number` | degrees | latitude, north is positive | From -90 to 90. |
| `longitudeDeg` | `number` | degrees | longitude, east is positive | From -180 to 180. |

The inputs are plain numbers. A caller with measured inputs uses `sunRiseSet` and `twilight` with a `{ value, stdDev }` record.

- **Result:** Type `SunTimes` (an object). The fields `sunrise`, `noon`, `sunset`, `civilDawn`, `civilDusk`, `nauticalDawn`, `nauticalDusk`, `astronomicalDawn` and `astronomicalDusk` are local hours, or `null` when that time does not happen on the day. `dayLength` is the time with the Sun up in hours. `kind` is `'normal'`, `'polarDay'` or `'polarNight'`. `deltaT` is the delta T that was used, in seconds.
- **Errors:** `SkyError` with `code`, `kindName`, `position` and `field`, when an input is outside its range or is not finite. Correct the input that `field` names. A month or a day that is not a whole number gives the error `bad_call`. An argument that is not a number can also throw `TypeError`.
- **Example:**

```js
const t = sky.sunTimes({ year: 2026, month: 6, day: 21, utcOffsetHours: 1, latitudeDeg: 51.5, longitudeDeg: -0.1 });
console.log(t.sunrise.toFixed(4), t.sunset.toFixed(4), t.dayLength.toFixed(4), t.kind);
```

```text
4.7170 21.3573 16.6403 normal
```

- **Method:** It calls the sunrise and the twilight search of the Rust core for the local day and joins the results. The method is in `docs/methods/whole_task.md`.

### Measured inputs: both calls side by side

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
- **Event functions.** `nextMoonQuarter`, `next_moon_quarter`, `next_moon_apsis`, `next_moon_node`, `next_lunar_eclipse`, `next_solar_eclipse` and `nextApsisKepler` also take a record for the start day (and for the orbit elements of `nextApsisKepler`). The measured result has the event time (`jd_tt`, or `jdTt` in the camelCase members) and, for `nextApsisKepler`, the `distance`. The whole-number fields of the plain result (quarter, kind, node direction) are not in it. `nextApsisKepler` keeps its plain argument order; the integer `apsis` stays a number.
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

## Number types

Inputs and results are JavaScript numbers (the TypeScript type `number`, 64-bit floating point).
Results with several parts are plain objects. Their TypeScript types are `CalendarDate`, `Nutation`, `Equatorial`, `Horizontal`, `SunPosition`, `MoonPosition`, `ObserverPosition`, `DayEvents`, `BodyState`, `MoonIllumination` and `MoonQuarter`. All of them are in `sky.d.ts`.
Angles are in radians.
Julian days name their time scale (`jdUt1`, `jdTt`).
Delta T is in seconds.
Distances are in km, but the Sun distance is in au.
Height is in metres.
Pressure is in hPa.
Temperature is in degrees C.

Most functions have two more forms. The name of a form is the plain name and an ending.

- `nameF32` takes numbers and rounds each one to single precision with `Math.fround`. The result is also single precision. A value above the range of `f32` is an error.
- `nameRatio` takes a `bigint` or `{ num, den }` with `bigint` parts for each real parameter. You can mix both. An integer must be in the range of a 64-bit integer, and a whole number must be exact in a 64-bit float, so `2n ** 53n + 1n` is an error. A denominator of 0 is an error.
  An exact result is `{ num, den }`. Each other result is a `number`. These forms also have this in `f64`: `name_f32` and `name_ratio`.

```js
const sky = await load();
sky.meanObliquityF32(2451545);   // 0.40909281373023987
sky.meanObliquityRatio(2451545n); // 0.40909280422232897
sky.ttFromUt1Ratio(2451545n, { num: 64n, den: 1n }); // { num: 3309585751n, den: 1350n }
sky.meanObliquityRatio(2n ** 53n + 1n); // throws SkyError: INVALID_INPUT
```

Only `ttFromUt1` and `ut1FromTt` have an exact result. The integer form of the C library is the `bigint` argument of `nameRatio`.

These functions have no such form:

- `constellation_at` and `constellation_at_b1875`: they take a list of boundary objects.
- `next_apsis_search`, `planet_transit_search` and `rise_transit_set`: they take host functions.
- `gregorian_easter` and `day_of_year`: they have no real number.
- `equinox_solstice` has an `f32` form only, because it has no real parameter.

Words to know:

- **Angle:** all angles in this library are in radians. A radian is a unit of angle. A half circle is about 3.14159 radians (pi). A full circle is about 6.28318 radians (2 pi).
- **Julian day (JD):** one number that counts days from a fixed start in the past. It has a fraction for the time of day. It makes date math easy, because you only add and subtract.
- **J2000.0:** the Julian day 2451545.0. It is noon on 1 January 2000. Most inputs must be within 365250 days (about 1000 years) of it.
- **UT1:** a time scale that follows the turning of the Earth. It is the time that clocks and sundials follow, on average.
- **TT (Terrestrial Time):** a smooth time scale. Its seconds are all the same length. The planets and the Moon move by this time.
- **Delta T:** the difference TT minus UT1, in seconds. The Earth turns a little unevenly, so this value changes slowly over the years.
- **Latitude:** how far north or south of the equator a place is. North is positive. It is in radians, from -pi/2 to pi/2.
- **Longitude:** how far east or west a place is. East is positive. It is in radians.
- **Geodetic latitude:** the latitude that a map or a GPS gives. It is measured against the real shape of the Earth, which is a little flat.
- **Ecliptic:** the path of the Sun across the sky during one year.
- **Obliquity:** the tilt of the Earth's axis against the ecliptic. It is about 23.4 degrees.
- **Nutation:** a small, slow wobble of the Earth's axis. It changes the sky positions by a tiny amount.
- **Equatorial coordinates:** a way to give the place of a star on the sky. It uses right ascension and declination.
- **Right ascension:** the east-west position of a star on the sky. It is like a longitude on the sky.
- **Declination:** the north-south position of a star on the sky. It is like a latitude on the sky.
- **Hour angle:** how far a body is west of the line that runs from north to south over your head. It is zero when the body is highest in the sky.
- **Horizontal coordinates:** a way to give the place of a body as you see it from the ground. It uses azimuth and altitude.
- **Azimuth:** the compass direction of a body.
- **Altitude:** the height of a body above the horizon. Zero is at the horizon. Pi/2 is straight overhead.
- **Sidereal time:** time that follows the stars, not the Sun. It tells you which part of the sky is on your meridian now.
- **Meridian:** the line in the sky from north to south that goes straight over your head.
- **Parallax:** the small shift in the place of a near body, such as the Moon, when you look from the ground and not from the centre of the Earth.
- **Refraction:** the bending of light by the air. It makes a body look a little higher than it is.
- **Twilight:** the time before sunrise and after sunset when the sky is not yet dark. Civil, nautical and astronomical twilight are three levels of darkness.
- **Elongation:** the angle in the sky between the Sun and the Moon.
- **Phase angle:** the angle Sun-Moon-Earth, seen from the Moon. It is zero at full Moon.
- **Astronomical unit (AU):** the average distance from the Earth to the Sun. It is about 149.6 million kilometres.

## Accuracy

The Sun is correct to about 0.01 degree. The Moon is correct to about 10 arcseconds. These are the errors of the models.
The tests of this repository compared the results of the WebAssembly module with the results of the native Rust build, row by row, under Node.
The largest difference is zero: every result has the same bits as the native build.
These tests show agreement with the stated models.
No one measured the accuracy against a real ephemeris (a table of measured body positions).

## Release notes

Newest first. Only changes that a user of this language can see are listed.
The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-sky/blob/main/CHANGELOG.md).

- **Not yet released:** plain-language page for every function, with examples.
- **0.1.1 (2026-12-11):** first release on npm. A WebAssembly module with a JavaScript wrapper. It gives the 27 functions of the Rust crate.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-sky/issues).

## Technical notes

This part is for maintainers.

- The `.wasm` file has a small ABI (the call interface of the module). The exports are `rm_sky_wasm_args`, `rm_sky_wasm_call`, `rm_sky_wasm_result_ptr`, `rm_sky_wasm_result_len`, `rm_sky_wasm_detail_ptr`, `rm_sky_wasm_function_count`, `rm_sky_wasm_function_name`, `rm_sky_wasm_kind_name` and `rm_sky_wasm_version`. The type `WasmExports` in `sky.d.ts` lists them.
- `sky.f64` is the numeric interface. It has snake_case names, radians and Julian days. Flags and kinds are numbers. An absent daily event is `NaN` with a zero `has_*` flag. `f64` has the calculation members above, except `riseTransitSet`.
- `sky.f64` also has these functions, which have no camelCase member: `equatorial_to_ecliptic`, `horizontal_to_equatorial`, `parallactic_angle`, `precess_equatorial`, `equatorial_to_galactic`, `galactic_to_equatorial`, `day_of_week`, `day_of_year`, `jd_from_unix`, `unix_from_jd`, `gregorian_easter`, `equation_of_time`, `sun_hour_angle`, `sun_horizontal`, `next_solar_longitude`, `equinox_solstice`, `moon_topocentric`, `moon_horizontal`, `next_moon_apsis`, `next_moon_node`, `next_lunar_eclipse`, `next_solar_eclipse` and `lunar_shadow_radii`.
- Build the module from a checkout with `wasm/build-npm.sh`. It copies `sky.wasm` and the licence files into `wasm/js/`. A built `.wasm` is never committed.
- Tests: `node --test wasm/tests/` runs the page tests, the type check, the package check and the replay of the test rows through the module. Read [docs/wasm.md](https://github.com/ricemath/ricemath-sky/blob/main/docs/wasm.md) for the units, the errors and the tests.
- The page test `wasm/tests/readme.mjs` extracts each example of this page, runs it on the packed package and compares its output with the block after it.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
