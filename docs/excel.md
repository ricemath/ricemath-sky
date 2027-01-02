# ricemath-sky, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-sky/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sky/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sky/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sky/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sky/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-sky/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-sky/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sky/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sky/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sky/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sky/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sky/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sky/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sky/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sky/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sky/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sky/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sky/blob/main/vb/README.md)

`ricemath-sky` is a library of astronomy math. A library is a set of ready-made functions. You give it a date, a place on Earth, or the position of a star. It gives you back an answer that you can use. In Excel, each function is a worksheet function in the namespace `SKY`, for example `=SKY.JULIAN_DAY(2024, 6, 21)`.

The library answers everyday questions about the sky. When does the Sun rise at my house? When does it get dark? Is the Moon full tonight? How high is the Moon above the horizon now? It reads no data file and needs no network. It gives the same answer on every computer. The Sun is correct to about 0.01 degree. The Moon is correct to about 10 arcseconds.

## Install

Excel has two routes. Both give the same function names `SKY.<NAME>`. Load only one of them in a workbook.

- **Office add-in (Office.js).** Choose it for Excel on the web, on Mac or on Windows. It runs a WebAssembly module in a web page that you host. It needs a web server with HTTPS. It has all 54 functions that are below.
- **XLL add-in.** Choose it for 64-bit Excel for Windows (desktop). It needs no web server and is faster for large sheets. It is not signed. It has fewer functions than the Office add-in. See [the XLL page](https://github.com/ricemath/ricemath-sky/blob/main/docs/excel-xll.md) for its steps and its function table.

Neither add-in is in a store or a package registry. You build it from a checkout of the repository. Do these steps by hand on your computer for the Office add-in. You need Node.js 22.6 or later and the Rust toolchain with the `wasm32-unknown-unknown` target:

1. Build the WebAssembly module (`cargo build --release --target wasm32-unknown-unknown -p ricemath-sky-wasm`) and copy it to `target/wasm/ricemath_sky_wasm.wasm`.
2. Build the add-in files: `node excel/tools/addin.mjs build target/excel/dist`.
3. Serve `target/excel/dist` over HTTPS on `localhost:3000`, with a certificate that Excel trusts.
4. In Excel choose Insert > Add-ins > Upload My Add-in and select the manifest of the output folder.
5. Type a formula such as `=SKY.JULIAN_DAY(2024, 6, 21)`.

There is no import line. The functions are ready in every cell after the add-in loads. The URLs in the manifest are placeholders: change them to your own server.

## Quick start

A formula is a call. Type it in a cell. A function that gives several values gives one row: enter it as a dynamic array (spill) or pick one value with `INDEX`.

**Example:** `=SKY.JULIAN_DAY(2024, 6, 21)`

```text
2460482.5
```

An input that is outside its limits gives a cell error. Month 13 does not exist:

**Error example:** `=SKY.JULIAN_DAY(2024, 13, 1)`

```text
#NUM!: invalid_input (code 513): month: must be in 1 ..= 12
```

## Functions

Every function has the Excel name `SKY.<NAME>`. Click a name to go to its section. All inputs and results are numbers. A cell with text or a date is not converted: a date cell is a serial number, not a Julian day. Use `JULIAN_DAY` to make a Julian day.

Words to know: a **Julian day** is one number that counts days, with a fraction for the time of day. **J2000.0** is the Julian day 2451545.0 (noon, 1 January 2000). **UT1** is a time scale that follows the turning of the Earth. **TT** is a smooth time scale with equal seconds. **Delta T** is TT minus UT1, in seconds. Angles are in radians (a half circle is about 3.14159). Longitude is positive east. Latitude is in [-pi/2, pi/2]. Distances are in km, heights in metres, pressure in hPa and temperature in degrees C. An absent rise, transit or set is `NaN` with its flag `0`.

Most Julian-day inputs must be within 365250 days of 2451545 (about the years 1000 to 3000).

Not in this language: rise_transit_set, next_apsis_search and planet_transit_search (each needs a function as an input, and a cell cannot hold a function; for rise and set use `SUN_RISE_SET`, `MOON_RISE_SET` and `TWILIGHT`).

| Function | Arguments | Result |
|---|---|---|
| [`SUN_TIMES`](#sun_times) | year, month, day, UTC offset hours, latitude degrees, longitude degrees | row: nine hours, nine flags, day length, kind, delta T |
| [`MEAN_OBLIQUITY`](#mean_obliquity) | jd_tt (TT Julian day, within 365250 days of 2451545) | obliquity, radians |
| [`NUTATION`](#nutation) | jd_tt | row: longitude, obliquity (radians) |
| [`ECLIPTIC_TO_EQUATORIAL`](#ecliptic_to_equatorial) | longitude, latitude, obliquity (radians; latitude and obliquity in [-pi/2, pi/2]) | row: right_ascension, declination |
| [`EQUATORIAL_TO_ECLIPTIC`](#equatorial_to_ecliptic) | right_ascension, declination, obliquity (radians) | row: longitude, latitude |
| [`EQUATORIAL_TO_HORIZONTAL`](#equatorial_to_horizontal) | hour_angle, declination, latitude (radians) | row: azimuth, altitude |
| [`HORIZONTAL_TO_EQUATORIAL`](#horizontal_to_equatorial) | azimuth, altitude, latitude (radians) | row: hour_angle, declination |
| [`PARALLACTIC_ANGLE`](#parallactic_angle) | hour_angle, declination, latitude (radians) | angle, radians |
| [`GREENWICH_MEAN_SIDEREAL_TIME`](#greenwich_mean_sidereal_time) | jd_ut1 (UT1 Julian day, within 365250 days of 2451545) | radians in [0, 2 pi) |
| [`GREENWICH_APPARENT_SIDEREAL_TIME`](#greenwich_apparent_sidereal_time) | jd_ut1, jd_tt | radians in [0, 2 pi) |
| [`ANGULAR_SEPARATION`](#angular_separation) | ra1, dec1, ra2, dec2 (radians; declinations in [-pi/2, pi/2]) | radians in [0, pi] |
| [`PRECESS_EQUATORIAL`](#precess_equatorial) | right_ascension, declination (radians), jd_tt_from, jd_tt_to (TT Julian days) | row: right_ascension, declination |
| [`EQUATORIAL_TO_GALACTIC`](#equatorial_to_galactic) | right_ascension, declination (radians) | row: longitude, latitude |
| [`GALACTIC_TO_EQUATORIAL`](#galactic_to_equatorial) | longitude, latitude (radians) | row: right_ascension, declination |
| [`PHASE_ANGLE`](#phase_angle) | elongation (radians, [0, pi]), sun_distance_km, moon_distance_km (km, positive) | radians |
| [`ILLUMINATED_FRACTION`](#illuminated_fraction) | phase_angle (radians, [0, pi]) | fraction in [0, 1] |
| [`BRIGHT_LIMB_ANGLE`](#bright_limb_angle) | sun_right_ascension, sun_declination, moon_right_ascension, moon_declination (radians) | radians |
| [`GEOCENTRIC_OBSERVER`](#geocentric_observer) | latitude (radians), height_m (metres) | row: rho_sin, rho_cos (Earth equatorial radii) |
| [`TOPOCENTRIC_EQUATORIAL`](#topocentric_equatorial) | right_ascension, declination (radians), distance_km (km, positive), latitude (radians), height_m (metres), local_sidereal_time (radians) | row: right_ascension, declination |
| [`REFRACTION_FROM_APPARENT`](#refraction_from_apparent) | altitude (radians), pressure_hpa (hPa, positive), temperature_c (degrees C) | radians |
| [`REFRACTION_FROM_TRUE`](#refraction_from_true) | altitude (radians), pressure_hpa (hPa, positive), temperature_c (degrees C) | radians |
| [`JULIAN_DAY`](#julian_day) | year (whole, [-9999, 9999]), month (whole, [1, 12]), day (with fraction) | Julian day |
| [`CALENDAR_DATE`](#calendar_date) | jd (Julian day) | row: year, month, day (with fraction) |
| [`DELTA_T`](#delta_t) | year (decimal year) | seconds |
| [`TT_FROM_UT1`](#tt_from_ut1) | jd_ut1, delta_t (seconds) | TT Julian day |
| [`UT1_FROM_TT`](#ut1_from_tt) | jd_tt, delta_t (seconds) | UT1 Julian day |
| [`DAY_OF_WEEK`](#day_of_week) | jd (Julian day) | Sunday = 0 to Saturday = 6 |
| [`DAY_OF_YEAR`](#day_of_year) | year (whole), month (whole, [1, 12]), day (whole, [1, 31]) | ordinal day in [1, 366] |
| [`GREGORIAN_EASTER`](#gregorian_easter) | year (whole, [-9999, 9999]) | row: month, day |
| [`JD_FROM_UNIX`](#jd_from_unix) | seconds (Unix time) | Julian day |
| [`UNIX_FROM_JD`](#unix_from_jd) | jd (Julian day) | Unix time, seconds |
| [`MOON_POSITION`](#moon_position) | jd_tt | row: longitude, latitude, distance (km), parallax, apparent_longitude, right_ascension, declination |
| [`MOON_TOPOCENTRIC`](#moon_topocentric) | jd_ut1, delta_t (seconds), latitude, longitude (radians, east positive), height_m (metres) | row: right_ascension, declination |
| [`MOON_HORIZONTAL`](#moon_horizontal) | jd_ut1, delta_t, latitude, longitude, height_m | row: azimuth, altitude |
| [`MOON_RISE_SET`](#moon_rise_set) | jd_ut1_start (UT1 Julian day of the day start), delta_t, latitude, longitude | row: rise, transit, set (UT1 Julian days), has_rise, has_transit, has_set (1 or 0) |
| [`SUN_POSITION`](#sun_position) | jd_tt | row: true_longitude, apparent_longitude, distance (km), right_ascension, declination |
| [`EQUATION_OF_TIME`](#equation_of_time) | jd_tt | radians |
| [`SUN_HOUR_ANGLE`](#sun_hour_angle) | jd_ut1, delta_t, longitude (radians, east positive) | radians |
| [`SUN_HORIZONTAL`](#sun_horizontal) | jd_ut1, delta_t, latitude, longitude | row: azimuth, altitude |
| [`MOON_ILLUMINATION`](#moon_illumination) | jd_tt | row: elongation, phase_angle (radians), illuminated_fraction |
| [`NEXT_MOON_QUARTER`](#next_moon_quarter) | jd_tt | row: quarter (0 new, 1 first, 2 full, 3 last), jd_tt |
| [`NEXT_APSIS_KEPLER`](#next_apsis_kepler) | jd_tt, apsis, epoch_jd_tt, mean_anomaly, mean_motion, semi_major_axis, eccentricity | row: jd_tt, distance (au) |
| [`NEXT_MOON_APSIS`](#next_moon_apsis) | jd_tt | row: perigee (1 or 0), jd_tt, distance (km) |
| [`NEXT_MOON_NODE`](#next_moon_node) | jd_tt | row: ascending (1 or 0), jd_tt |
| [`LUNAR_SHADOW_RADII`](#lunar_shadow_radii) | jd_tt | row: umbra, penumbra (radians) |
| [`NEXT_LUNAR_ECLIPSE`](#next_lunar_eclipse) | jd_tt | row: kind, jd_tt, separation (radians), umbral_magnitude, penumbral_magnitude |
| [`NEXT_SOLAR_ECLIPSE`](#next_solar_eclipse) | jd_tt | row: kind, jd_tt, axis_distance |
| [`LOCAL_SOLAR_ECLIPSE`](#local_solar_eclipse) | jd_tt, delta_t, latitude, longitude, height_m | row of 16: flags, kind, maximum, magnitude, contacts |
| [`SUN_RISE_SET`](#sun_rise_set) | jd_ut1_start, delta_t, latitude, longitude | row: rise, transit, set, has_rise, has_transit, has_set |
| [`TWILIGHT`](#twilight) | jd_ut1_start, delta_t, latitude, longitude, kind (0 civil, 1 nautical, 2 astronomical) | row: rise, transit, set, has_rise, has_transit, has_set |
| [`NEXT_SOLAR_LONGITUDE`](#next_solar_longitude) | jd_tt, longitude (radians) | TT Julian day |
| [`EQUINOX_SOLSTICE`](#equinox_solstice) | year (whole), k (0 March equinox, 1 June solstice, 2 September equinox, 3 December solstice) | TT Julian day |
| [`MEAN_OBLIQUITY_BATCH`](#mean_obliquity_batch) | jd_tt (ranges) | rows: obliquity in radians, index of the first invalid input, its error code |
| [`GREENWICH_MEAN_SIDEREAL_TIME_BATCH`](#greenwich_mean_sidereal_time_batch) | jd_ut1 (ranges) | rows: sidereal time in radians, index of the first invalid input, its error code |
| [`ILLUMINATED_FRACTION_BATCH`](#illuminated_fraction_batch) | phase_angle (ranges) | rows: illuminated fraction, index of the first invalid input, its error code |
| [`TT_FROM_UT1_BATCH`](#tt_from_ut1_batch) | jd_ut1, delta_t (ranges) | rows: TT Julian day, index of the first invalid input, its error code |
| [`UT1_FROM_TT_BATCH`](#ut1_from_tt_batch) | jd_tt, delta_t (ranges) | rows: UT1 Julian day, index of the first invalid input, its error code |

### `MEAN_OBLIQUITY`

- **In plain words:** Tells you the tilt of the Earth's axis at a given time. You need it to change between ecliptic and equatorial coordinates.

- **Call:** `=SKY.MEAN_OBLIQUITY(jd_tt)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | number | days | TT Julian day | finite and within 365250 days of J2000.0 (2451545) |

- **Result:** One number. Mean obliquity in radians.
- **Errors:** `#NUM!` when `jd_tt` is not a number, or it is more than 365250 days from J2000.0. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.MEAN_OBLIQUITY(2460482.5)`

```text
0.409037266757
```

- **Method:** It evaluates a polynomial in time that gives the slow change of the tilt.

### `NUTATION`

- **In plain words:** Tells you how much the Earth's axis wobbles at a given time. You need it when you want sky positions that are exact to a few arcseconds.

- **Call:** `=SKY.NUTATION(jd_tt)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | number | days | TT Julian day | finite and within 365250 days of J2000.0 (2451545) |

- **Result:** One row of numbers (a spill range or `INDEX`). One row [longitude, obliquity], both corrections in radians.
- **Errors:** `#NUM!` when `jd_tt` is not a number, or it is more than 365250 days from J2000.0. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.NUTATION(2460482.5)`

```text
-0.0000169668205513 | 0.0000400340243631
```

- **Method:** It adds the terms of a short series of the wobble.

### `ECLIPTIC_TO_EQUATORIAL`

- **In plain words:** Changes a place on the sky from ecliptic coordinates to right ascension and declination. You need it when a position comes as a longitude along the Sun's path.

- **Call:** `=SKY.ECLIPTIC_TO_EQUATORIAL(longitude, latitude, obliquity)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `longitude` | number | radians | Ecliptic longitude in radians | finite |
| `latitude` | number | radians | Ecliptic latitude in radians | finite and in [-pi/2, pi/2] |
| `obliquity` | number | radians | Obliquity in radians | finite and in [-pi/2, pi/2] |

- **Result:** One row of numbers (a spill range or `INDEX`). One row [right_ascension, declination] in radians; right ascension in [0, 2 pi), declination in [-pi/2, pi/2].
- **Errors:** `#NUM!` when an input is not a number, `latitude` is outside -pi/2 to pi/2, or `obliquity` is outside -pi/2 to pi/2. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.ECLIPTIC_TO_EQUATORIAL(1, 0.1, 0.40909)`

```text
0.935024742298 | 0.438563185828
```

- **Method:** It turns the coordinates about the axis by the angle of the tilt.

### `EQUATORIAL_TO_ECLIPTIC`

- **In plain words:** Turns a place on the sky from equatorial coordinates (right ascension and declination) into ecliptic coordinates (longitude and latitude). It is the reverse of `ECLIPTIC_TO_EQUATORIAL`.

- **Call:** `=SKY.EQUATORIAL_TO_ECLIPTIC(right_ascension, declination, obliquity)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `right_ascension` | number | radians | Right ascension in radians | finite |
| `declination` | number | radians | Declination in radians | finite and in [-pi/2, pi/2] |
| `obliquity` | number | radians | Obliquity in radians | finite and in [-pi/2, pi/2] |

- **Result:** One row of numbers (a spill range or `INDEX`). One row [longitude, latitude] in radians; longitude in [0, 2 pi), latitude in [-pi/2, pi/2].
- **Errors:** `#NUM!` when an input is not a finite number or is outside the limits in the table. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.EQUATORIAL_TO_ECLIPTIC(1, 0.3, 0.40909)`

```text
1.02770852947 | -0.048650559885
```

- **Method:** The Rust function `equatorial_to_ecliptic` computes it. The add-in passes your numbers to that function.

### `EQUATORIAL_TO_HORIZONTAL`

- **In plain words:** Tells you where in your own sky a body is: its compass direction and its height above the horizon. You need it to point a telescope or to know if a body is up.

- **Call:** `=SKY.EQUATORIAL_TO_HORIZONTAL(hour_angle, declination, latitude)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hour_angle` | number | radians | Hour angle in radians | finite |
| `declination` | number | radians | Declination in radians | finite and in [-pi/2, pi/2] |
| `latitude` | number | radians | Geodetic latitude in radians | finite and in [-pi/2, pi/2] |

- **Result:** One row of numbers (a spill range or `INDEX`). One row [azimuth, altitude] in radians; azimuth in [0, 2 pi), altitude in [-pi/2, pi/2].
- **Errors:** `#NUM!` when an input is not a number, or `declination` or `latitude` is outside -pi/2 to pi/2. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.EQUATORIAL_TO_HORIZONTAL(0.5, 0.2, 0.69689)`

```text
4.0075248139 | 0.906037762365
```

- **Method:** It turns the equatorial coordinates into the local frame of the observer with spherical trigonometry.

### `HORIZONTAL_TO_EQUATORIAL`

- **In plain words:** Turns a direction as you see it from the ground (azimuth and altitude) into hour angle and declination. It is the reverse of `EQUATORIAL_TO_HORIZONTAL`.

- **Call:** `=SKY.HORIZONTAL_TO_EQUATORIAL(azimuth, altitude, latitude)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `azimuth` | number | radians | Azimuth in radians | finite |
| `altitude` | number | radians | Altitude in radians | finite and in [-pi/2, pi/2] |
| `latitude` | number | radians | Geodetic latitude in radians | finite and in [-pi/2, pi/2] |

- **Result:** One row of numbers (a spill range or `INDEX`). One row [hour_angle, declination] in radians; declination in [-pi/2, pi/2].
- **Errors:** `#NUM!` when an input is not a finite number or is outside the limits in the table. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.HORIZONTAL_TO_EQUATORIAL(1, 0.5, 0.69689)`

```text
4.79791336806 | 0.735985957332
```

- **Method:** The Rust function `horizontal_to_equatorial` computes it. The add-in passes your numbers to that function.

### `PARALLACTIC_ANGLE`

- **In plain words:** Gives the angle between the direction to the north pole of the sky and the direction straight up, as seen at the body. It tells you how the sky is turned for an observer.

- **Call:** `=SKY.PARALLACTIC_ANGLE(hour_angle, declination, latitude)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hour_angle` | number | radians | Hour angle in radians | finite |
| `declination` | number | radians | Declination in radians | finite and in [-pi/2, pi/2] |
| `latitude` | number | radians | Geodetic latitude in radians | finite and in [-pi/2, pi/2] |

- **Result:** One number. Parallactic angle in radians.
- **Errors:** `#NUM!` when an input is not a finite number or is outside the limits in the table. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.PARALLACTIC_ANGLE(0.5, 0.2, 0.69689)`

```text
0.638489516103
```

- **Method:** The Rust function `parallactic_angle` computes it. The add-in passes your numbers to that function.

### `GREENWICH_MEAN_SIDEREAL_TIME`

- **In plain words:** Tells you which part of the sky is on the meridian at Greenwich, in star time. You need it to find the hour angle of a body.

- **Call:** `=SKY.GREENWICH_MEAN_SIDEREAL_TIME(jd_ut1)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_ut1` | number | days | UT1 Julian day | finite and within 365250 days of J2000.0 (2451545) |

- **Result:** One number. Greenwich mean sidereal time in radians, in [0, 2 pi).
- **Errors:** `#NUM!` when `jd_ut1` is not a number, or it is more than 365250 days from J2000.0. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.GREENWICH_MEAN_SIDEREAL_TIME(2460482.5)`

```text
4.70687335274
```

- **Method:** It evaluates a polynomial in time that gives the angle of the Earth.

### `GREENWICH_APPARENT_SIDEREAL_TIME`

- **In plain words:** Tells you the star time at Greenwich with the wobble of the axis included. Use it when you need the most exact answer.

- **Call:** `=SKY.GREENWICH_APPARENT_SIDEREAL_TIME(jd_ut1, jd_tt)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_ut1` | number | days | UT1 Julian day | finite and within 365250 days of J2000.0 (2451545) |
| `jd_tt` | number | days | TT Julian day | finite and within 365250 days of J2000.0 (2451545) |

- **Result:** One number. Greenwich apparent sidereal time in radians, in [0, 2 pi).
- **Errors:** `#NUM!` when `jd_ut1` or `jd_tt` is not a number, or is more than 365250 days from J2000.0. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.GREENWICH_APPARENT_SIDEREAL_TIME(2460482.5, 2460482.5008)`

```text
4.70685778646
```

- **Method:** It adds the effect of the nutation to the mean sidereal time.

### `ANGULAR_SEPARATION`

- **In plain words:** Tells you how far apart two points on the sky are, as an angle. You need it to ask if two bodies are close.

- **Call:** `=SKY.ANGULAR_SEPARATION(ra1, dec1, ra2, dec2)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra1` | number | radians | Right ascension in radians | finite |
| `dec1` | number | radians | Declination in radians | finite and in [-pi/2, pi/2] |
| `ra2` | number | radians | Right ascension in radians | finite |
| `dec2` | number | radians | Declination in radians | finite and in [-pi/2, pi/2] |

- **Result:** One number. Separation in radians, in [0, pi].
- **Errors:** `#NUM!` when an input is not a number, or a declination is outside -pi/2 to pi/2. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.ANGULAR_SEPARATION(1, 0.2, 1.1, 0.25)`

```text
0.109542455877
```

- **Method:** It uses a formula of spherical trigonometry that stays exact for very small angles.

### `PRECESS_EQUATORIAL`

- **In plain words:** Moves a place on the sky from the equator and equinox of one date to those of another date. The Earth's axis turns slowly, so star positions in a catalogue need this change.

- **Call:** `=SKY.PRECESS_EQUATORIAL(right_ascension, declination, jd_tt_from, jd_tt_to)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `right_ascension` | number | radians | Right ascension in radians | finite |
| `declination` | number | radians | Declination in radians | finite and in [-pi/2, pi/2] |
| `jd_tt_from` | number | days | Start TT Julian day | finite and within 365250 days of J2000.0 (2451545) |
| `jd_tt_to` | number | days | End TT Julian day | finite and within 365250 days of J2000.0 (2451545) |

- **Result:** One row of numbers (a spill range or `INDEX`). One row [right_ascension, declination] in radians; right ascension in [0, 2 pi).
- **Errors:** `#NUM!` when an input is not a finite number or is outside the limits in the table. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.PRECESS_EQUATORIAL(1, 0.2, 2451545, 2460482.5)`

```text
1.00587987894 | 0.201278747295
```

- **Method:** The Rust function `precess_equatorial` computes it. The add-in passes your numbers to that function.

### `EQUATORIAL_TO_GALACTIC`

- **In plain words:** Turns right ascension and declination into galactic longitude and latitude. Galactic coordinates follow the plane of our galaxy.

- **Call:** `=SKY.EQUATORIAL_TO_GALACTIC(right_ascension, declination)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `right_ascension` | number | radians | Right ascension in radians | finite |
| `declination` | number | radians | Declination in radians | finite and in [-pi/2, pi/2] |

- **Result:** One row of numbers (a spill range or `INDEX`). One row [longitude, latitude] in radians; longitude in [0, 2 pi).
- **Errors:** `#NUM!` when an input is not a finite number or is outside the limits in the table. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.EQUATORIAL_TO_GALACTIC(1, 0.2)`

```text
3.09054389955 | -0.561221009538
```

- **Method:** The Rust function `equatorial_to_galactic` computes it. The add-in passes your numbers to that function.

### `GALACTIC_TO_EQUATORIAL`

- **In plain words:** Turns galactic longitude and latitude into right ascension and declination. It is the reverse of `EQUATORIAL_TO_GALACTIC`.

- **Call:** `=SKY.GALACTIC_TO_EQUATORIAL(longitude, latitude)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `longitude` | number | radians | Galactic longitude in radians | finite |
| `latitude` | number | radians | Galactic latitude in radians | finite and in [-pi/2, pi/2] |

- **Result:** One row of numbers (a spill range or `INDEX`). One row [right_ascension, declination] in radians; right ascension in [0, 2 pi).
- **Errors:** `#NUM!` when an input is not a finite number or is outside the limits in the table. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.GALACTIC_TO_EQUATORIAL(2, 0.3)`

```text
5.81791923017 | 1.35125881136
```

- **Method:** The Rust function `galactic_to_equatorial` computes it. The add-in passes your numbers to that function.

### `PHASE_ANGLE`

- **In plain words:** Tells you the angle Sun-Moon-Earth, seen from the Moon. It is small when the Moon looks full and large when it looks new.

- **Call:** `=SKY.PHASE_ANGLE(elongation, sun_distance_km, moon_distance_km)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elongation` | number | radians | Elongation of the Moon from the Sun in radians | finite and in [0, pi] |
| `sun_distance_km` | number | km | Distance of the Sun in km | finite and positive |
| `moon_distance_km` | number | km | Distance of the Moon in km | finite and positive |

- **Result:** One number. Phase angle in radians.
- **Errors:** `#NUM!` when an input is not a number, `elongation` is outside 0 to pi, or a distance is not above 0. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.PHASE_ANGLE(2.5, 149597870.7, 384400)`

```text
0.640058006731
```

- **Method:** It solves the triangle Earth-Moon-Sun.

### `ILLUMINATED_FRACTION`

- **In plain words:** Tells you how much of the Moon's face is lit, from 0 (dark) to 1 (fully lit). You need it to draw the Moon or to say how bright the night is.

- **Call:** `=SKY.ILLUMINATED_FRACTION(phase_angle)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `phase_angle` | number | radians | Phase angle in radians | finite and in [0, pi] |

- **Result:** One number. Illuminated fraction of the disc, in [0, 1].
- **Errors:** `#NUM!` when `phase_angle` is not a number, or it is outside 0 to pi. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.ILLUMINATED_FRACTION(1)`

```text
0.770151152934
```

- **Method:** It evaluates (1 + cos of the phase angle) divided by 2.

### `BRIGHT_LIMB_ANGLE`

- **In plain words:** Tells you which way the lit edge of the Moon points in the sky. You need it to draw the Moon with the right tilt.

- **Call:** `=SKY.BRIGHT_LIMB_ANGLE(sun_right_ascension, sun_declination, moon_right_ascension, moon_declination)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sun_right_ascension` | number | radians | Right ascension of the Sun in radians | finite |
| `sun_declination` | number | radians | Declination of the Sun in radians | finite and in [-pi/2, pi/2] |
| `moon_right_ascension` | number | radians | Right ascension of the Moon in radians | finite |
| `moon_declination` | number | radians | Declination of the Moon in radians | finite and in [-pi/2, pi/2] |

- **Result:** One number. Position angle of the bright limb in radians.
- **Errors:** `#NUM!` when an input is not a number, or a declination is outside -pi/2 to pi/2. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.BRIGHT_LIMB_ANGLE(1.5, 0.2, 1.6, 0.1)`

```text
5.51029537694
```

- **Method:** It uses a formula of spherical trigonometry on the positions of the Sun and the Moon.

### `GEOCENTRIC_OBSERVER`

- **In plain words:** Tells you where an observer stands, as seen from the centre of the Earth. The Earth is a little flat, so this takes more than the latitude. You need it before `topocentric_equatorial`.

- **Call:** `=SKY.GEOCENTRIC_OBSERVER(latitude, height_m)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `latitude` | number | radians | Geodetic latitude in radians | finite and in [-pi/2, pi/2] |
| `height_m` | number | metres | Height above the ellipsoid in metres | finite |

- **Result:** One row of numbers (a spill range or `INDEX`). One row [rho_sin, rho_cos], unitless in Earth equatorial radii.
- **Errors:** `#NUM!` when an input is not a number, `latitude` is outside -pi/2 to pi/2, or `height_m` is outside -10000 to 100000. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.GEOCENTRIC_OBSERVER(0.69689, 1600)`

```text
0.638581145677 | 0.76809395045
```

- **Method:** It uses the flattened shape of the Earth to find the distances from the equator plane and from the polar axis.

### `TOPOCENTRIC_EQUATORIAL`

- **In plain words:** Tells you where a near body, such as the Moon, appears from your place, and not from the centre of the Earth. You need it when a body is close enough that your position matters.

- **Call:** `=SKY.TOPOCENTRIC_EQUATORIAL(right_ascension, declination, distance_km, latitude, height_m, local_sidereal_time)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `right_ascension` | number | radians | Right ascension in radians | finite |
| `declination` | number | radians | Declination in radians | finite and in [-pi/2, pi/2] |
| `distance_km` | number | km | Distance of the body in km | finite and positive |
| `latitude` | number | radians | Geodetic latitude in radians | finite and in [-pi/2, pi/2] |
| `height_m` | number | metres | Height above the ellipsoid in metres | finite |
| `local_sidereal_time` | number | radians | Local sidereal time in radians | finite |

- **Result:** One row of numbers (a spill range or `INDEX`). One row [right_ascension, declination] in radians; right ascension in [0, 2 pi).
- **Errors:** `#NUM!` when an input is not a number or is outside its range. The error names the first input that fails. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.TOPOCENTRIC_EQUATORIAL(1, 0.2, 384400, 0.69689, 1600, 0.5)`

```text
1.00630622493 | 0.191725979211
```

- **Method:** It subtracts the parallax shift that the position of the observer causes.

### `REFRACTION_FROM_APPARENT`

- **In plain words:** Tells you how much the air lifts a body that you see at a given height. Use it to find the true height from the height that you see.

- **Call:** `=SKY.REFRACTION_FROM_APPARENT(altitude, pressure_hpa, temperature_c)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | number | radians | Altitude in radians | finite and in [-pi/2, pi/2] |
| `pressure_hpa` | number | hPa | Pressure in hPa | finite and positive |
| `temperature_c` | number | degrees C | Temperature in degrees Celsius | finite |

- **Result:** One number. Refraction in radians.
- **Errors:** `#NUM!` when an input is not a number, `altitude` is outside its range, `pressure_hpa` is below 0, or `temperature_c` is not above -273. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.REFRACTION_FROM_APPARENT(0.1, 1013.25, 10)`

```text
0.00258083914699
```

- **Method:** It uses an empirical formula for the bending of light, scaled for pressure and temperature.

### `REFRACTION_FROM_TRUE`

- **In plain words:** Tells you how much the air lifts a body at a given true height. Use it to find the height that you will see from the true height.

- **Call:** `=SKY.REFRACTION_FROM_TRUE(altitude, pressure_hpa, temperature_c)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | number | radians | Altitude in radians | finite and in [-pi/2, pi/2] |
| `pressure_hpa` | number | hPa | Pressure in hPa | finite and positive |
| `temperature_c` | number | degrees C | Temperature in degrees Celsius | finite |

- **Result:** One number. Refraction in radians.
- **Errors:** `#NUM!` when an input is not a number, `altitude` is outside its range, `pressure_hpa` is below 0, or `temperature_c` is not above -273. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.REFRACTION_FROM_TRUE(0.1, 1013.25, 10)`

```text
0.00254159786315
```

- **Method:** It uses an empirical formula for the bending of light, scaled for pressure and temperature.

### `JULIAN_DAY`

- **In plain words:** Turns a calendar date into a Julian day number. You need it when you want to do math with dates. Use it first, before most other functions.

- **Call:** `=SKY.JULIAN_DAY(year, month, day)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `year` | number | none | Astronomical year | a whole number in [-9999, 9999] |
| `month` | number | none | Month | a whole number in [1, 12] |
| `day` | number | none | Day of the month | with fraction, finite |

- **Result:** One number. Julian day, in days.
- **Errors:** `#NUM!` when the year is outside -9999 to 9999, the month is outside 1 to 12, or the day is not a number or is outside the days of that month. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.JULIAN_DAY(2024, 6, 21)`

```text
2460482.5
```

- **Method:** It counts the days with the rules of the Gregorian calendar, which the library also uses for years before 1582.

### `CALENDAR_DATE`

- **In plain words:** Turns a Julian day number back into a calendar date. You need it to show a result to a person.

- **Call:** `=SKY.CALENDAR_DATE(jd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd` | number | days | Julian day | finite and in the calendar range |

- **Result:** One row of numbers (a spill range or `INDEX`). One row [year, month, day]; day carries the fraction.
- **Errors:** `#NUM!` when `jd` is not a number, or it is outside the years -9999 to 9999. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.CALENDAR_DATE(2460482.5)`

```text
2024 | 6 | 21
```

- **Method:** It reverses the day count of `julian_day`.

### `DELTA_T`

- **In plain words:** Tells you how much the Earth's turning differs from a perfect clock in a given year. You need it for the time functions and for sunrise and moonrise.

- **Call:** `=SKY.DELTA_T(year)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `year` | number | years | Decimal year | finite |

- **Result:** One number. Delta T (TT minus UT1) in seconds.
- **Errors:** `#NUM!` when `year` is not a number, or it is outside -9999 to 9999. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.DELTA_T(2024.5)`

```text
74.16796225
```

- **Method:** It uses a fixed rule that is stated in the crate documentation. It is an estimate, and it is less sure for years far from today.

### `TT_FROM_UT1`

- **In plain words:** Changes a time on the Earth-turning scale (UT1) to the smooth scale (TT). You need it when you have a clock time and a function asks for TT.

- **Call:** `=SKY.TT_FROM_UT1(jd_ut1, delta_t)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_ut1` | number | days | UT1 Julian day | finite and within 365250 days of J2000.0 (2451545) |
| `delta_t` | number | seconds | Delta T in seconds | finite |

- **Result:** One number. TT Julian day, in days.
- **Errors:** `#NUM!` when `jd_ut1` is not a number, or `delta_t` is not a number or is larger than 1000000 seconds in size. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.TT_FROM_UT1(2460482.5, 69.2)`

```text
2460482.5008
```

- **Method:** It adds `delta_t`, changed to days, to the Julian day.

### `UT1_FROM_TT`

- **In plain words:** Changes a time on the smooth scale (TT) to the Earth-turning scale (UT1). You need it to go back from an astronomy time to a clock time.

- **Call:** `=SKY.UT1_FROM_TT(jd_tt, delta_t)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | number | days | TT Julian day | finite and within 365250 days of J2000.0 (2451545) |
| `delta_t` | number | seconds | Delta T in seconds | finite |

- **Result:** One number. UT1 Julian day, in days.
- **Errors:** `#NUM!` when `jd_tt` is not a number, or `delta_t` is not a number or is larger than 1000000 seconds in size. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.UT1_FROM_TT(2460482.5, 69.2)`

```text
2460482.4992
```

- **Method:** It subtracts `delta_t`, changed to days, from the Julian day.

### `DAY_OF_WEEK`

- **In plain words:** Gives the day of the week for a Julian day. Sunday is 0 and Saturday is 6.

- **Call:** `=SKY.DAY_OF_WEEK(jd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd` | number | days | Julian day | finite and in the calendar range |

- **Result:** One number. Weekday, Sunday = 0 through Saturday = 6.
- **Errors:** `#NUM!` when an input is not a finite number or is outside the limits in the table. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.DAY_OF_WEEK(2460482.5)`

```text
5
```

- **Method:** The Rust function `day_of_week` computes it. The add-in passes your numbers to that function.

### `DAY_OF_YEAR`

- **In plain words:** Gives the number of the day in the year for a calendar date. 1 January is day 1.

- **Call:** `=SKY.DAY_OF_YEAR(year, month, day)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `year` | number | none | Astronomical year | a whole number in [-9999, 9999] |
| `month` | number | none | Month | a whole number in [1, 12] |
| `day` | number | none | Day of the month | a whole number in [1, 31] |

- **Result:** One number. Ordinal day in [1, 366].
- **Errors:** `#NUM!` when an input is not a finite number or is outside the limits in the table. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.DAY_OF_YEAR(2024, 6, 21)`

```text
173
```

- **Method:** The Rust function `day_of_year` computes it. The add-in passes your numbers to that function.

### `GREGORIAN_EASTER`

- **In plain words:** Gives the month and the day of Easter Sunday of a year in the Gregorian calendar.

- **Call:** `=SKY.GREGORIAN_EASTER(year)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `year` | number | none | Astronomical year | a whole number in [-9999, 9999] |

- **Result:** One row of numbers (a spill range or `INDEX`). One row [month, day].
- **Errors:** `#NUM!` when an input is not a finite number or is outside the limits in the table. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.GREGORIAN_EASTER(2024)`

```text
3 | 31
```

- **Method:** The Rust function `gregorian_easter` computes it. The add-in passes your numbers to that function.

### `JD_FROM_UNIX`

- **In plain words:** Turns Unix time (seconds since 1 January 1970) into a Julian day.

- **Call:** `=SKY.JD_FROM_UNIX(seconds)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `seconds` | number | seconds | Unix time in seconds | finite |

- **Result:** One number. Julian day, in days.
- **Errors:** `#NUM!` when an input is not a finite number or is outside the limits in the table. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.JD_FROM_UNIX(1718928000)`

```text
2460482.5
```

- **Method:** The Rust function `jd_from_unix` computes it. The add-in passes your numbers to that function.

### `UNIX_FROM_JD`

- **In plain words:** Turns a Julian day into Unix time (seconds since 1 January 1970).

- **Call:** `=SKY.UNIX_FROM_JD(jd)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd` | number | days | Julian day | finite and in the calendar range |

- **Result:** One number. Unix time in seconds.
- **Errors:** `#NUM!` when an input is not a finite number or is outside the limits in the table. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.UNIX_FROM_JD(2460482.5)`

```text
1718928000
```

- **Method:** The Rust function `unix_from_jd` computes it. The add-in passes your numbers to that function.

### `MOON_POSITION`

- **In plain words:** Tells you where the Moon is on the sky at a given time, and how far away it is. You need it for moonrise, eclipses and tides.

- **Call:** `=SKY.MOON_POSITION(jd_tt)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | number | days | TT Julian day | finite and within 365250 days of J2000.0 (2451545) |

- **Result:** One row of numbers (a spill range or `INDEX`). One row [longitude, latitude, distance, parallax, apparent_longitude, right_ascension, declination]; angles in radians, distance in km.
- **Errors:** `#NUM!` when `jd_tt` is not a number, or it is more than 365250 days from J2000.0. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.MOON_POSITION(2460482.5)`

```text
4.48673697031 | -0.0792211944293 | 384405.046708 | 0.0165929993472 | 4.48672000349 | 4.45859644839 | -0.476948226294
```

- **Method:** It sums the terms of a shortened lunar series.

### `MOON_TOPOCENTRIC`

- **In plain words:** Gives the right ascension and declination of the Moon as seen from a place on the ground, not from the centre of the Earth.

- **Call:** `=SKY.MOON_TOPOCENTRIC(jd_ut1, delta_t, latitude, longitude, height_m)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_ut1` | number | days | UT1 Julian day | finite and within 365250 days of J2000.0 (2451545) |
| `delta_t` | number | seconds | Delta T in seconds | finite |
| `latitude` | number | radians | Latitude in radians | finite and in [-pi/2, pi/2] |
| `longitude` | number | radians | Longitude in radians | finite, east positive |
| `height_m` | number | metres | Height above the ellipsoid in metres | finite |

- **Result:** One row of numbers (a spill range or `INDEX`). One row [right_ascension, declination] in radians.
- **Errors:** `#NUM!` when an input is not a finite number or is outside the limits in the table. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.MOON_TOPOCENTRIC(2460482.5, 69.2, 0.69689, -1.8326, 1600)`

```text
4.47314286374 | -0.486216786655
```

- **Method:** The Rust function `moon_topocentric` computes it. The add-in passes your numbers to that function.

### `MOON_HORIZONTAL`

- **In plain words:** Gives the azimuth and altitude of the Moon for a place and a time. It tells you where to look.

- **Call:** `=SKY.MOON_HORIZONTAL(jd_ut1, delta_t, latitude, longitude, height_m)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_ut1` | number | days | UT1 Julian day | finite and within 365250 days of J2000.0 (2451545) |
| `delta_t` | number | seconds | Delta T in seconds | finite |
| `latitude` | number | radians | Latitude in radians | finite and in [-pi/2, pi/2] |
| `longitude` | number | radians | Longitude in radians | finite, east positive |
| `height_m` | number | metres | Height above the ellipsoid in metres | finite |

- **Result:** One row of numbers (a spill range or `INDEX`). One row [azimuth, altitude] in radians.
- **Errors:** `#NUM!` when an input is not a finite number or is outside the limits in the table. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.MOON_HORIZONTAL(2460482.5, 69.2, 0.69689, -1.8326, 1600)`

```text
1.94042170459 | -0.324632809842
```

- **Method:** The Rust function `moon_horizontal` computes it. The add-in passes your numbers to that function.

### `MOON_RISE_SET`

- **In plain words:** Tells you when the Moon rises, when it is highest and when it sets on a given day at a given place. The Moon can rise late, so a day can have no moonrise.

- **Call:** `=SKY.MOON_RISE_SET(jd_ut1_start, delta_t, latitude, longitude)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_ut1_start` | number | days | UT1 Julian day of the start of the day | finite |
| `delta_t` | number | seconds | Delta T in seconds | finite |
| `latitude` | number | radians | Latitude in radians | finite and in [-pi/2, pi/2] |
| `longitude` | number | radians | Longitude in radians | finite, east positive |

- **Result:** One row of numbers (a spill range or `INDEX`). One row [rise, transit, set, has_rise, has_transit, has_set]; times are UT1 Julian days, NaN when absent; flags 1 or 0.
- **Errors:** `#NUM!` when an input is not a number or is outside its range, or the Moon state is not finite. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.MOON_RISE_SET(2460482.5, 69.2, 0.69689, -1.8326)`

```text
2460482.57735 | 2460482.76228 | 2460482.94547 | 1 | 1 | 1
```

- **Method:** It calls `rise_transit_set` with the position of the Moon.

### `SUN_POSITION`

- **In plain words:** Tells you where the Sun is on the sky at a given time. You need it for sunrise, shadows and solar panels.

- **Call:** `=SKY.SUN_POSITION(jd_tt)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | number | days | TT Julian day | finite and within 365250 days of J2000.0 (2451545) |

- **Result:** One row of numbers (a spill range or `INDEX`). One row [true_longitude, apparent_longitude, distance, right_ascension, declination]; angles in radians, distance in km.
- **Errors:** `#NUM!` when `jd_tt` is not a number, or it is more than 365250 days from J2000.0. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.SUN_POSITION(2460482.5)`

```text
1.57311630384 | 1.57299998293 | 1.01624167115 | 1.57319816579 | 0.409079955765
```

- **Method:** It sums a short series for the orbit of the Earth and corrects the result for the wobble and for the speed of light.

### `EQUATION_OF_TIME`

- **In plain words:** Gives the difference between the time of a sundial and the time of a clock that runs evenly, in radians.

- **Call:** `=SKY.EQUATION_OF_TIME(jd_tt)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | number | days | TT Julian day | finite and within 365250 days of J2000.0 (2451545) |

- **Result:** One number. Equation of time in radians.
- **Errors:** `#NUM!` when an input is not a finite number or is outside the limits in the table. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.EQUATION_OF_TIME(2460482.5)`

```text
-0.00793192507254
```

- **Method:** The Rust function `equation_of_time` computes it. The add-in passes your numbers to that function.

### `SUN_HOUR_ANGLE`

- **In plain words:** Gives the hour angle of the Sun for a time and a longitude. It is zero at solar noon.

- **Call:** `=SKY.SUN_HOUR_ANGLE(jd_ut1, delta_t, longitude)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_ut1` | number | days | UT1 Julian day | finite and within 365250 days of J2000.0 (2451545) |
| `delta_t` | number | seconds | Delta T in seconds | finite |
| `longitude` | number | radians | Longitude in radians | finite, east positive |

- **Result:** One number. Hour angle in radians.
- **Errors:** `#NUM!` when an input is not a finite number or is outside the limits in the table. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.SUN_HOUR_ANGLE(2460482.5, 69.2, -1.8326)`

```text
1.30104508149
```

- **Method:** The Rust function `sun_hour_angle` computes it. The add-in passes your numbers to that function.

### `SUN_HORIZONTAL`

- **In plain words:** Gives the azimuth and altitude of the Sun for a place and a time. It tells you where to look.

- **Call:** `=SKY.SUN_HORIZONTAL(jd_ut1, delta_t, latitude, longitude)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_ut1` | number | days | UT1 Julian day | finite and within 365250 days of J2000.0 (2451545) |
| `delta_t` | number | seconds | Delta T in seconds | finite |
| `latitude` | number | radians | Latitude in radians | finite and in [-pi/2, pi/2] |
| `longitude` | number | radians | Longitude in radians | finite, east positive |

- **Result:** One row of numbers (a spill range or `INDEX`). One row [azimuth, altitude] in radians.
- **Errors:** `#NUM!` when an input is not a finite number or is outside the limits in the table. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.SUN_HORIZONTAL(2460482.5, 69.2, 0.69689, -1.8326)`

```text
4.87831637834 | 0.458713574853
```

- **Method:** The Rust function `sun_horizontal` computes it. The add-in passes your numbers to that function.

### `MOON_ILLUMINATION`

- **In plain words:** Tells you how lit the Moon is at a given time. It gives the elongation, the phase angle and the lit fraction in one call.

- **Call:** `=SKY.MOON_ILLUMINATION(jd_tt)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | number | days | TT Julian day | finite and within 365250 days of J2000.0 (2451545) |

- **Result:** One row of numbers (a spill range or `INDEX`). One row [elongation, phase_angle, illuminated_fraction]; angles in radians, fraction in [0, 1].
- **Errors:** `#NUM!` when `jd_tt` is not a number, or it is more than 365250 days from J2000.0. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.MOON_ILLUMINATION(2460482.5)`

```text
2.9005680022 | 0.240422577304 | 0.985618720197
```

- **Method:** It finds the Sun and the Moon with `sun_position` and `moon_position`, then it finds the phase from the angle between them.

### `NEXT_MOON_QUARTER`

- **In plain words:** Tells you the next new Moon, first quarter, full Moon or last quarter after a given time, and when it happens.

- **Call:** `=SKY.NEXT_MOON_QUARTER(jd_tt)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | number | days | TT Julian day | finite and within 365250 days of J2000.0 (2451545) |

- **Result:** One row of numbers (a spill range or `INDEX`). One row [quarter, jd_tt]; quarter 0 new, 1 first, 2 full, 3 last; time is a TT Julian day.
- **Errors:** `#NUM!` when `jd_tt` is not a number, the search leaves the range, or the search finds no quarter in ten days. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.NEXT_MOON_QUARTER(2460482.5)`

```text
2 | 2460483.54808
```

- **Method:** It steps forward in time and then bisects, which means it halves the search window, until the Moon and Sun longitudes have the angle of the quarter.

### `NEXT_APSIS_KEPLER`

- **In plain words:** Finds the next perihelion or aphelion of a planet on a two-body (Kepler) orbit that you give. It ignores the pull of other planets.

- **Call:** `=SKY.NEXT_APSIS_KEPLER(jd_tt, apsis, epoch_jd_tt, mean_anomaly, mean_motion, semi_major_axis, eccentricity)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | number | days | TT Julian day, start of the search | finite and within 365250 days of J2000.0 (2451545) |
| `apsis` | number | none | 0 perihelion, 1 aphelion | 0 or 1 |
| `epoch_jd_tt` | number | days | epoch of the orbit | finite |
| `mean_anomaly` | number | radians | mean anomaly at the epoch | finite |
| `mean_motion` | number | radians per day | mean motion | positive |
| `semi_major_axis` | number | au | semi-major axis | positive |
| `eccentricity` | number | none | eccentricity | 0 to below 1 |

- **Result:** One row [jd_tt, distance]; time is a TT Julian day; distance in au.
- **Errors:** `#NUM!` when an input is outside the limits in the table. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.NEXT_APSIS_KEPLER(2460000,0,2451545,0.5,0.07,0.387,0.2)`

```text
2460065.0372 | 0.3096
```

- **Method:** The Rust function `next_apsis_kepler` computes it. The add-in passes your numbers to that function.

### `NEXT_MOON_APSIS`

- **In plain words:** Finds the next time that the Moon is closest to the Earth (perigee) or farthest from it (apogee).

- **Call:** `=SKY.NEXT_MOON_APSIS(jd_tt)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | number | days | TT Julian day | finite and within 365250 days of J2000.0 (2451545) |

- **Result:** One row of numbers (a spill range or `INDEX`). One row [perigee, jd_tt, distance]; perigee 1 or 0; time is a TT Julian day; distance in km.
- **Errors:** `#NUM!` when an input is not a finite number or is outside the limits in the table. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.NEXT_MOON_APSIS(2460482.5)`

```text
1 | 2460488.98093 | 369288.753064
```

- **Method:** The Rust function `next_moon_apsis` computes it. The add-in passes your numbers to that function.

### `NEXT_MOON_NODE`

- **In plain words:** Finds the next time that the Moon crosses the plane of the ecliptic, going north (ascending) or south (descending).

- **Call:** `=SKY.NEXT_MOON_NODE(jd_tt)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | number | days | TT Julian day | finite and within 365250 days of J2000.0 (2451545) |

- **Result:** One row of numbers (a spill range or `INDEX`). One row [ascending, jd_tt]; ascending 1 or 0; time is a TT Julian day.
- **Errors:** `#NUM!` when an input is not a finite number or is outside the limits in the table. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.NEXT_MOON_NODE(2460482.5)`

```text
1 | 2460490.68504
```

- **Method:** The Rust function `next_moon_node` computes it. The add-in passes your numbers to that function.

### `LUNAR_SHADOW_RADII`

- **In plain words:** Gives the size of the Earth's dark shadow (umbra) and light shadow (penumbra) at the distance of the Moon, as angles.

- **Call:** `=SKY.LUNAR_SHADOW_RADII(jd_tt)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | number | days | TT Julian day | finite and within 365250 days of J2000.0 (2451545) |

- **Result:** One row of numbers (a spill range or `INDEX`). One row [umbra, penumbra] in radians.
- **Errors:** `#NUM!` when an input is not a finite number or is outside the limits in the table. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.LUNAR_SHADOW_RADII(2460482.5)`

```text
0.0122980288519 | 0.0216372756341
```

- **Method:** The Rust function `lunar_shadow_radii` computes it. The add-in passes your numbers to that function.

### `NEXT_LUNAR_ECLIPSE`

- **In plain words:** Finds the next eclipse of the Moon after a time. It gives the kind, the time of the greatest eclipse and the magnitudes.

- **Call:** `=SKY.NEXT_LUNAR_ECLIPSE(jd_tt)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | number | days | TT Julian day | finite and within 365250 days of J2000.0 (2451545) |

- **Result:** One row of numbers (a spill range or `INDEX`). One row [kind, jd_tt, separation, umbral_magnitude, penumbral_magnitude]; time is a TT Julian day; separation in radians.
- **Errors:** `#NUM!` when an input is not a finite number or is outside the limits in the table. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.NEXT_LUNAR_ECLIPSE(2460482.5)`

```text
1 | 2460571.61521 | 0.0174760885076 | 0.0930378853188 | 1.06476326116
```

- **Method:** The Rust function `next_lunar_eclipse` computes it. The add-in passes your numbers to that function.

### `NEXT_SOLAR_ECLIPSE`

- **In plain words:** Finds the next eclipse of the Sun after a time. It gives the kind, the time of the greatest eclipse and the distance of the shadow axis from the centre of the Earth.

- **Call:** `=SKY.NEXT_SOLAR_ECLIPSE(jd_tt)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | number | days | TT Julian day | finite and within 365250 days of J2000.0 (2451545) |

- **Result:** One row of numbers (a spill range or `INDEX`). One row [kind, jd_tt, axis_distance]; time is a TT Julian day.
- **Errors:** `#NUM!` when an input is not a finite number or is outside the limits in the table. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.NEXT_SOLAR_ECLIPSE(2460482.5)`

```text
1 | 2460586.28242 | 0.351068992824
```

- **Method:** The Rust function `next_solar_eclipse` computes it. The add-in passes your numbers to that function.

### `LOCAL_SOLAR_ECLIPSE`

- **In plain words:** Tells you what one place sees of a solar eclipse: the contact times, the deepest point and how much of the Sun is covered.

- **Call:** `=SKY.LOCAL_SOLAR_ECLIPSE(jd_tt, delta_t, latitude, longitude, height_m)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | number | days | TT Julian day near the eclipse | within 365250 days of J2000.0 |
| `delta_t` | number | seconds | Delta T in seconds | at most 1e6 in size |
| `latitude` | number | radians | Latitude in radians | finite and in [-pi/2, pi/2] |
| `longitude` | number | radians | Longitude in radians | finite, east positive |
| `height_m` | number | metres | Height above the ellipsoid | from -10000 to 100000 |

- **Result:** One row of 16 numbers (a spill range or `INDEX`): [has_eclipse, has_second_contact, has_third_contact, kind (0 partial, 1 annular, 2 total), maximum_jd_tt, maximum_sun_altitude, magnitude, moon_sun_ratio, then the TT Julian day and Sun altitude of contacts 1 to 4]. An absent part is NaN; when the disks do not overlap, has_eclipse is 0.
- **Errors:** `#NUM!` when an input is not a number or is outside its range. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.LOCAL_SOLAR_ECLIPSE(2460409.26, 69, 0.57, -1.69, 150)`

```text
1 | 1 | 1 | 2 | 2460409.28069 | 1.12971111896 | 1.02066432402 | 1.05671820266 | 2460409.22558 | 1.05943028894 | 2460409.27921 | 1.13073594986 | 2460409.28217 | 1.12852028611 | 2460409.33629 | 0.99097892624
```

- **Method:** The Rust function `local_solar_eclipse` computes it. The add-in passes your numbers to that function.

### `SUN_RISE_SET`

- **In plain words:** Tells you when the Sun rises, when it is highest and when it sets on a given day at a given place.

- **Call:** `=SKY.SUN_RISE_SET(jd_ut1_start, delta_t, latitude, longitude)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_ut1_start` | number | days | UT1 Julian day of the start of the day | finite |
| `delta_t` | number | seconds | Delta T in seconds | finite |
| `latitude` | number | radians | Latitude in radians | finite and in [-pi/2, pi/2] |
| `longitude` | number | radians | Longitude in radians | finite, east positive |

- **Result:** One row of numbers (a spill range or `INDEX`). One row [rise, transit, set, has_rise, has_transit, has_set]; times are UT1 Julian days, NaN when absent; flags 1 or 0.
- **Errors:** `#NUM!` when an input is not a number or is outside its range, or the Sun position has no value. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.SUN_RISE_SET(2460482.5, 69.2, 0.69689, -1.8326)`

```text
2460482.98036 | 2460483.29305 | 2460482.60559 | 1 | 1 | 1
```

- **Method:** It calls `rise_transit_set` with the Sun and the standard altitude of -50 arcminutes.

### `TWILIGHT`

- **In plain words:** Tells you when the sky becomes light in the morning and dark in the evening. You choose how dark: civil, nautical or astronomical.

- **Call:** `=SKY.TWILIGHT(jd_ut1_start, delta_t, latitude, longitude, kind)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_ut1_start` | number | days | UT1 Julian day of the start of the day | finite |
| `delta_t` | number | seconds | Delta T in seconds | finite |
| `latitude` | number | radians | Latitude in radians | finite and in [-pi/2, pi/2] |
| `longitude` | number | radians | Longitude in radians | finite, east positive |
| `kind` | number | none | Twilight kind: 0 civil | 1 nautical, 2 astronomical |

- **Result:** One row of numbers (a spill range or `INDEX`). One row [rise, transit, set, has_rise, has_transit, has_set]; times are UT1 Julian days, NaN when absent; flags 1 or 0.
- **Errors:** `#NUM!` when an input is not a number or is outside its range, or the Sun position has no value. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.TWILIGHT(2460482.5, 69.2, 0.69689, -1.8326, 0)`

```text
2460482.95756 | 2460483.29305 | 2460482.62839 | 1 | 1 | 1
```

- **Method:** It calls `rise_transit_set` with the Sun, at the depression that you chose.

### `NEXT_SOLAR_LONGITUDE`

- **In plain words:** Finds the next time that the Sun reaches a given ecliptic longitude.

- **Call:** `=SKY.NEXT_SOLAR_LONGITUDE(jd_tt, longitude)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | number | days | TT Julian day | finite and within 365250 days of J2000.0 (2451545) |
| `longitude` | number | radians | Ecliptic longitude in radians | finite |

- **Result:** One number. TT Julian day, in days.
- **Errors:** `#NUM!` when an input is not a finite number or is outside the limits in the table. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.NEXT_SOLAR_LONGITUDE(2460482.5, 0)`

```text
2460754.86874
```

- **Method:** The Rust function `next_solar_longitude` computes it. The add-in passes your numbers to that function.

### `EQUINOX_SOLSTICE`

- **In plain words:** Gives the time of an equinox or a solstice of a year. The two equinoxes and the two solstices are numbered 0 to 3.

- **Call:** `=SKY.EQUINOX_SOLSTICE(year, k)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `year` | number | none | Astronomical year | a whole number in [-9999, 9999] |
| `k` | number | none | Event number: 0 March equinox | 1 June solstice, 2 September equinox, 3 December solstice |

- **Result:** One number. TT Julian day, in days.
- **Errors:** `#NUM!` when an input is not a finite number or is outside the limits in the table. Correct the input. `#VALUE!` when the engine fails in another way (see [Errors](#errors)).
- **Example:** `=SKY.EQUINOX_SOLSTICE(2024, 0)`

```text
2460389.62797
```

- **Method:** The Rust function `equinox_solstice` computes it. The add-in passes your numbers to that function.

### `MEAN_OBLIQUITY_BATCH`

- **In plain words:** Does the same work as the scalar function for each row of a range, in one call of the C batch function.

- **Call:** `=SKY.MEAN_OBLIQUITY_BATCH(jd_tt)`
- **Inputs:** Each input is a range with one number in each row. Ranges must have equal lengths. Range of TT Julian days; unit days; limits: finite and within 365250 days of J2000.0 (2451545).
- **Result:** One row for each input row: [obliquity in radians, index of the first invalid input or -1, its error code or 0]. An invalid input gives NaN in its row and the other rows are still computed. Each value has the bits of the scalar function.
- **Errors:** `#VALUE!` when the ranges differ in length or the engine fails in another way (see [Errors](#errors)). An invalid element is not an error of the cell: read its index and code in the result.
- **Example:** `=SKY.MEAN_OBLIQUITY_BATCH(2460482.5)`

```text
0.409037266757 | -1 | 0
```

- **Method:** The C batch function computes each row with the scalar arithmetic. There is no loop over the scalar call.

### `GREENWICH_MEAN_SIDEREAL_TIME_BATCH`

- **In plain words:** Does the same work as the scalar function for each row of a range, in one call of the C batch function.

- **Call:** `=SKY.GREENWICH_MEAN_SIDEREAL_TIME_BATCH(jd_ut1)`
- **Inputs:** Each input is a range with one number in each row. Ranges must have equal lengths. Range of UT1 Julian days; unit days; limits: finite and within 365250 days of J2000.0 (2451545).
- **Result:** One row for each input row: [sidereal time in radians, index of the first invalid input or -1, its error code or 0]. An invalid input gives NaN in its row and the other rows are still computed. Each value has the bits of the scalar function.
- **Errors:** `#VALUE!` when the ranges differ in length or the engine fails in another way (see [Errors](#errors)). An invalid element is not an error of the cell: read its index and code in the result.
- **Example:** `=SKY.GREENWICH_MEAN_SIDEREAL_TIME_BATCH(2460482.5)`

```text
4.70687335274 | -1 | 0
```

- **Method:** The C batch function computes each row with the scalar arithmetic. There is no loop over the scalar call.

### `ILLUMINATED_FRACTION_BATCH`

- **In plain words:** Does the same work as the scalar function for each row of a range, in one call of the C batch function.

- **Call:** `=SKY.ILLUMINATED_FRACTION_BATCH(phase_angle)`
- **Inputs:** Each input is a range with one number in each row. Ranges must have equal lengths. Range of phase angles; unit radians; limits: finite and in [0, pi].
- **Result:** One row for each input row: [illuminated fraction, index of the first invalid input or -1, its error code or 0]. An invalid input gives NaN in its row and the other rows are still computed. Each value has the bits of the scalar function.
- **Errors:** `#VALUE!` when the ranges differ in length or the engine fails in another way (see [Errors](#errors)). An invalid element is not an error of the cell: read its index and code in the result.
- **Example:** `=SKY.ILLUMINATED_FRACTION_BATCH(1)`

```text
0.770151152934 | -1 | 0
```

- **Method:** The C batch function computes each row with the scalar arithmetic. There is no loop over the scalar call.

### `TT_FROM_UT1_BATCH`

- **In plain words:** Does the same work as the scalar function for each row of a range, in one call of the C batch function.

- **Call:** `=SKY.TT_FROM_UT1_BATCH(jd_ut1, delta_t)`
- **Inputs:** Each input is a range with one number in each row. Ranges must have equal lengths. Ranges of UT1 Julian days and delta T values, with equal lengths; unit days and seconds; limits: finite.
- **Result:** One row for each input row: [TT Julian day, index of the first invalid input or -1, its error code or 0]. An invalid input gives NaN in its row and the other rows are still computed. Each value has the bits of the scalar function.
- **Errors:** `#VALUE!` when the ranges differ in length or the engine fails in another way (see [Errors](#errors)). An invalid element is not an error of the cell: read its index and code in the result.
- **Example:** `=SKY.TT_FROM_UT1_BATCH(2460482.5, 69.2)`

```text
2460482.5008 | -1 | 0
```

- **Method:** The C batch function computes each row with the scalar arithmetic. There is no loop over the scalar call.

### `UT1_FROM_TT_BATCH`

- **In plain words:** Does the same work as the scalar function for each row of a range, in one call of the C batch function.

- **Call:** `=SKY.UT1_FROM_TT_BATCH(jd_tt, delta_t)`
- **Inputs:** Each input is a range with one number in each row. Ranges must have equal lengths. Ranges of TT Julian days and delta T values, with equal lengths; unit days and seconds; limits: finite.
- **Result:** One row for each input row: [UT1 Julian day, index of the first invalid input or -1, its error code or 0]. An invalid input gives NaN in its row and the other rows are still computed. Each value has the bits of the scalar function.
- **Errors:** `#VALUE!` when the ranges differ in length or the engine fails in another way (see [Errors](#errors)). An invalid element is not an error of the cell: read its index and code in the result.
- **Example:** `=SKY.UT1_FROM_TT_BATCH(2460482.5, 69.2)`

```text
2460482.4992 | -1 | 0
```

- **Method:** The C batch function computes each row with the scalar arithmetic. There is no loop over the scalar call.

### `CONSTELLATION_AT`

`SKY.CONSTELLATION_AT(right_ascension, declination, jd_tt, boundaries)` looks up a
mean equatorial direction at epoch `jd_tt` (TT Julian day, within 365250 days of
J2000). Angles are radians; declination is in [-pi/2, pi/2]. Supply a four-column
numeric range: `ra_low`, `ra_high`, `dec_low`, `packed_label`, ordered north to south.
Pack three ASCII bytes as `b0*65536+b1*256+b2`. No IAU table is included.
The result is one row `[has_match, packed_label]`, both zero for no match.

**Error example:** `=SKY.CONSTELLATION_AT(1, 2, 2451545)`

```text
#NUM!: invalid_input (code 513): declination: must be finite and in [-pi/2, pi/2]
```

### `CONSTELLATION_AT_B1875`

`SKY.CONSTELLATION_AT_B1875(right_ascension, declination, boundaries)` uses the
same numeric boundary range and result as `CONSTELLATION_AT`. The input direction
is already in B1875.0. Angles are radians; declination is in [-pi/2, pi/2].

**Error example:** `=SKY.CONSTELLATION_AT_B1875(1, 2)`

```text
#NUM!: invalid_input (code 513): declination: must be finite and in [-pi/2, pi/2]
```

## Uncertainty

Existing formulas do not change: every plain function above keeps its name, its arguments and its result. This section is for people who measure their inputs with an error bar.

The same name cannot work, because a cell holds one number. So each function in scope has a second function with `_U` at the end. It takes the inputs in the same order as the plain function, then one standard deviation for each real input in the same order. The result is a row for each output: value, std_dev, note.

| | Plain | With uncertainty |
|---|---|---|
| Formula | `=SKY.DELTA_T(2024.5)` | `=SKY.DELTA_T_U(2024.5, 0.001)` |
| Result | one number | `value`, `std_dev`, `note` in three cells |

- An empty standard deviation cell counts as 0 (an exact input). A standard deviation that is negative, infinite or not a number shows `#NUM!`, with the reason in the error text.
- The value of the result has the same bits as the plain result. The std_dev has the unit of its input; for a temperature it is a difference.
- The note cell is empty, or holds the `near_limit` warning as text: the input, plus or minus 2 standard deviations, leaves its range. The full result is still given.
- An output that is unavailable (a jump in the formula within 2 standard deviations) has `#N/A` in the first two cells and the reason in the note cell. The other outputs are normal.
- Not in scope, so no `_U` function: `CALENDAR_DATE`, `DAY_OF_WEEK`, `DAY_OF_YEAR`, `GREGORIAN_EASTER`, `MOON_RISE_SET`, `SUN_RISE_SET`, `TWILIGHT`, `LOCAL_SOLAR_ECLIPSE`, `EQUINOX_SOLSTICE`, `CONSTELLATION_AT`, `CONSTELLATION_AT_B1875`. See `docs/uncertainty-scope.md`.

The `_U` form of an event function (`NEXT_MOON_QUARTER_U`, `NEXT_MOON_APSIS_U`, `NEXT_MOON_NODE_U`, `NEXT_LUNAR_ECLIPSE_U`, `NEXT_SOLAR_ECLIPSE_U`, `NEXT_APSIS_KEPLER_U`) gives the event time as its first row. The `NEXT_APSIS_KEPLER_U` function also gives the distance as its second row. The kind, the node direction and the other plain columns are exact integers or have no slope, so they are not in the `_U` result.

### `JULIAN_DAY_U`

- **Call:** `=SKY.JULIAN_DAY_U(year, month, day, day_std)`: the inputs of `SKY.JULIAN_DAY` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Convert a proleptic Gregorian date to a Julian day.

**Example:** `=SKY.JULIAN_DAY_U(2024,6,21,0.001)`

```text
2460482.5 | 0.001 |
```

### `DELTA_T_U`

- **Call:** `=SKY.DELTA_T_U(year, year_std)`: the inputs of `SKY.DELTA_T` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Estimate Delta T for a decimal year.

**Example:** `=SKY.DELTA_T_U(2024.5,0.001)`

```text
74.16796225 | 0.000596031 |
```

### `TT_FROM_UT1_U`

- **Call:** `=SKY.TT_FROM_UT1_U(jd_ut1, delta_t, jd_ut1_std, delta_t_std)`: the inputs of `SKY.TT_FROM_UT1` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Change a UT1 Julian day to TT.

**Example:** `=SKY.TT_FROM_UT1_U(2460482.5,69.2,0.001,0.001)`

```text
2460482.5008 | 0.00100000000007 |
```

### `UT1_FROM_TT_U`

- **Call:** `=SKY.UT1_FROM_TT_U(jd_tt, delta_t, jd_tt_std, delta_t_std)`: the inputs of `SKY.UT1_FROM_TT` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Change a TT Julian day to UT1.

**Example:** `=SKY.UT1_FROM_TT_U(2460482.5,69.2,0.001,0.001)`

```text
2460482.4992 | 0.00100000000007 |
```

### `JD_FROM_UNIX_U`

- **Call:** `=SKY.JD_FROM_UNIX_U(seconds, seconds_std)`: the inputs of `SKY.JD_FROM_UNIX` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Convert Unix time to a Julian day.

**Example:** `=SKY.JD_FROM_UNIX_U(1718928000,0.001)`

```text
2460482.5 | 1.15740740741e-8 |
```

### `UNIX_FROM_JD_U`

- **Call:** `=SKY.UNIX_FROM_JD_U(jd, jd_std)`: the inputs of `SKY.UNIX_FROM_JD` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Convert a Julian day to Unix time.

**Example:** `=SKY.UNIX_FROM_JD_U(2460482.5,0.001)`

```text
1718928000 | 86.4 |
```

### `MEAN_OBLIQUITY_U`

- **Call:** `=SKY.MEAN_OBLIQUITY_U(jd_tt, jd_tt_std)`: the inputs of `SKY.MEAN_OBLIQUITY` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Return the mean obliquity of the ecliptic.

**Example:** `=SKY.MEAN_OBLIQUITY_U(2460482.5,0.001)`

```text
0.409037266757 | 6.21397250645e-12 |
```

### `NUTATION_U`

- **Call:** `=SKY.NUTATION_U(jd_tt, jd_tt_std)`: the inputs of `SKY.NUTATION` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Return the nutation in longitude and obliquity.

**Example:** `=SKY.NUTATION_U(2460482.5,0.001)`

```text
-0.0000169668205513 | 7.88628932588e-10 | ; 0.0000400340243631 | 5.17077133558e-11 |
```

### `ECLIPTIC_TO_EQUATORIAL_U`

- **Call:** `=SKY.ECLIPTIC_TO_EQUATORIAL_U(longitude, latitude, obliquity, longitude_std, latitude_std, obliquity_std)`: the inputs of `SKY.ECLIPTIC_TO_EQUATORIAL` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Rotate an ecliptic direction into equatorial coordinates.

**Example:** `=SKY.ECLIPTIC_TO_EQUATORIAL_U(1,0.1,0.40909,0.001,0.001,0.001)`

```text
0.935024742298 | 0.00113405379933 | ; 0.438563185828 | 0.00128329329622 |
```

### `EQUATORIAL_TO_HORIZONTAL_U`

- **Call:** `=SKY.EQUATORIAL_TO_HORIZONTAL_U(hour_angle, declination, latitude, hour_angle_std, declination_std, latitude_std)`: the inputs of `SKY.EQUATORIAL_TO_HORIZONTAL` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Rotate an hour angle and declination into azimuth and altitude.

**Example:** `=SKY.EQUATORIAL_TO_HORIZONTAL_U(0.5,0.2,0.69689,0.001,0.001,0.001)`

```text
4.0075248139 | 0.00187231215945 | ; 0.906037762365 | 0.00118566199102 |
```

### `HORIZONTAL_TO_EQUATORIAL_U`

- **Call:** `=SKY.HORIZONTAL_TO_EQUATORIAL_U(azimuth, altitude, latitude, azimuth_std, altitude_std, latitude_std)`: the inputs of `SKY.HORIZONTAL_TO_EQUATORIAL` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Rotate azimuth and altitude into an hour angle and declination.

**Example:** `=SKY.HORIZONTAL_TO_EQUATORIAL_U(1,0.5,0.69689,0.001,0.001,0.001)`

```text
4.79791336806 | 0.00159170789401 | ; 0.735985957332 | 0.000912730380817 |
```

### `PARALLACTIC_ANGLE_U`

- **Call:** `=SKY.PARALLACTIC_ANGLE_U(hour_angle, declination, latitude, hour_angle_std, declination_std, latitude_std)`: the inputs of `SKY.PARALLACTIC_ANGLE` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Return the parallactic angle of a direction.

**Example:** `=SKY.PARALLACTIC_ANGLE_U(0.5,0.2,0.69689,0.001,0.001,0.001)`

```text
0.638489516103 | 0.00165881924844 |
```

### `GREENWICH_MEAN_SIDEREAL_TIME_U`

- **Call:** `=SKY.GREENWICH_MEAN_SIDEREAL_TIME_U(jd_ut1, jd_ut1_std)`: the inputs of `SKY.GREENWICH_MEAN_SIDEREAL_TIME` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Return the Greenwich mean sidereal time.

**Example:** `=SKY.GREENWICH_MEAN_SIDEREAL_TIME_U(2460482.5,0.001)`

```text
4.70687335274 | 0.00630038809908 |
```

### `GREENWICH_APPARENT_SIDEREAL_TIME_U`

- **Call:** `=SKY.GREENWICH_APPARENT_SIDEREAL_TIME_U(jd_ut1, jd_tt, jd_ut1_std, jd_tt_std)`: the inputs of `SKY.GREENWICH_APPARENT_SIDEREAL_TIME` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Return the Greenwich apparent sidereal time.

**Example:** `=SKY.GREENWICH_APPARENT_SIDEREAL_TIME_U(2460482.5,2460482.5008,0.001,0.001)`

```text
4.70685778646 | 0.00630038809908 |
```

### `ANGULAR_SEPARATION_U`

- **Call:** `=SKY.ANGULAR_SEPARATION_U(ra1, dec1, ra2, dec2, ra1_std, dec1_std, ra2_std, dec2_std)`: the inputs of `SKY.ANGULAR_SEPARATION` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Return the angle between two equatorial directions.

**Example:** `=SKY.ANGULAR_SEPARATION_U(1,0.2,1.1,0.25,0.001,0.001,0.001,0.001)`

```text
0.109542455877 | 0.00138566650096 |
```

### `PRECESS_EQUATORIAL_U`

- **Call:** `=SKY.PRECESS_EQUATORIAL_U(right_ascension, declination, jd_tt_from, jd_tt_to, right_ascension_std, declination_std, jd_tt_from_std, jd_tt_to_std)`: the inputs of `SKY.PRECESS_EQUATORIAL` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Precess an equatorial direction between two TT dates.

**Example:** `=SKY.PRECESS_EQUATORIAL_U(1,0.2,2451545,2460482.5,0.001,0.001,0.001,0.001)`

```text
1.00587987894 | 0.00100026018606 | ; 0.201278747295 | 0.000999999917428 |
```

### `EQUATORIAL_TO_ECLIPTIC_U`

- **Call:** `=SKY.EQUATORIAL_TO_ECLIPTIC_U(right_ascension, declination, obliquity, right_ascension_std, declination_std, obliquity_std)`: the inputs of `SKY.EQUATORIAL_TO_ECLIPTIC` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Rotate an equatorial direction into ecliptic coordinates.

**Example:** `=SKY.EQUATORIAL_TO_ECLIPTIC_U(1,0.3,0.40909,0.001,0.001,0.001)`

```text
1.02770852947 | 0.000958914760658 | ; -0.048650559885 | 0.00131487374461 |
```

### `EQUATORIAL_TO_GALACTIC_U`

- **Call:** `=SKY.EQUATORIAL_TO_GALACTIC_U(right_ascension, declination, right_ascension_std, declination_std)`: the inputs of `SKY.EQUATORIAL_TO_GALACTIC` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Rotate an equatorial direction into galactic coordinates.

**Example:** `=SKY.EQUATORIAL_TO_GALACTIC_U(1,0.2,0.001,0.001)`

```text
3.09054389955 | 0.00117045483 | ; -0.561221009538 | 0.000989252253111 |
```

### `GALACTIC_TO_EQUATORIAL_U`

- **Call:** `=SKY.GALACTIC_TO_EQUATORIAL_U(longitude, latitude, longitude_std, latitude_std)`: the inputs of `SKY.GALACTIC_TO_EQUATORIAL` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Rotate a galactic direction into equatorial coordinates.

**Example:** `=SKY.GALACTIC_TO_EQUATORIAL_U(2,0.3,0.001,0.001)`

```text
5.81791923017 | 0.00445988061283 | ; 1.35125881136 | 0.000984536444554 |
```

### `SUN_POSITION_U`

- **Call:** `=SKY.SUN_POSITION_U(jd_tt, jd_tt_std)`: the inputs of `SKY.SUN_POSITION` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Return the geocentric position of the Sun.

**Example:** `=SKY.SUN_POSITION_U(2460482.5,0.001)`

```text
1.57311630384 | 0.0000166550463538 | ; 1.57299998293 | 0.0000166551218383 | ; 1.01624167115 | 6.57236627864e-8 | ; 1.57319816579 | 0.0000181529668567 | ; 0.409079955765 | 1.59095935031e-8 |
```

### `EQUATION_OF_TIME_U`

- **Call:** `=SKY.EQUATION_OF_TIME_U(jd_tt, jd_tt_std)`: the inputs of `SKY.EQUATION_OF_TIME` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Return the equation of time.

**Example:** `=SKY.EQUATION_OF_TIME_U(2460482.5,0.001)`

```text
-0.00793192507254 | 9.49451529919e-7 |
```

### `SUN_HOUR_ANGLE_U`

- **Call:** `=SKY.SUN_HOUR_ANGLE_U(jd_ut1, delta_t, longitude, jd_ut1_std, delta_t_std, longitude_std)`: the inputs of `SKY.SUN_HOUR_ANGLE` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Return the local hour angle of the Sun.

**Example:** `=SKY.SUN_HOUR_ANGLE_U(2460482.5,69.2,-1.8326,0.001,0.001,0.001)`

```text
1.30104508149 | 0.00636132748523 |
```

### `SUN_HORIZONTAL_U`

- **Call:** `=SKY.SUN_HORIZONTAL_U(jd_ut1, delta_t, latitude, longitude, jd_ut1_std, delta_t_std, latitude_std, longitude_std)`: the inputs of `SKY.SUN_HORIZONTAL` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Return the horizontal position of the Sun.

**Example:** `=SKY.SUN_HORIZONTAL_U(2460482.5,69.2,0.69689,-1.8326,0.001,0.001,0.001,0.001)`

```text
4.87831637834 | 0.00371706688703 | ; 0.458713574853 | 0.00481397810821 |
```

### `MOON_POSITION_U`

- **Call:** `=SKY.MOON_POSITION_U(jd_tt, jd_tt_std)`: the inputs of `SKY.MOON_POSITION` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Return the geocentric position of the Moon.

**Example:** `=SKY.MOON_POSITION_U(2460482.5,0.001)`

```text
4.48673697031 | 0.000231162599516 | ; -0.0792211944293 | 0.00000863987856297 | ; 384405.046708 | 4.35171203472 | ; 0.0165929993472 | 1.878606518e-7 | ; 4.48672000349 | 0.000231163388145 | ; 4.45859644839 | 0.000257106560518 | ; -0.476948226294 | 0.0000316824221188 |
```

### `MOON_TOPOCENTRIC_U`

- **Call:** `=SKY.MOON_TOPOCENTRIC_U(jd_ut1, delta_t, latitude, longitude, height_m, jd_ut1_std, delta_t_std, latitude_std, longitude_std, height_m_std)`: the inputs of `SKY.MOON_TOPOCENTRIC` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Return the topocentric equatorial position of the Moon.

**Example:** `=SKY.MOON_TOPOCENTRIC_U(2460482.5,69.2,0.69689,-1.8326,1600,0.001,0.001,0.001,0.001,0.001)`

```text
4.47314286374 | 0.00026022397311 | ; -0.486216786655 | 0.0000685898523142 |
```

### `MOON_HORIZONTAL_U`

- **Call:** `=SKY.MOON_HORIZONTAL_U(jd_ut1, delta_t, latitude, longitude, height_m, jd_ut1_std, delta_t_std, latitude_std, longitude_std, height_m_std)`: the inputs of `SKY.MOON_HORIZONTAL` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Return the horizontal position of the Moon.

**Example:** `=SKY.MOON_HORIZONTAL_U(2460482.5,69.2,0.69689,-1.8326,1600,0.001,0.001,0.001,0.001,0.001)`

```text
1.94042170459 | 0.00342937594646 | ; -0.324632809842 | 0.00435315710061 |
```

### `GEOCENTRIC_OBSERVER_U`

- **Call:** `=SKY.GEOCENTRIC_OBSERVER_U(latitude, height_m, latitude_std, height_m_std)`: the inputs of `SKY.GEOCENTRIC_OBSERVER` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Return the geocentric observer terms for a latitude and height.

**Example:** `=SKY.GEOCENTRIC_OBSERVER_U(0.69689,1600,0.001,0.001)`

```text
0.638581145677 | 0.000765062661239 | ; 0.76809395045 | 0.000640346633128 |
```

### `TOPOCENTRIC_EQUATORIAL_U`

- **Call:** `=SKY.TOPOCENTRIC_EQUATORIAL_U(right_ascension, declination, distance_km, latitude, height_m, local_sidereal_time, right_ascension_std, declination_std, distance_km_std, latitude_std, height_m_std, local_sidereal_time_std)`: the inputs of `SKY.TOPOCENTRIC_EQUATORIAL` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Correct an equatorial direction for parallax.

**Example:** `=SKY.TOPOCENTRIC_EQUATORIAL_U(1,0.2,384400,0.69689,1600,0.5,0.001,0.001,0.001,0.001,0.001,0.001)`

```text
1.00630622493 | 0.00101158360763 | ; 0.191725979211 | 0.00101325399227 |
```

### `REFRACTION_FROM_APPARENT_U`

- **Call:** `=SKY.REFRACTION_FROM_APPARENT_U(altitude, pressure_hpa, temperature_c, altitude_std, pressure_hpa_std, temperature_c_std)`: the inputs of `SKY.REFRACTION_FROM_APPARENT` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Return the refraction from an apparent altitude.

**Example:** `=SKY.REFRACTION_FROM_APPARENT_U(0.1,1013.25,10,0.001,0.001,0.001)`

```text
0.00258083914699 | 0.0000214694418042 |
```

### `REFRACTION_FROM_TRUE_U`

- **Call:** `=SKY.REFRACTION_FROM_TRUE_U(altitude, pressure_hpa, temperature_c, altitude_std, pressure_hpa_std, temperature_c_std)`: the inputs of `SKY.REFRACTION_FROM_TRUE` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Return the refraction from a true altitude.

**Example:** `=SKY.REFRACTION_FROM_TRUE_U(0.1,1013.25,10,0.001,0.001,0.001)`

```text
0.00254159786315 | 0.000020070776633 |
```

### `PHASE_ANGLE_U`

- **Call:** `=SKY.PHASE_ANGLE_U(elongation, sun_distance_km, moon_distance_km, elongation_std, sun_distance_km_std, moon_distance_km_std)`: the inputs of `SKY.PHASE_ANGLE` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Return the Sun-Moon-Earth phase angle.

**Example:** `=SKY.PHASE_ANGLE_U(2.5,149597870.7,384400,0.001,0.001,0.001)`

```text
0.640058006731 | 0.000997943295941 |
```

### `ILLUMINATED_FRACTION_U`

- **Call:** `=SKY.ILLUMINATED_FRACTION_U(phase_angle, phase_angle_std)`: the inputs of `SKY.ILLUMINATED_FRACTION` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Return the lit fraction of the disc.

**Example:** `=SKY.ILLUMINATED_FRACTION_U(1,0.001)`

```text
0.770151152934 | 0.000420735492404 |
```

### `BRIGHT_LIMB_ANGLE_U`

- **Call:** `=SKY.BRIGHT_LIMB_ANGLE_U(sun_right_ascension, sun_declination, moon_right_ascension, moon_declination, sun_right_ascension_std, sun_declination_std, moon_right_ascension_std, moon_declination_std)`: the inputs of `SKY.BRIGHT_LIMB_ANGLE` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Return the position angle of the Moon's bright limb.

**Example:** `=SKY.BRIGHT_LIMB_ANGLE_U(1.5,0.2,1.6,0.1,0.001,0.001,0.001,0.001)`

```text
5.51029537694 | 0.00992945480263 |
```

### `MOON_ILLUMINATION_U`

- **Call:** `=SKY.MOON_ILLUMINATION_U(jd_tt, jd_tt_std)`: the inputs of `SKY.MOON_ILLUMINATION` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Return the illumination of the Moon.

**Example:** `=SKY.MOON_ILLUMINATION_U(2460482.5,0.001)`

```text
2.9005680022 | 0.000199585339092 | ; 0.240422577304 | 0.000199089561079 | ; 0.985618720197 | 0.0000237029133539 |
```

### `LUNAR_SHADOW_RADII_U`

- **Call:** `=SKY.LUNAR_SHADOW_RADII_U(jd_tt, jd_tt_std)`: the inputs of `SKY.LUNAR_SHADOW_RADII` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Return the radii of the Earth shadow at the Moon.

**Example:** `=SKY.LUNAR_SHADOW_RADII_U(2460482.5,0.001)`

```text
0.0122980288519 | 1.91917097051e-7 | ; 0.0216372756341 | 1.91313097507e-7 |
```

### `NEXT_SOLAR_LONGITUDE_U`

- **Call:** `=SKY.NEXT_SOLAR_LONGITUDE_U(jd_tt, longitude, jd_tt_std, longitude_std)`: the inputs of `SKY.NEXT_SOLAR_LONGITUDE` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Find the next time the Sun reaches an ecliptic longitude.

**Example:** `=SKY.NEXT_SOLAR_LONGITUDE_U(2460482.5,0,0.001,0.001)`

```text
2460754.86874 | 0.0576595859767 |
```

### `NEXT_MOON_QUARTER_U`

- **Call:** `=SKY.NEXT_MOON_QUARTER_U(jd_tt, jd_tt_std)`: the inputs of `SKY.NEXT_MOON_QUARTER` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Find the next quarter of the Moon.

**Example:** `=SKY.NEXT_MOON_QUARTER_U(2460482.5,0.001)`

```text
2460483.54808 | 0 |
```

### `NEXT_MOON_APSIS_U`

- **Call:** `=SKY.NEXT_MOON_APSIS_U(jd_tt, jd_tt_std)`: the inputs of `SKY.NEXT_MOON_APSIS` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Find the next apsis of the Moon.

**Example:** `=SKY.NEXT_MOON_APSIS_U(2460482.5,0.001)`

```text
2460488.98093 | 0 |
```

### `NEXT_MOON_NODE_U`

- **Call:** `=SKY.NEXT_MOON_NODE_U(jd_tt, jd_tt_std)`: the inputs of `SKY.NEXT_MOON_NODE` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Find the next node of the Moon.

**Example:** `=SKY.NEXT_MOON_NODE_U(2460482.5,0.001)`

```text
2460490.68504 | 0 |
```

### `NEXT_LUNAR_ECLIPSE_U`

- **Call:** `=SKY.NEXT_LUNAR_ECLIPSE_U(jd_tt, jd_tt_std)`: the inputs of `SKY.NEXT_LUNAR_ECLIPSE` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Find the next lunar eclipse.

**Example:** `=SKY.NEXT_LUNAR_ECLIPSE_U(2460482.5,0.001)`

```text
2460571.61521 | 0 |
```

### `NEXT_SOLAR_ECLIPSE_U`

- **Call:** `=SKY.NEXT_SOLAR_ECLIPSE_U(jd_tt, jd_tt_std)`: the inputs of `SKY.NEXT_SOLAR_ECLIPSE` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Find the next solar eclipse.

**Example:** `=SKY.NEXT_SOLAR_ECLIPSE_U(2460482.5,0.001)`

```text
2460586.28242 | 0 |
```

### `NEXT_APSIS_KEPLER_U`

- **Call:** `=SKY.NEXT_APSIS_KEPLER_U(jd_tt, apsis, epoch_jd_tt, mean_anomaly, mean_motion, semi_major_axis, eccentricity, jd_tt_std, epoch_jd_tt_std, mean_anomaly_std, mean_motion_std, semi_major_axis_std, eccentricity_std)`: the inputs of `SKY.NEXT_APSIS_KEPLER` in the same order, then one standard deviation for each real input.
- **Result:** one row for each output: value, std_dev, note. Find the next perihelion or aphelion on a two-body (Kepler) orbit.

**Example:** `=SKY.NEXT_APSIS_KEPLER_U(2460000,0,2451545,0.5,0.07,0.387,0.2,0.001,0.001,0.001,0.001,0.001,0.001)`

```text
#N/A | #N/A | the output has a jump ; 0.3096 | 0.000888689484578 |
```

### `SUN_TIMES`

`SKY.SUN_TIMES(year, month, day, utc_offset_hours, latitude_deg, longitude_deg)`
returns one row: sunrise, noon, sunset, civil dawn/dusk, nautical dawn/dusk,
astronomical dawn/dusk (local clock hours), then nine presence flags in that
order, day length in hours, day kind (0 normal, 1 polar day, 2 polar night),
and delta T in seconds. An absent time is zero with flag 0; a present time
has flag 1. The Gregorian date must exist. Year is an integer in [-9999,9999],
month and day are integers; offset including summer time is in [-14,14],
latitude in [-90,90] degrees north, longitude in [-180,180] degrees east.
Invalid or nonfinite inputs give `#NUM!`.

**Example:** `=SKY.SUN_TIMES(2026, 6, 21, 1, 51.5, -0.1)`

```text
4.71702705324 | 13.0372068174 | 21.3572949953 | 3.92106325552 | 22.1532249078 | 2.67748029158 | 23.3966880217 | 0 | 0 | 1 | 1 | 1 | 1 | 1 | 1 | 1 | 0 | 0 | 16.6402679421 | 0 | 75.3566238281
```

## Errors

The add-in turns a failure into an Excel error:

| Cause | Excel error |
|---|---|
| An input is not finite or is outside its limits | `#NUM!` |
| The function has no value | `#NUM!` |
| Any other failure (for example no convergence) | `#VALUE!` |

The hover text of the error cell holds the message: kind, code, argument and reason. For example, month 13 gives `#NUM!` with the text `invalid_input (code 513)` and the argument `month`. A cell with text in a number argument is turned into `#VALUE!` by Excel itself, before the function runs.

## Number types

Every input and result is a double precision number (64-bit). There is no single precision form in Excel. A whole number input (a year, a month, a kind) must have no fraction. Flags such as `has_rise` are the numbers 1 and 0.

## Accuracy

Each result of the library was compared with a 40-digit reference calculation. There are 3484 reference rows, 262 of them error rows. The largest error is 0.9229 of the error that was allowed, and the limit is 1. The Sun is correct to about 0.01 degree and the Moon to about 10 arcseconds. These checks show agreement with the stated models. No one measured the accuracy against a real ephemeris (a table of measured positions). The add-in gives the same numbers as the Rust functions, bit for bit, because it uses the same code compiled to WebAssembly.

## Release notes

Newest first. The add-in has no release yet.

- **Unreleased:** you can use the library from Excel as an Office add-in and as an XLL. Build it from a checkout of the repository. It is in no package registry.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-sky/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-sky/issues).

## Technical notes

Nothing is published: no AppSource entry and no npm package for the add-in. The XLL (a native add-in for desktop Excel) is described in [docs/excel-xll.md](https://github.com/ricemath/ricemath-sky/blob/main/docs/excel-xll.md).

### How it works

- The shared runtime page `excel/src/functions.html` loads `register.ts`, which waits for `Office.onReady`, fetches the wasm module, loads it with the wrapper `wasm/js/sky.js` and associates every id with its function.
- The functions of `excel/src/functions.ts` are plain TypeScript. Each calls a member of the wrapper through `call`, which maps errors. Their JSDoc (`@customfunction`, `@param`, `@returns`) is the only source of `excel/generated/functions.json`.
- `node excel/tools/addin.mjs functions-json --check` fails when the file differs from the JSDoc. The manifest `excel/manifest.xml` holds the namespace `SKY` and placeholder URLs.
- The numbers come from the Rust functions through the C ABI of the wasm module, with the bits of the native build. One instance serves one thread; a Rust panic is a WebAssembly trap.

### Build and sideload

Do these steps by hand on your computer. Nothing here is published.

1. Build the add-in files: `node excel/tools/addin.mjs build target/excel/dist`.
2. Serve `target/excel/dist` over HTTPS on `localhost:3000`, with a certificate that Excel trusts.
3. In Excel choose Insert > Add-ins > Upload My Add-in and select the manifest of the output folder.
4. Type a formula such as `=SKY.JULIAN_DAY(2024, 6, 21)`.

The URLs in the manifest are placeholders. The online check `office-addin-manifest validate` is a check that you can run; the local check is `check-manifest`.

### Lint and tests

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

### Example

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

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

`local_solar_eclipse_u`: not exported; this Rust uncertainty form requires a separate excel binding task.
