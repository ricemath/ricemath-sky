# ricemath-sky, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-sky/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sky/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sky/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sky/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sky/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-sky/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-sky/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sky/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sky/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sky/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sky/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sky/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sky/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sky/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sky/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sky/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sky/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sky/blob/main/vb/README.md)

`ricemath-sky` is a library of astronomy math. A library is a set of ready-made functions that a program can call. You give it a date, a place on Earth, or the position of a star. It gives you back an answer that you can use in your own program.

The library answers everyday questions about the sky. When does the Sun rise at my house? When does it get dark? Is the Moon full tonight? How high is the Moon above the horizon right now?

The library reads no data file and needs no network. It gives the same answer on every computer. It is a model, not a perfect copy of the sky. The Sun is correct to about 0.01 degree. The Moon is correct to about 10 arcseconds. That is good enough for planning, for display and for teaching.

In MATLAB and Octave you call each function as `ricemath.sky.<function>(...)`. The library has 54 functions (the 27 main functions and 27 more).

## Install

The library is in no package registry. It is in this repository only. You build it from a checkout of the repository.

- **Supported:** Octave 8 or newer, and MATLAB with the R2018a MEX interface (`mex -R2018a`). The commands below are for Linux. For another system, change the linker libraries and the suffix of the static library.
- **Needs:** Rust (with `cargo`), a C compiler, Python 3 (to generate the index), and for Octave `mkoctfile` and `tar`.
- **Import line:** there is no import. Add the folders to the path with `addpath` (MATLAB, or Octave without the package), or run `pkg load ricemath-sky` (Octave with the package). Then call `ricemath.sky.<function>(...)`.

### Build with Octave

Use Octave 8+, `mkoctfile`, `tar`, a C compiler, Rust, and Python 3 (index generation). From the repository root on Linux, run:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-sky-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_sky_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_sky_mex.mex
```

In Octave, still at the repository root:

```matlab
root = pwd();
addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
        fullfile(root, 'target', 'matlab'));
run(fullfile(root, 'matlab', 'examples', 'example.m'));
addpath(fullfile(root, 'matlab', 'pkg'));
archive = build_pkg(tempname(), fullfile(root, 'target', 'matlab', 'ricemath_sky_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-sky');
```

`build_pkg(out_dir, mex_file)` returns the absolute path of `ricemath-sky-<version>.tar.gz`. Use an output directory outside the checkout with an existing
parent; staging is cleaned on success or error. The archive contains wrappers, helpers, the prebuilt MEX, gateway sources, DESCRIPTION, both licences, and an
INDEX generated from `--list`; `COPYING` contains the MIT licence for Octave's package manager. Installation compiles nothing. Rebuild for each OS, architecture
and compatible Octave ABI. Start a fresh Octave session so checkout paths cannot hide installed functions. Use `pkg unload ricemath-sky` to remove paths and
`pkg uninstall -local ricemath-sky` to uninstall.

### Build with MATLAB

Build the Rust static library above, then run this Linux MATLAB command from the repository root with a supported C compiler:

```matlab
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_sky_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', '-output', 'ricemath_sky_mex');
addpath(fullfile(pwd(), 'matlab', 'src'), fullfile(pwd(), 'matlab', 'generated'), ...
        fullfile(pwd(), 'target', 'matlab'));
```

Adjust linker libraries and static library suffix for other platforms. This command is not tested with MATLAB, and neither are MATLAB `checkcode` and MATLAB execution. The Octave `pkg` archive and `build_pkg` are for Octave; MATLAB uses the source paths and its own compiled MEX file.

## Quick start

A program that gets a result. Run it after the build above, with the paths set:

```matlab
jd = ricemath.sky.julian_day(2024, 3, 20.5);
fprintf('Julian day: %.12g\n', jd);
```

Printed result:

```text
Julian day: 2460390
```

A program that shows an error. Month 13 does not exist, so the call throws an error. The catch block prints its identifier:

```matlab
try
    ricemath.sky.julian_day(2024, 13, 1);
catch caught
    fprintf('%s\n', caught.identifier);
end
```

Printed result:

```text
ricemath:sky:invalid_input
```

A longer program with the two-output form, which returns the error as a struct and does not throw:

```matlab
% EXAMPLE Compute a date, Sun position, Moon illumination and refraction.
% Copyright (c) 2026 Kevin J. Rice
jd = ricemath.sky.julian_day(2024, 3, 20.5);
sun = ricemath.sky.sun_position(jd);
moon = ricemath.sky.moon_illumination(jd);
correction = ricemath.sky.refraction_from_true(0.1, 1010, 10);
[unused, err] = ricemath.sky.julian_day(2024, 13, 1);
fprintf('Julian day: %.12g\n', jd);
fprintf('Sun right ascension (rad): %.12g\n', sun.right_ascension);
fprintf('Moon illuminated fraction: %.12g\n', moon.illuminated_fraction);
fprintf('Refraction (rad): %.12g\n', correction);
fprintf('Invalid month: %s, status %.12g, field %s\n', err.kind_name, err.status, err.field);
```

<!-- expected output of matlab/examples/example.m -->
```text
Julian day: 2460390
Sun right ascension (rad): 0.00591911101524
Moon illuminated fraction: 0.806942232874
Refraction (rad): 0.00253344568644
Invalid month: invalid_input, status 513, field month
```

## Functions

The table is the index. Each name links to its section.

| Function | Result fields or value |
|---|---|
| [`ricemath.sky.angular_separation`](#angular_separation) | scalar double |
| [`ricemath.sky.bright_limb_angle`](#bright_limb_angle) | scalar double |
| [`ricemath.sky.calendar_date`](#calendar_date) | `year`, `month`, `day` |
| [`ricemath.sky.constellation_at`](#constellation_at) | `has_match`, `abbreviation` |
| [`ricemath.sky.constellation_at_b1875`](#constellation_at_b1875) | `has_match`, `abbreviation` |
| [`ricemath.sky.day_of_week`](#day_of_week) | scalar double |
| [`ricemath.sky.day_of_year`](#day_of_year) | scalar double |
| [`ricemath.sky.delta_t`](#delta_t) | scalar double |
| [`ricemath.sky.ecliptic_to_equatorial`](#ecliptic_to_equatorial) | `right_ascension`, `declination` |
| [`ricemath.sky.equation_of_time`](#equation_of_time) | scalar double |
| [`ricemath.sky.equatorial_to_ecliptic`](#equatorial_to_ecliptic) | `longitude`, `latitude` |
| [`ricemath.sky.equatorial_to_galactic`](#equatorial_to_galactic) | `longitude`, `latitude` |
| [`ricemath.sky.equatorial_to_horizontal`](#equatorial_to_horizontal) | `azimuth`, `altitude` |
| [`ricemath.sky.equinox_solstice`](#equinox_solstice) | scalar double |
| [`ricemath.sky.galactic_to_equatorial`](#galactic_to_equatorial) | `right_ascension`, `declination` |
| [`ricemath.sky.geocentric_observer`](#geocentric_observer) | `rho_sin`, `rho_cos` |
| [`ricemath.sky.greenwich_apparent_sidereal_time`](#greenwich_apparent_sidereal_time) | scalar double |
| [`ricemath.sky.greenwich_mean_sidereal_time`](#greenwich_mean_sidereal_time) | scalar double |
| [`ricemath.sky.gregorian_easter`](#gregorian_easter) | `month`, `day` |
| [`ricemath.sky.horizontal_to_equatorial`](#horizontal_to_equatorial) | `hour_angle`, `declination` |
| [`ricemath.sky.illuminated_fraction`](#illuminated_fraction) | scalar double |
| [`ricemath.sky.jd_from_unix`](#jd_from_unix) | scalar double |
| [`ricemath.sky.julian_day`](#julian_day) | scalar double |
| [`ricemath.sky.lunar_shadow_radii`](#lunar_shadow_radii) | `umbra`, `penumbra` |
| [`ricemath.sky.mean_obliquity`](#mean_obliquity) | scalar double |
| [`ricemath.sky.moon_horizontal`](#moon_horizontal) | `azimuth`, `altitude` |
| [`ricemath.sky.moon_illumination`](#moon_illumination) | `elongation`, `phase_angle`, `illuminated_fraction` |
| [`ricemath.sky.moon_position`](#moon_position) | `longitude`, `latitude`, `distance`, `parallax`, `apparent_longitude`, `right_ascension`, `declination` |
| [`ricemath.sky.moon_rise_set`](#moon_rise_set) | `rise`, `transit`, `set`, `has_rise`, `has_transit`, `has_set` |
| [`ricemath.sky.moon_topocentric`](#moon_topocentric) | `right_ascension`, `declination` |
| [`ricemath.sky.next_lunar_eclipse`](#next_lunar_eclipse) | `kind`, `jd_tt`, `separation`, `umbral_magnitude`, `penumbral_magnitude` |
| [`ricemath.sky.next_apsis_kepler`](#next_apsis_kepler) | `jd_tt`, `distance` |
| [`ricemath.sky.next_apsis_search`](#next_apsis_search) | `jd_tt`, `distance` |
| [`ricemath.sky.next_moon_apsis`](#next_moon_apsis) | `perigee`, `jd_tt`, `distance` |
| [`ricemath.sky.next_moon_node`](#next_moon_node) | `ascending`, `jd_tt` |
| [`ricemath.sky.next_moon_quarter`](#next_moon_quarter) | `quarter`, `jd_tt` |
| [`ricemath.sky.next_solar_eclipse`](#next_solar_eclipse) | `kind`, `jd_tt`, `axis_distance` |
| [`ricemath.sky.local_solar_eclipse`](#local_solar_eclipse) | flags, `kind`, maximum, magnitude, contacts |
| [`ricemath.sky.next_solar_longitude`](#next_solar_longitude) | scalar double |
| [`ricemath.sky.nutation`](#nutation) | `longitude`, `obliquity` |
| [`ricemath.sky.parallactic_angle`](#parallactic_angle) | scalar double |
| [`ricemath.sky.phase_angle`](#phase_angle) | scalar double |
| [`ricemath.sky.planet_transit_search`](#planet_transit_search) | `has_transit`, `has_interior`, `exterior_ingress`, `interior_ingress`, `greatest`, `interior_egress`, `exterior_egress`, `min_separation` |
| [`ricemath.sky.precess_equatorial`](#precess_equatorial) | `right_ascension`, `declination` |
| [`ricemath.sky.refraction_from_apparent`](#refraction_from_apparent) | scalar double |
| [`ricemath.sky.refraction_from_true`](#refraction_from_true) | scalar double |
| [`ricemath.sky.rise_transit_set`](#rise_transit_set) | `ctx`, `out` |
| [`ricemath.sky.sun_horizontal`](#sun_horizontal) | `azimuth`, `altitude` |
| [`ricemath.sky.sun_hour_angle`](#sun_hour_angle) | scalar double |
| [`ricemath.sky.sun_position`](#sun_position) | `true_longitude`, `apparent_longitude`, `distance`, `right_ascension`, `declination` |
| [`ricemath.sky.sun_rise_set`](#sun_rise_set) | `rise`, `transit`, `set`, `has_rise`, `has_transit`, `has_set` |
| [`ricemath.sky.topocentric_equatorial`](#topocentric_equatorial) | `right_ascension`, `declination` |
| [`ricemath.sky.tt_from_ut1`](#tt_from_ut1) | scalar double |
| [`ricemath.sky.twilight`](#twilight) | `rise`, `transit`, `set`, `has_rise`, `has_transit`, `has_set` |
| [`ricemath.sky.unix_from_jd`](#unix_from_jd) | scalar double |
| [`ricemath.sky.ut1_from_tt`](#ut1_from_tt) | scalar double |
| [`ricemath.sky.version`](#version) | character vector |

### `angular_separation`

- **In plain words:** Tells you how far apart two points on the sky are, as an angle. You need it to ask if two bodies are close.

- **Call:** `ricemath.sky.angular_separation(ra1, dec1, ra2, dec2)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra1` | real numeric array or scalar (class double or any real numeric or logical) | radians | right ascension of body 1 | finite |
| `dec1` | real numeric array or scalar (class double or any real numeric or logical) | radians | declination of body 1 | finite |
| `ra2` | real numeric array or scalar (class double or any real numeric or logical) | radians | right ascension of body 2 | finite |
| `dec2` | real numeric array or scalar (class double or any real numeric or logical) | radians | declination of body 2 | finite |

- **Result:** scalar double: angle between the two bodies, radians.
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is not a number, or a declination is outside -pi/2 to pi/2. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.angular_separation(1, 0.2, 1.1, 0.3);
fprintf('%.12g\n', r);
```

Printed result:

```text
0.139205156204
```

- **Method:** It uses a formula of spherical trigonometry that stays exact for very small angles.


### `bright_limb_angle`

- **In plain words:** Tells you which way the lit edge of the Moon points in the sky. You need it to draw the Moon with the right tilt.

- **Call:** `ricemath.sky.bright_limb_angle(sun_right_ascension, sun_declination, moon_right_ascension, moon_declination)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sun_right_ascension` | real numeric array or scalar (class double or any real numeric or logical) | radians | right ascension of the Sun | finite |
| `sun_declination` | real numeric array or scalar (class double or any real numeric or logical) | radians | declination of the Sun | finite |
| `moon_right_ascension` | real numeric array or scalar (class double or any real numeric or logical) | radians | right ascension of the Moon | finite |
| `moon_declination` | real numeric array or scalar (class double or any real numeric or logical) | radians | declination of the Moon | finite |

- **Result:** scalar double: direction of the bright edge of the Moon, radians.
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is not a number, or a declination is outside -pi/2 to pi/2. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.bright_limb_angle(0.5, 0.1, 1.5, 0.2);
fprintf('%.12g\n', r);
```

Printed result:

```text
4.70168570595
```

- **Method:** It uses a formula of spherical trigonometry on the positions of the Sun and the Moon.


### `calendar_date`

- **In plain words:** Turns a Julian day number back into a calendar date. You need it to show a result to a person.

- **Call:** `ricemath.sky.calendar_date(jd)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd` | real numeric array or scalar (class double or any real numeric or logical) | Julian days | Julian day | year -9999 to 9999 (within 365250 days of J2000.0 for most functions) |

- **Result:** a scalar struct with these fields. Each field is a scalar double (a whole number is a double with a whole value) for scalar input; for array input each field has the broadcast shape:
  - `year`: none
  - `month`: none
  - `day`: none
- **Errors:**
  - `ricemath:sky:invalid_input` when `jd` is not a number, or it is outside the years -9999 to 9999. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.calendar_date(2460390.5);
fprintf('year: %.12g\n', r.year);
fprintf('month: %.12g\n', r.month);
fprintf('day: %.12g\n', r.day);
```

Printed result:

```text
year: 2024
month: 3
day: 21
```

- **Method:** It reverses the day count of `julian_day`.


### `constellation_at`

- **In plain words:** Finds the first boundary row that contains a direction after the C library precesses it to B1875.0.
- **Call:** `ricemath.sky.constellation_at(right_ascension, declination, jd_tt, boundaries)`
- **Inputs:** Right ascension and declination in radians, the mean equinox as a TT Julian day, and an N x 4 boundary matrix. Each row holds `ra_low`, `ra_high`, `dec_low` in radians and a three-byte label packed as `65536*a + 256*b + c`. Right ascension intervals include the lower bound and exclude the upper bound; declination includes the lower bound. Rows must have valid ranges and non-increasing `dec_low`. Use `[]` for an empty table. One table serves all broadcast direction inputs. No boundary table is bundled.
- **Result:** A struct with `has_match` and `abbreviation` (the packed label). Both are zero when no row matches.
- **Errors:** Invalid coordinates, dates outside the model range, or invalid boundary rows return the C status and full detail in `[result, err]`. The one-output form throws. A matrix with a shape other than N x 4 is rejected by the wrapper.
- **Example:** An empty table has no match.

```matlab
[result, err] = ricemath.sky.constellation_at(1, 0.5, 2451545, []);
fprintf('%d %d %d\n', result.has_match, result.abbreviation, isempty(err));
```

Printed result:

```text
0 0 1
```

- **Method:** Calls the existing C library, including its precession and first-row lookup. Proper motion is not applied.

### `constellation_at_b1875`

- **In plain words:** Finds the first boundary row that contains a direction already expressed in the B1875.0 mean equatorial frame.
- **Call:** `ricemath.sky.constellation_at_b1875(right_ascension, declination, boundaries)`
- **Inputs:** Right ascension and declination in radians and the same N x 4 boundary matrix as `constellation_at`. Direction inputs broadcast; the table is shared by every point.
- **Result:** A struct with `has_match` and `abbreviation` (the packed three-byte label), both zero when no row matches.
- **Errors:** Invalid coordinates or boundary rows return the C status and full detail in `[result, err]`. The one-output form throws. A matrix with a shape other than N x 4 is rejected by the wrapper.
- **Example:** An empty table has no match.

```matlab
[result, err] = ricemath.sky.constellation_at_b1875(1, 0.5, []);
fprintf('%d %d %d\n', result.has_match, result.abbreviation, isempty(err));
```

Printed result:

```text
0 0 1
```

- **Method:** Calls the existing C library's first-row lookup without precession.

### `day_of_week`

- **In plain words:** Tells you the day of the week for a Julian day. You need it to print a weekday name.

- **Call:** `ricemath.sky.day_of_week(jd)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd` | real numeric array or scalar (class double or any real numeric or logical) | Julian days | Julian day | year -9999 to 9999 (within 365250 days of J2000.0 for most functions) |

- **Result:** scalar double: day of the week, 0 for Sunday to 6 for Saturday.
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is not a number or is outside the limits in the table. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.day_of_week(2460390.5);
fprintf('%.12g\n', r);
```

Printed result:

```text
4
```

- **Method:** It takes the whole number of days of the Julian day and counts modulo 7.


### `day_of_year`

- **In plain words:** Tells you the number of a day inside its year. January 1 is day 1.

- **Call:** `ricemath.sky.day_of_year(year, month, day)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `year` | real numeric array or scalar (class double or any real numeric or logical) | none | calendar year (or decimal year for `delta_t`) | -9999 to 9999 (1583 to 9999 for `gregorian_easter`) |
| `month` | real numeric array or scalar (class double or any real numeric or logical) | none | month of the year | 1 to 12 |
| `day` | real numeric array or scalar (class double or any real numeric or logical) | none | day of the month, with the fraction of the day | 1 up to the days in the month plus 1 (not included) |

- **Result:** scalar double: ordinal day of the year, 1 to 366.
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is not a number or is outside the limits in the table. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.day_of_year(2024, 3, 20);
fprintf('%.12g\n', r);
```

Printed result:

```text
80
```

- **Method:** It adds the lengths of the earlier months, with the Gregorian leap-year rule.


### `delta_t`

- **In plain words:** Tells you how much the Earth's turning differs from a perfect clock in a given year. You need it for the time functions and for sunrise and moonrise.

- **Call:** `ricemath.sky.delta_t(year)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `year` | real numeric array or scalar (class double or any real numeric or logical) | none | calendar year (or decimal year for `delta_t`) | -9999 to 9999 (1583 to 9999 for `gregorian_easter`) |

- **Result:** scalar double: TT minus UT1, seconds.
- **Errors:**
  - `ricemath:sky:invalid_input` when `year` is not a number, or it is outside -9999 to 9999. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.delta_t(2024.5);
fprintf('%.12g\n', r);
```

Printed result:

```text
74.16796225
```

- **Method:** It uses a fixed rule that is stated in the crate documentation. It is an estimate, and it is less sure for years far from today.


### `ecliptic_to_equatorial`

- **In plain words:** Changes a place on the sky from ecliptic coordinates to right ascension and declination. You need it when a position comes as a longitude along the Sun's path.

- **Call:** `ricemath.sky.ecliptic_to_equatorial(longitude, latitude, obliquity)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `longitude` | real numeric array or scalar (class double or any real numeric or logical) | radians | longitude (east is positive); for ecliptic and galactic conversions, the sky longitude | at most 2 pi in size |
| `latitude` | real numeric array or scalar (class double or any real numeric or logical) | radians | geodetic latitude (north is positive) | -pi/2 to pi/2 |
| `obliquity` | real numeric array or scalar (class double or any real numeric or logical) | radians | tilt of the Earth's axis | finite |

- **Result:** a scalar struct with these fields. Each field is a scalar double (a whole number is a double with a whole value) for scalar input; for array input each field has the broadcast shape:
  - `right_ascension`: radians
  - `declination`: radians
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is not a number, `latitude` is outside -pi/2 to pi/2, or `obliquity` is outside -pi/2 to pi/2. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.ecliptic_to_equatorial(1, 0.1, 0.409);
fprintf('right_ascension: %.12g\n', r.right_ascension);
fprintf('declination: %.12g\n', r.declination);
```

Printed result:

```text
right_ascension: 0.93504980516
declination: 0.438490769919
```

- **Method:** It turns the coordinates about the axis by the angle of the tilt.


### `equation_of_time`

- **In plain words:** Gives the difference between the time of a sundial and the time of a clock that runs at an even rate.

- **Call:** `ricemath.sky.equation_of_time(jd_tt)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | real numeric array or scalar (class double or any real numeric or logical) | TT Julian days | Julian day in TT | within 365250 days of J2000.0 |

- **Result:** scalar double: apparent minus mean solar time, radians.
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is not a number or is outside the limits in the table. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.equation_of_time(2460390);
fprintf('%.12g\n', r);
```

Printed result:

```text
-0.0319157276562
```

- **Method:** It takes the difference between the mean longitude and the right ascension of the Sun.


### `equatorial_to_ecliptic`

- **In plain words:** Turns a place on the sky from right ascension and declination into ecliptic longitude and latitude.

- **Call:** `ricemath.sky.equatorial_to_ecliptic(right_ascension, declination, obliquity)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `right_ascension` | real numeric array or scalar (class double or any real numeric or logical) | radians | right ascension | finite |
| `declination` | real numeric array or scalar (class double or any real numeric or logical) | radians | declination | -pi/2 to pi/2 |
| `obliquity` | real numeric array or scalar (class double or any real numeric or logical) | radians | tilt of the Earth's axis | finite |

- **Result:** a scalar struct with these fields. Each field is a scalar double (a whole number is a double with a whole value) for scalar input; for array input each field has the broadcast shape:
  - `longitude`: radians
  - `latitude`: radians
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is not a number or is outside the limits in the table. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.equatorial_to_ecliptic(1, 0.1, 0.409);
fprintf('longitude: %.12g\n', r.longitude);
fprintf('latitude: %.12g\n', r.latitude);
```

Printed result:

```text
longitude: 0.98365505053
latitude: -0.24378290293
```

- **Method:** It rotates the coordinates about the vernal equinox axis by the obliquity.


### `equatorial_to_galactic`

- **In plain words:** Turns right ascension and declination into galactic longitude and latitude, the coordinates of the Milky Way.

- **Call:** `ricemath.sky.equatorial_to_galactic(right_ascension, declination)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `right_ascension` | real numeric array or scalar (class double or any real numeric or logical) | radians | right ascension | finite |
| `declination` | real numeric array or scalar (class double or any real numeric or logical) | radians | declination | -pi/2 to pi/2 |

- **Result:** a scalar struct with these fields. Each field is a scalar double (a whole number is a double with a whole value) for scalar input; for array input each field has the broadcast shape:
  - `longitude`: radians
  - `latitude`: radians
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is not a number or is outside the limits in the table. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.equatorial_to_galactic(1, 0.2);
fprintf('longitude: %.12g\n', r.longitude);
fprintf('latitude: %.12g\n', r.latitude);
```

Printed result:

```text
longitude: 3.09054389955
latitude: -0.561221009538
```

- **Method:** It rotates the coordinates with the fixed matrix of the galactic frame.


### `equatorial_to_horizontal`

- **In plain words:** Tells you where in your own sky a body is: its compass direction and its height above the horizon. You need it to point a telescope or to know if a body is up.

- **Call:** `ricemath.sky.equatorial_to_horizontal(hour_angle, declination, latitude)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hour_angle` | real numeric array or scalar (class double or any real numeric or logical) | radians | hour angle | finite |
| `declination` | real numeric array or scalar (class double or any real numeric or logical) | radians | declination | -pi/2 to pi/2 |
| `latitude` | real numeric array or scalar (class double or any real numeric or logical) | radians | geodetic latitude (north is positive) | -pi/2 to pi/2 |

- **Result:** a scalar struct with these fields. Each field is a scalar double (a whole number is a double with a whole value) for scalar input; for array input each field has the broadcast shape:
  - `azimuth`: radians
  - `altitude`: radians
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is not a number, or `declination` or `latitude` is outside -pi/2 to pi/2. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.equatorial_to_horizontal(0.5, 0.2, 0.7);
fprintf('azimuth: %.12g\n', r.azimuth);
fprintf('altitude: %.12g\n', r.altitude);
```

Printed result:

```text
azimuth: 4.00451248276
altitude: 0.904019130032
```

- **Method:** It turns the equatorial coordinates into the local frame of the observer with spherical trigonometry.


### `equinox_solstice`

- **In plain words:** Finds the time of the March or September equinox or of the June or December solstice in a given year.

- **Call:** `ricemath.sky.equinox_solstice(year, k)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `year` | real numeric array or scalar (class double or any real numeric or logical) | none | calendar year (or decimal year for `delta_t`) | -9999 to 9999 (1583 to 9999 for `gregorian_easter`) |
| `k` | real numeric array or scalar (class double or any real numeric or logical) | none | season: 0 March, 1 June, 2 September, 3 December | 0, 1, 2 or 3 |

- **Result:** scalar double: time of the event, TT Julian days.
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is not a number or is outside the limits in the table. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.equinox_solstice(2024, 0);
fprintf('%.12g\n', r);
```

Printed result:

```text
2460389.62797
```

- **Method:** It uses a series for the mean event time and a correction series.


### `galactic_to_equatorial`

- **In plain words:** Turns galactic longitude and latitude into right ascension and declination.

- **Call:** `ricemath.sky.galactic_to_equatorial(longitude, latitude)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `longitude` | real numeric array or scalar (class double or any real numeric or logical) | radians | longitude (east is positive); for ecliptic and galactic conversions, the sky longitude | at most 2 pi in size |
| `latitude` | real numeric array or scalar (class double or any real numeric or logical) | radians | geodetic latitude (north is positive) | -pi/2 to pi/2 |

- **Result:** a scalar struct with these fields. Each field is a scalar double (a whole number is a double with a whole value) for scalar input; for array input each field has the broadcast shape:
  - `right_ascension`: radians
  - `declination`: radians
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is not a number or is outside the limits in the table. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.galactic_to_equatorial(1, 0.2);
fprintf('right_ascension: %.12g\n', r.right_ascension);
fprintf('declination: %.12g\n', r.declination);
```

Printed result:

```text
right_ascension: 4.94527899542
declination: 0.467233701469
```

- **Method:** It reverses the rotation of `equatorial_to_galactic`.


### `geocentric_observer`

- **In plain words:** Tells you where an observer stands, as seen from the centre of the Earth. The Earth is a little flat, so this takes more than the latitude. You need it before `topocentric_equatorial`.

- **Call:** `ricemath.sky.geocentric_observer(latitude, height_m)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `latitude` | real numeric array or scalar (class double or any real numeric or logical) | radians | geodetic latitude (north is positive) | -pi/2 to pi/2 |
| `height_m` | real numeric array or scalar (class double or any real numeric or logical) | metres | height above the ellipsoid | finite |

- **Result:** a scalar struct with these fields. Each field is a scalar double (a whole number is a double with a whole value) for scalar input; for array input each field has the broadcast shape:
  - `rho_sin`: radians
  - `rho_cos`: radians
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is not a number, `latitude` is outside -pi/2 to pi/2, or `height_m` is outside -10000 to 100000. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.geocentric_observer(0.7, 1600);
fprintf('rho_sin: %.12g\n', r.rho_sin);
fprintf('rho_cos: %.12g\n', r.rho_cos);
```

Printed result:

```text
rho_sin: 0.640957426587
rho_cos: 0.766098744978
```

- **Method:** It uses the flattened shape of the Earth to find the distances from the equator plane and from the polar axis.


### `greenwich_apparent_sidereal_time`

- **In plain words:** Tells you the star time at Greenwich with the wobble of the axis included. Use it when you need the most exact answer.

- **Call:** `ricemath.sky.greenwich_apparent_sidereal_time(jd_ut1, jd_tt)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_ut1` | real numeric array or scalar (class double or any real numeric or logical) | UT1 Julian days | Julian day in UT1 | within 365250 days of J2000.0 |
| `jd_tt` | real numeric array or scalar (class double or any real numeric or logical) | TT Julian days | Julian day in TT | within 365250 days of J2000.0 |

- **Result:** scalar double: apparent sidereal time at Greenwich, radians.
- **Errors:**
  - `ricemath:sky:invalid_input` when `jd_ut1` or `jd_tt` is not a number, or is more than 365250 days from J2000.0. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.greenwich_apparent_sidereal_time(2460390.25, 2460390.2507);
fprintf('%.12g\n', r);
```

Printed result:

```text
1.54909929359
```

- **Method:** It adds the effect of the nutation to the mean sidereal time.


### `greenwich_mean_sidereal_time`

- **In plain words:** Tells you which part of the sky is on the meridian at Greenwich, in star time. You need it to find the hour angle of a body.

- **Call:** `ricemath.sky.greenwich_mean_sidereal_time(jd_ut1)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_ut1` | real numeric array or scalar (class double or any real numeric or logical) | UT1 Julian days | Julian day in UT1 | within 365250 days of J2000.0 |

- **Result:** scalar double: mean sidereal time at Greenwich, radians.
- **Errors:**
  - `ricemath:sky:invalid_input` when `jd_ut1` is not a number, or it is more than 365250 days from J2000.0. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.greenwich_mean_sidereal_time(2460390.25);
fprintf('%.12g\n', r);
```

Printed result:

```text
1.54911947357
```

- **Method:** It evaluates a polynomial in time that gives the angle of the Earth.


### `gregorian_easter`

- **In plain words:** Finds the month and the day of Easter Sunday in a given year, by the Gregorian calendar.

- **Call:** `ricemath.sky.gregorian_easter(year)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `year` | real numeric array or scalar (class double or any real numeric or logical) | none | calendar year (or decimal year for `delta_t`) | -9999 to 9999 (1583 to 9999 for `gregorian_easter`) |

- **Result:** a scalar struct with these fields. Each field is a scalar double (a whole number is a double with a whole value) for scalar input; for array input each field has the broadcast shape:
  - `month`: none
  - `day`: none
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is not a number or is outside the limits in the table. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.gregorian_easter(2024);
fprintf('month: %.12g\n', r.month);
fprintf('day: %.12g\n', r.day);
```

Printed result:

```text
month: 3
day: 31
```

- **Method:** It uses the standard computus, a whole-number method for the date of Easter.


### `horizontal_to_equatorial`

- **In plain words:** Turns azimuth and altitude into hour angle and declination, for a given latitude.

- **Call:** `ricemath.sky.horizontal_to_equatorial(azimuth, altitude, latitude)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `azimuth` | real numeric array or scalar (class double or any real numeric or logical) | radians | azimuth (north is 0, east is positive) | finite |
| `altitude` | real numeric array or scalar (class double or any real numeric or logical) | radians | altitude above the horizon | finite |
| `latitude` | real numeric array or scalar (class double or any real numeric or logical) | radians | geodetic latitude (north is positive) | -pi/2 to pi/2 |

- **Result:** a scalar struct with these fields. Each field is a scalar double (a whole number is a double with a whole value) for scalar input; for array input each field has the broadcast shape:
  - `hour_angle`: radians
  - `declination`: radians
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is not a number or is outside the limits in the table. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.horizontal_to_equatorial(1, 0.5, 0.7);
fprintf('hour_angle: %.12g\n', r.hour_angle);
fprintf('declination: %.12g\n', r.declination);
```

Printed result:

```text
hour_angle: 4.7951056882
declination: 0.736247264269
```

- **Method:** It reverses the rotation of `equatorial_to_horizontal`.


### `illuminated_fraction`

- **In plain words:** Tells you how much of the Moon's face is lit, from 0 (dark) to 1 (fully lit). You need it to draw the Moon or to say how bright the night is.

- **Call:** `ricemath.sky.illuminated_fraction(phase_angle)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `phase_angle` | real numeric array or scalar (class double or any real numeric or logical) | radians | phase angle | finite |

- **Result:** scalar double: lit fraction of the disc, 0 to 1.
- **Errors:**
  - `ricemath:sky:invalid_input` when `phase_angle` is not a number, or it is outside 0 to pi. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.illuminated_fraction(1.0);
fprintf('%.12g\n', r);
```

Printed result:

```text
0.770151152934
```

- **Method:** It evaluates (1 + cos of the phase angle) divided by 2.


### `jd_from_unix`

- **In plain words:** Turns Unix time, in seconds, into a Julian day. You need it to use a computer clock with the other functions.

- **Call:** `ricemath.sky.jd_from_unix(seconds)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `seconds` | real numeric array or scalar (class double or any real numeric or logical) | Unix seconds | Unix time, without leap seconds | finite |

- **Result:** scalar double: Julian day.
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is not a number or is outside the limits in the table. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.jd_from_unix(1710000000);
fprintf('%.12g\n', r);
```

Printed result:

```text
2460379.16667
```

- **Method:** It adds the Julian day of 1970-01-01 to the seconds divided by 86400.


### `julian_day`

- **In plain words:** Turns a calendar date into a Julian day number. You need it when you want to do math with dates. Use it first, before most other functions.

- **Call:** `ricemath.sky.julian_day(year, month, day)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `year` | real numeric array or scalar (class double or any real numeric or logical) | none | calendar year (or decimal year for `delta_t`) | -9999 to 9999 (1583 to 9999 for `gregorian_easter`) |
| `month` | real numeric array or scalar (class double or any real numeric or logical) | none | month of the year | 1 to 12 |
| `day` | real numeric array or scalar (class double or any real numeric or logical) | none | day of the month, with the fraction of the day | 1 up to the days in the month plus 1 (not included) |

- **Result:** scalar double: Julian day, in days.
- **Errors:**
  - `ricemath:sky:invalid_input` when the year is outside -9999 to 9999, the month is outside 1 to 12, or the day is not a number or is outside the days of that month. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.julian_day(2024, 3, 20.5);
fprintf('%.12g\n', r);
```

Printed result:

```text
2460390
```

- **Method:** It counts the days with the rules of the Gregorian calendar, which the library also uses for years before 1582.


### `lunar_shadow_radii`

- **In plain words:** Gives the sizes of the Earth shadow at the distance of the Moon: the dark inner part (umbra) and the pale outer part (penumbra).

- **Call:** `ricemath.sky.lunar_shadow_radii(jd_tt)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | real numeric array or scalar (class double or any real numeric or logical) | TT Julian days | Julian day in TT | within 365250 days of J2000.0 |

- **Result:** a scalar struct with these fields. Each field is a scalar double (a whole number is a double with a whole value) for scalar input; for array input each field has the broadcast shape:
  - `umbra`: radians
  - `penumbra`: radians
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is not a number or is outside the limits in the table. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.lunar_shadow_radii(2460390);
fprintf('umbra: %.12g\n', r.umbra);
fprintf('penumbra: %.12g\n', r.penumbra);
```

Printed result:

```text
umbra: 0.0114519017223
penumbra: 0.0209810702176
```

- **Method:** It combines the apparent radii of the Sun and of the Earth as seen from the Moon.


### `mean_obliquity`

- **In plain words:** Tells you the tilt of the Earth's axis at a given time. You need it to change between ecliptic and equatorial coordinates.

- **Call:** `ricemath.sky.mean_obliquity(jd_tt)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | real numeric array or scalar (class double or any real numeric or logical) | TT Julian days | Julian day in TT | within 365250 days of J2000.0 |

- **Result:** scalar double: mean tilt of the Earth's axis, radians.
- **Errors:**
  - `ricemath:sky:invalid_input` when `jd_tt` is not a number, or it is more than 365250 days from J2000.0. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.mean_obliquity(2460390);
fprintf('%.12g\n', r);
```

Printed result:

```text
0.409037841549
```

- **Method:** It evaluates a polynomial in time that gives the slow change of the tilt.


### `moon_horizontal`

- **In plain words:** Finds the azimuth and altitude of the Moon for a place and a time. You need it to point at the Moon.

- **Call:** `ricemath.sky.moon_horizontal(jd_ut1, delta_t, latitude, longitude, height_m)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_ut1` | real numeric array or scalar (class double or any real numeric or logical) | UT1 Julian days | Julian day in UT1 | within 365250 days of J2000.0 |
| `delta_t` | real numeric array or scalar (class double or any real numeric or logical) | seconds | TT minus UT1 | at most 1000000 in size |
| `latitude` | real numeric array or scalar (class double or any real numeric or logical) | radians | geodetic latitude (north is positive) | -pi/2 to pi/2 |
| `longitude` | real numeric array or scalar (class double or any real numeric or logical) | radians | longitude (east is positive); for ecliptic and galactic conversions, the sky longitude | at most 2 pi in size |
| `height_m` | real numeric array or scalar (class double or any real numeric or logical) | metres | height above the ellipsoid | finite |

- **Result:** a scalar struct with these fields. Each field is a scalar double (a whole number is a double with a whole value) for scalar input; for array input each field has the broadcast shape:
  - `azimuth`: radians
  - `altitude`: radians
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is not a number or is outside the limits in the table. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.moon_horizontal(2460390.25, 69, 0.7, -1.8, 1600);
fprintf('azimuth: %.12g\n', r.azimuth);
fprintf('altitude: %.12g\n', r.altitude);
```

Printed result:

```text
azimuth: 0.530903119311
altitude: -0.394230262149
```

- **Method:** It turns the topocentric Moon position into horizontal coordinates with the local sidereal time. It does not correct for refraction.


### `moon_illumination`

- **In plain words:** Tells you how lit the Moon is at a given time. It gives the elongation, the phase angle and the lit fraction in one call.

- **Call:** `ricemath.sky.moon_illumination(jd_tt)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | real numeric array or scalar (class double or any real numeric or logical) | TT Julian days | Julian day in TT | within 365250 days of J2000.0 |

- **Result:** a scalar struct with these fields. Each field is a scalar double (a whole number is a double with a whole value) for scalar input; for array input each field has the broadcast shape:
  - `elongation`: radians
  - `phase_angle`: radians
  - `illuminated_fraction`: fraction, 0 to 1
- **Errors:**
  - `ricemath:sky:invalid_input` when `jd_tt` is not a number, or it is more than 365250 days from J2000.0. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.moon_illumination(2460390);
fprintf('elongation: %.12g\n', r.elongation);
fprintf('phase_angle: %.12g\n', r.phase_angle);
fprintf('illuminated_fraction: %.12g\n', r.illuminated_fraction);
```

Printed result:

```text
elongation: 2.22963707631
phase_angle: 0.909824287425
illuminated_fraction: 0.806942232874
```

- **Method:** It finds the Sun and the Moon with `sun_position` and `moon_position`, then it finds the phase from the angle between them.


### `moon_position`

- **In plain words:** Tells you where the Moon is on the sky at a given time, and how far away it is. You need it for moonrise, eclipses and tides.

- **Call:** `ricemath.sky.moon_position(jd_tt)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | real numeric array or scalar (class double or any real numeric or logical) | TT Julian days | Julian day in TT | within 365250 days of J2000.0 |

- **Result:** a scalar struct with these fields. Each field is a scalar double (a whole number is a double with a whole value) for scalar input; for array input each field has the broadcast shape:
  - `longitude`: radians
  - `latitude`: radians
  - `distance`: km (km for the Moon, au for the Sun)
  - `parallax`: radians
  - `apparent_longitude`: radians
  - `right_ascension`: radians
  - `declination`: radians
- **Errors:**
  - `ricemath:sky:invalid_input` when `jd_tt` is not a number, or it is more than 365250 days from J2000.0. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.moon_position(2460390);
fprintf('longitude: %.12g\n', r.longitude);
fprintf('latitude: %.12g\n', r.latitude);
fprintf('distance: %.12g\n', r.distance);
fprintf('parallax: %.12g\n', r.parallax);
fprintf('apparent_longitude: %.12g\n', r.apparent_longitude);
fprintf('right_ascension: %.12g\n', r.right_ascension);
fprintf('declination: %.12g\n', r.declination);
```

Printed result:

```text
longitude: 2.23891247058
latitude: 0.08490185286
distance: 402278.283087
parallax: 0.0158557086569
apparent_longitude: 2.23889046961
right_ascension: 2.30501937187
declination: 0.39946696817
```

- **Method:** It sums the terms of a shortened lunar series.


### `moon_rise_set`

- **In plain words:** Tells you when the Moon rises, when it is highest and when it sets on a given day at a given place. The Moon can rise late, so a day can have no moonrise.

- **Call:** `ricemath.sky.moon_rise_set(jd_ut1_start, delta_t, latitude, longitude)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_ut1_start` | real numeric array or scalar (class double or any real numeric or logical) | UT1 Julian days | start of the day, as a UT1 Julian day | within 365250 days of J2000.0 |
| `delta_t` | real numeric array or scalar (class double or any real numeric or logical) | seconds | TT minus UT1 | at most 1000000 in size |
| `latitude` | real numeric array or scalar (class double or any real numeric or logical) | radians | geodetic latitude (north is positive) | -pi/2 to pi/2 |
| `longitude` | real numeric array or scalar (class double or any real numeric or logical) | radians | longitude (east is positive); for ecliptic and galactic conversions, the sky longitude | at most 2 pi in size |

- **Result:** a scalar struct with these fields. Each field is a scalar double (a whole number is a double with a whole value) for scalar input; for array input each field has the broadcast shape:
  - `rise`: UT1 Julian days (NaN when the event does not happen; this is not an error)
  - `transit`: UT1 Julian days (NaN when the event does not happen; this is not an error)
  - `set`: UT1 Julian days (NaN when the event does not happen; this is not an error)
  - `has_rise`: none (1 when the event happens, 0 when it does not)
  - `has_transit`: none (1 when the event happens, 0 when it does not)
  - `has_set`: none (1 when the event happens, 0 when it does not)
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is not a number or is outside its range, or the Moon state is not finite. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.moon_rise_set(2460390.5, 69, 0.6967, -1.8326);
fprintf('rise: %.12g\n', r.rise);
fprintf('transit: %.12g\n', r.transit);
fprintf('set: %.12g\n', r.set);
fprintf('has_rise: %.12g\n', r.has_rise);
fprintf('has_transit: %.12g\n', r.has_transit);
fprintf('has_set: %.12g\n', r.has_set);
```

Printed result:

```text
rise: 2460391.41481
transit: 2460390.68389
set: 2460390.9889
has_rise: 1
has_transit: 1
has_set: 1
```

- **Method:** It calls `rise_transit_set` with the position of the Moon.


### `moon_topocentric`

- **In plain words:** Finds where the Moon is on the sky as you see it from your place on the ground. You need it for the true place of the Moon for one observer.

- **Call:** `ricemath.sky.moon_topocentric(jd_ut1, delta_t, latitude, longitude, height_m)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_ut1` | real numeric array or scalar (class double or any real numeric or logical) | UT1 Julian days | Julian day in UT1 | within 365250 days of J2000.0 |
| `delta_t` | real numeric array or scalar (class double or any real numeric or logical) | seconds | TT minus UT1 | at most 1000000 in size |
| `latitude` | real numeric array or scalar (class double or any real numeric or logical) | radians | geodetic latitude (north is positive) | -pi/2 to pi/2 |
| `longitude` | real numeric array or scalar (class double or any real numeric or logical) | radians | longitude (east is positive); for ecliptic and galactic conversions, the sky longitude | at most 2 pi in size |
| `height_m` | real numeric array or scalar (class double or any real numeric or logical) | metres | height above the ellipsoid | finite |

- **Result:** a scalar struct with these fields. Each field is a scalar double (a whole number is a double with a whole value) for scalar input; for array input each field has the broadcast shape:
  - `right_ascension`: radians
  - `declination`: radians
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is not a number or is outside the limits in the table. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.moon_topocentric(2460390.25, 69, 0.7, -1.8, 1600);
fprintf('right_ascension: %.12g\n', r.right_ascension);
fprintf('declination: %.12g\n', r.declination);
```

Printed result:

```text
right_ascension: 2.36549062713
declination: 0.36990404592
```

- **Method:** It computes the geocentric Moon position, then shifts it for parallax with the observer position.


### `next_lunar_eclipse`

- **In plain words:** Finds the next eclipse of the Moon after a given time, its kind and its size.

- **Call:** `ricemath.sky.next_lunar_eclipse(jd_tt)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | real numeric array or scalar (class double or any real numeric or logical) | TT Julian days | Julian day in TT | within 365250 days of J2000.0 |

- **Result:** a scalar struct with these fields. Each field is a scalar double (a whole number is a double with a whole value) for scalar input; for array input each field has the broadcast shape:
  - `kind`: none (0 penumbral, 1 partial, 2 total)
  - `jd_tt`: TT Julian days
  - `separation`: radians
  - `umbral_magnitude`: lunar diameters
  - `penumbral_magnitude`: lunar diameters
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is not a number or is outside the limits in the table. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.next_lunar_eclipse(2460390);
fprintf('kind: %.12g\n', r.kind);
fprintf('jd_tt: %.12g\n', r.jd_tt);
fprintf('separation: %.12g\n', r.separation);
fprintf('umbral_magnitude: %.12g\n', r.umbral_magnitude);
fprintf('penumbral_magnitude: %.12g\n', r.penumbral_magnitude);
```

Printed result:

```text
kind: 0
jd_tt: 2460394.80177
separation: 0.0166890252748
umbral_magnitude: -0.124690330423
penumbral_magnitude: 0.98550640109
```

- **Method:** It tests each new Moon or full Moon against the shadow of the Earth and refines the time of least separation.


### `next_apsis_kepler`

- **In plain words:** Finds the next perihelion or aphelion of a planet on a two-body (Kepler) orbit that you give. It ignores the pull of other planets.

- **Call:** `ricemath.sky.next_apsis_kepler(jd_tt, apsis, epoch_jd_tt, mean_anomaly, mean_motion, semi_major_axis, eccentricity)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | real numeric array or scalar | TT Julian days | start of the search | within 365250 days of J2000.0 |
| `apsis` | real numeric array or scalar | none | 0 perihelion, 1 aphelion | 0 or 1 |
| `epoch_jd_tt` | real numeric array or scalar | TT Julian days | epoch of the orbit | finite |
| `mean_anomaly` | real numeric array or scalar | radians | mean anomaly at the epoch | finite |
| `mean_motion` | real numeric array or scalar | radians per day | mean motion | positive |
| `semi_major_axis` | real numeric array or scalar | au | semi-major axis | positive |
| `eccentricity` | real numeric array or scalar | none | eccentricity | 0 to below 1 |

- **Result:** a scalar struct with these fields. For array numeric input each field is filled per element, with the broadcast shape:
  - `jd_tt`: TT Julian day of the apsis
  - `distance`: au
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is outside the limits or has a wrong type. See the Rust documentation for the exact ranges.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.next_apsis_kepler(2460000, 0, 2451545, 0.5, 0.07, 0.387, 0.2);
fprintf('jd_tt: %.12g\n', r.jd_tt);
fprintf('distance: %.12g\n', r.distance);
```

Printed result:

```text
jd_tt: 2460065.0372
distance: 0.3096
```

- **Method:** Kepler two-body motion.


### `next_apsis_search`

- **In plain words:** Finds the next perihelion or aphelion as the extreme of a distance that you give as a function.

- **Call:** `ricemath.sky.next_apsis_search(jd_tt, apsis, step_days, distance)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | real numeric array or scalar | TT Julian days | start of the search | within 365250 days of J2000.0 |
| `apsis` | real numeric array or scalar | none | 0 perihelion, 1 aphelion | 0 or 1 |
| `step_days` | real numeric array or scalar | days | sampling step | positive |
| `distance` | function handle `@(jd_tt)` | au | gives one real scalar, the distance | finite |

- **Result:** a scalar struct with these fields. For array numeric input each field is filled per element, with the broadcast shape:
  - `jd_tt`: TT Julian day of the apsis
  - `distance`: au
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is outside the limits or has a wrong type. See the Rust documentation for the exact ranges. An error in `distance` reaches the caller.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
distance = @(jd_tt) 1 + ((jd_tt - 2451600) / 1000) ^ 2;
r = ricemath.sky.next_apsis_search(2451560, 0, 10, distance);
fprintf('jd_tt: %.6f\n', r.jd_tt);
fprintf('distance: %.12g\n', r.distance);
```

Printed result:

```text
jd_tt: 2451600.000011
distance: 1
```

- **Method:** It samples the distance with the step and refines the extreme with a golden-section search.


### `next_moon_apsis`

- **In plain words:** Finds the next time the Moon is closest to the Earth (perigee) or farthest (apogee), and how far it is.

- **Call:** `ricemath.sky.next_moon_apsis(jd_tt)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | real numeric array or scalar (class double or any real numeric or logical) | TT Julian days | Julian day in TT | within 365250 days of J2000.0 |

- **Result:** a scalar struct with these fields. Each field is a scalar double (a whole number is a double with a whole value) for scalar input; for array input each field has the broadcast shape:
  - `perigee`: none (1 perigee, 0 apogee)
  - `jd_tt`: TT Julian days
  - `distance`: km
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is not a number or is outside the limits in the table. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.next_moon_apsis(2460390);
fprintf('perigee: %.12g\n', r.perigee);
fprintf('jd_tt: %.12g\n', r.jd_tt);
fprintf('distance: %.12g\n', r.distance);
```

Printed result:

```text
perigee: 0
jd_tt: 2460393.15554
distance: 406295.230112
```

- **Method:** It steps forward in time and refines the extreme of the Moon distance.


### `next_moon_node`

- **In plain words:** Finds the next time the Moon crosses the plane of the Earth orbit, and tells if it goes north.

- **Call:** `ricemath.sky.next_moon_node(jd_tt)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | real numeric array or scalar (class double or any real numeric or logical) | TT Julian days | Julian day in TT | within 365250 days of J2000.0 |

- **Result:** a scalar struct with these fields. Each field is a scalar double (a whole number is a double with a whole value) for scalar input; for array input each field has the broadcast shape:
  - `ascending`: none (1 ascending node, 0 descending)
  - `jd_tt`: TT Julian days
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is not a number or is outside the limits in the table. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.next_moon_node(2460390);
fprintf('ascending: %.12g\n', r.ascending);
fprintf('jd_tt: %.12g\n', r.jd_tt);
```

Printed result:

```text
ascending: 0
jd_tt: 2460395.67285
```

- **Method:** It steps forward in time and refines the zero of the Moon ecliptic latitude.


### `next_moon_quarter`

- **In plain words:** Tells you the next new Moon, first quarter, full Moon or last quarter after a given time, and when it happens.

- **Call:** `ricemath.sky.next_moon_quarter(jd_tt)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | real numeric array or scalar (class double or any real numeric or logical) | TT Julian days | Julian day in TT | within 365250 days of J2000.0 |

- **Result:** a scalar struct with these fields. Each field is a scalar double (a whole number is a double with a whole value) for scalar input; for array input each field has the broadcast shape:
  - `quarter`: none (0 new, 1 first quarter, 2 full, 3 last quarter)
  - `jd_tt`: TT Julian days
- **Errors:**
  - `ricemath:sky:invalid_input` when `jd_tt` is not a number, the search leaves the range, or the search finds no quarter in ten days. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.next_moon_quarter(2460390);
fprintf('quarter: %.12g\n', r.quarter);
fprintf('jd_tt: %.12g\n', r.jd_tt);
```

Printed result:

```text
quarter: 2
jd_tt: 2460394.79307
```

- **Method:** It steps forward in time and then bisects, which means it halves the search window, until the Moon and Sun longitudes have the angle of the quarter.


### `next_solar_eclipse`

- **In plain words:** Finds the next eclipse of the Sun after a given time and its kind.

- **Call:** `ricemath.sky.next_solar_eclipse(jd_tt)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | real numeric array or scalar (class double or any real numeric or logical) | TT Julian days | Julian day in TT | within 365250 days of J2000.0 |

- **Result:** a scalar struct with these fields. Each field is a scalar double (a whole number is a double with a whole value) for scalar input; for array input each field has the broadcast shape:
  - `kind`: none (0 partial, 1 annular, 2 total)
  - `jd_tt`: TT Julian days
  - `axis_distance`: Earth equatorial radii
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is not a number or is outside the limits in the table. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.next_solar_eclipse(2460390);
fprintf('kind: %.12g\n', r.kind);
fprintf('jd_tt: %.12g\n', r.jd_tt);
fprintf('axis_distance: %.12g\n', r.axis_distance);
```

Printed result:

```text
kind: 2
jd_tt: 2460409.26317
axis_distance: 0.34367498599
```

- **Method:** It tests each new Moon for the closest approach of the Moon shadow axis to the centre of the Earth.


### `next_solar_longitude`

- **In plain words:** Finds the next time the Sun reaches a given longitude on the ecliptic. You need it for the start of a season or a solar term.

- **Call:** `ricemath.sky.next_solar_longitude(jd_tt, longitude)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | real numeric array or scalar (class double or any real numeric or logical) | TT Julian days | Julian day in TT | within 365250 days of J2000.0 |
| `longitude` | real numeric array or scalar (class double or any real numeric or logical) | radians | longitude (east is positive); for ecliptic and galactic conversions, the sky longitude | at most 2 pi in size |

- **Result:** scalar double: time of the event, TT Julian days.
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is not a number or is outside the limits in the table. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.next_solar_longitude(2460390, 1.0);
fprintf('%.12g\n', r);
```

Printed result:

```text
2460448.23125
```

- **Method:** It steps forward in time and refines the crossing of the apparent solar longitude.


### `nutation`

- **In plain words:** Tells you how much the Earth's axis wobbles at a given time. You need it when you want sky positions that are exact to a few arcseconds.

- **Call:** `ricemath.sky.nutation(jd_tt)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | real numeric array or scalar (class double or any real numeric or logical) | TT Julian days | Julian day in TT | within 365250 days of J2000.0 |

- **Result:** a scalar struct with these fields. Each field is a scalar double (a whole number is a double with a whole value) for scalar input; for array input each field has the broadcast shape:
  - `longitude`: radians
  - `obliquity`: radians
- **Errors:**
  - `ricemath:sky:invalid_input` when `jd_tt` is not a number, or it is more than 365250 days from J2000.0. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.nutation(2460390);
fprintf('longitude: %.12g\n', r.longitude);
fprintf('obliquity: %.12g\n', r.obliquity);
```

Printed result:

```text
longitude: -2.20009685932e-05
obliquity: 4.4935088397e-05
```

- **Method:** It adds the terms of a short series of the wobble.


### `parallactic_angle`

- **In plain words:** Gives the angle between the direction to the north pole of the sky and the direction to the zenith, at a body. You need it to turn a camera or a telescope.

- **Call:** `ricemath.sky.parallactic_angle(hour_angle, declination, latitude)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hour_angle` | real numeric array or scalar (class double or any real numeric or logical) | radians | hour angle | finite |
| `declination` | real numeric array or scalar (class double or any real numeric or logical) | radians | declination | -pi/2 to pi/2 |
| `latitude` | real numeric array or scalar (class double or any real numeric or logical) | radians | geodetic latitude (north is positive) | -pi/2 to pi/2 |

- **Result:** scalar double: parallactic angle, radians.
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is not a number or is outside the limits in the table. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.parallactic_angle(0.5, 0.2, 0.7);
fprintf('%.12g\n', r);
```

Printed result:

```text
0.634659194959
```

- **Method:** It uses the spherical triangle of the pole, the zenith and the body.


### `phase_angle`

- **In plain words:** Tells you the angle Sun-Moon-Earth, seen from the Moon. It is small when the Moon looks full and large when it looks new.

- **Call:** `ricemath.sky.phase_angle(elongation, sun_distance_km, moon_distance_km)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elongation` | real numeric array or scalar (class double or any real numeric or logical) | radians | angle between the Sun and the Moon | finite |
| `sun_distance_km` | real numeric array or scalar (class double or any real numeric or logical) | km | distance of the Sun | finite |
| `moon_distance_km` | real numeric array or scalar (class double or any real numeric or logical) | km | distance of the Moon | finite |

- **Result:** scalar double: phase angle, radians.
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is not a number, `elongation` is outside 0 to pi, or a distance is not above 0. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.phase_angle(1.0, 149597870.7, 384400);
fprintf('%.12g\n', r);
```

Printed result:

```text
2.13942744471
```

- **Method:** It solves the triangle Earth-Moon-Sun.


### `planet_transit_search`

- **In plain words:** Finds a transit of a planet across the Sun, as seen with the places that you give.

- **Call:** `ricemath.sky.planet_transit_search(jd_tt_start, jd_tt_end, sun_radius_km, planet_radius_km, sun, planet)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt_start` | real numeric array or scalar | TT Julian days | start of the window | within 365250 days of J2000.0 |
| `jd_tt_end` | real numeric array or scalar | TT Julian days | end of the window | 0 to 30 days after the start |
| `sun_radius_km` | real numeric array or scalar | km | radius of the Sun | positive |
| `planet_radius_km` | real numeric array or scalar | km | radius of the planet | positive |
| `sun` | function handle `@(jd_tt)` | radians, radians, au | gives `[right_ascension, declination, distance]` of the Sun | finite |
| `planet` | function handle `@(jd_tt)` | radians, radians, au | the same for the planet | finite |

- **Result:** a scalar struct with these fields. For array numeric input each field is filled per element, with the broadcast shape:
  - `has_transit`: 1 when a transit was found, else 0
  - `has_interior`: 1 when the whole disc is inside the Sun at some time, else 0
  - `exterior_ingress`: TT Julian day of the first contact
  - `interior_ingress`: TT Julian day of the second contact
  - `greatest`: TT Julian day of the least separation
  - `interior_egress`: TT Julian day of the third contact
  - `exterior_egress`: TT Julian day of the last contact
  - `min_separation`: radians, between the centres
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is outside the limits or has a wrong type. An error in `sun` or `planet` reaches the caller. Read the times only when `has_transit` is 1.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
sun = @(jd_tt) deal(0, 0, 1);
planet = @(jd_tt) deal((jd_tt - 2451600) * 0.001, 0.001, 0.3);
r = ricemath.sky.planet_transit_search(2451590, 2451610, 696000, 6052, sun, planet);
fprintf('has_transit: %d\n', r.has_transit);
fprintf('greatest: %.6f\n', r.greatest);
fprintf('min_separation: %.6f\n', r.min_separation);
```

Printed result:

```text
has_transit: 1
greatest: 2451600.000000
min_separation: 0.001000
```

- **Method:** It finds the least separation and then bisects for the contacts, where the separation equals the sum or difference of the semi-diameters.


### `precess_equatorial`

- **In plain words:** Moves a star position from one date to another to account for the slow turn of the Earth's axis (precession).

- **Call:** `ricemath.sky.precess_equatorial(right_ascension, declination, jd_tt_from, jd_tt_to)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `right_ascension` | real numeric array or scalar (class double or any real numeric or logical) | radians | right ascension | finite |
| `declination` | real numeric array or scalar (class double or any real numeric or logical) | radians | declination | -pi/2 to pi/2 |
| `jd_tt_from` | real numeric array or scalar (class double or any real numeric or logical) | TT Julian days | TT Julian day of the given position | within 365250 days of J2000.0 |
| `jd_tt_to` | real numeric array or scalar (class double or any real numeric or logical) | TT Julian days | TT Julian day to precess to | within 365250 days of J2000.0 |

- **Result:** a scalar struct with these fields. Each field is a scalar double (a whole number is a double with a whole value) for scalar input; for array input each field has the broadcast shape:
  - `right_ascension`: radians
  - `declination`: radians
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is not a number or is outside the limits in the table. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.precess_equatorial(1, 0.2, 2451545, 2460390);
fprintf('right_ascension: %.12g\n', r.right_ascension);
fprintf('declination: %.12g\n', r.declination);
```

Printed result:

```text
right_ascension: 1.00581899883
declination: 0.201265573793
```

- **Method:** It applies the precession angles between the two epochs to the equatorial coordinates.


### `refraction_from_apparent`

- **In plain words:** Tells you how much the air lifts a body that you see at a given height. Use it to find the true height from the height that you see.

- **Call:** `ricemath.sky.refraction_from_apparent(altitude, pressure_hpa, temperature_c)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | real numeric array or scalar (class double or any real numeric or logical) | radians | altitude above the horizon | finite |
| `pressure_hpa` | real numeric array or scalar (class double or any real numeric or logical) | hPa | air pressure | finite |
| `temperature_c` | real numeric array or scalar (class double or any real numeric or logical) | degrees Celsius | air temperature | finite |

- **Result:** scalar double: refraction correction, radians.
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is not a number, `altitude` is outside its range, `pressure_hpa` is below 0, or `temperature_c` is not above -273. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.refraction_from_apparent(0.1, 1010, 10);
fprintf('%.12g\n', r);
```

Printed result:

```text
0.00257256110383
```

- **Method:** It uses an empirical formula for the bending of light, scaled for pressure and temperature.


### `refraction_from_true`

- **In plain words:** Tells you how much the air lifts a body at a given true height. Use it to find the height that you will see from the true height.

- **Call:** `ricemath.sky.refraction_from_true(altitude, pressure_hpa, temperature_c)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | real numeric array or scalar (class double or any real numeric or logical) | radians | altitude above the horizon | finite |
| `pressure_hpa` | real numeric array or scalar (class double or any real numeric or logical) | hPa | air pressure | finite |
| `temperature_c` | real numeric array or scalar (class double or any real numeric or logical) | degrees Celsius | air temperature | finite |

- **Result:** scalar double: refraction correction, radians.
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is not a number, `altitude` is outside its range, `pressure_hpa` is below 0, or `temperature_c` is not above -273. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.refraction_from_true(0.1, 1010, 10);
fprintf('%.12g\n', r);
```

Printed result:

```text
0.00253344568644
```

- **Method:** It uses an empirical formula for the bending of light, scaled for pressure and temperature.


### `rise_transit_set`

- **In plain words:** Finds when any body rises, crosses the meridian and sets in one day at one place. You need it for a body that the library has no ready function for. You give the body as a small function.

- **Call:** `ricemath.sky.rise_transit_set(jd_ut1_start, delta_t, latitude, longitude, body)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_ut1_start` | real numeric array or scalar (class double or any real numeric or logical) | UT1 Julian days | start of the day, as a UT1 Julian day | within 365250 days of J2000.0 |
| `delta_t` | real numeric array or scalar (class double or any real numeric or logical) | seconds | TT minus UT1 | at most 1000000 in size |
| `latitude` | real numeric array or scalar (class double or any real numeric or logical) | radians | geodetic latitude (north is positive) | -pi/2 to pi/2 |
| `longitude` | real numeric array or scalar (class double or any real numeric or logical) | radians | longitude (east is positive); for ecliptic and galactic conversions, the sky longitude | at most 2 pi in size |
| `body` | function handle | none | function handle `@(jd_tt)` that gives `[right_ascension, declination, standard_altitude]` as three real scalars | finite |

- **Result:** a scalar struct with these fields. Each field is a scalar double (a whole number is a double with a whole value) for scalar input; for array input each field has the broadcast shape:
  - `ctx`: radians
  - `out`: radians
  The function `body` receives a scalar TT Julian day. It returns three real scalars. The event search uses hourly samples, so two crossings inside one hour can be missed.
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is not a number or is outside its range. It also fails when `body` gives a value that is not finite or a declination above pi/2 in size, or when `body` itself fails. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
body = @(jd_tt) deal(0.3, 0.1, -0.01);
r = ricemath.sky.rise_transit_set(2460390.5, 69, 0.6967, -1.8326, body);
fprintf('rise: %.12g\n', r.rise);
fprintf('transit: %.12g\n', r.transit);
fprintf('set: %.12g\n', r.set);
fprintf('has_rise: %.12g\n', r.has_rise);
fprintf('has_transit: %.12g\n', r.has_transit);
fprintf('has_set: %.12g\n', r.has_set);
```

Printed result:

```text
rise: 2460391.07514
transit: 2460391.33988
set: 2460390.60736
has_rise: 1
has_transit: 1
has_set: 1
```

- **Method:** It samples the height of the body through the day and refines each crossing of the standard altitude.


### `sun_horizontal`

- **In plain words:** Finds the azimuth and altitude of the Sun for a place and a time. You need it to know how high the Sun is.

- **Call:** `ricemath.sky.sun_horizontal(jd_ut1, delta_t, latitude, longitude)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_ut1` | real numeric array or scalar (class double or any real numeric or logical) | UT1 Julian days | Julian day in UT1 | within 365250 days of J2000.0 |
| `delta_t` | real numeric array or scalar (class double or any real numeric or logical) | seconds | TT minus UT1 | at most 1000000 in size |
| `latitude` | real numeric array or scalar (class double or any real numeric or logical) | radians | geodetic latitude (north is positive) | -pi/2 to pi/2 |
| `longitude` | real numeric array or scalar (class double or any real numeric or logical) | radians | longitude (east is positive); for ecliptic and galactic conversions, the sky longitude | at most 2 pi in size |

- **Result:** a scalar struct with these fields. Each field is a scalar double (a whole number is a double with a whole value) for scalar input; for array input each field has the broadcast shape:
  - `azimuth`: radians
  - `altitude`: radians
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is not a number or is outside the limits in the table. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.sun_horizontal(2460390.25, 69, 0.7, -1.8);
fprintf('azimuth: %.12g\n', r.azimuth);
fprintf('altitude: %.12g\n', r.altitude);
```

Printed result:

```text
azimuth: 2.74695933653
altitude: 0.835656499126
```

- **Method:** It turns the apparent Sun position into horizontal coordinates. It does not correct for refraction.


### `sun_hour_angle`

- **In plain words:** Gives the hour angle of the Sun for a time and a longitude. It is zero at solar noon.

- **Call:** `ricemath.sky.sun_hour_angle(jd_ut1, delta_t, longitude)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_ut1` | real numeric array or scalar (class double or any real numeric or logical) | UT1 Julian days | Julian day in UT1 | within 365250 days of J2000.0 |
| `delta_t` | real numeric array or scalar (class double or any real numeric or logical) | seconds | TT minus UT1 | at most 1000000 in size |
| `longitude` | real numeric array or scalar (class double or any real numeric or logical) | radians | longitude (east is positive); for ecliptic and galactic conversions, the sky longitude | at most 2 pi in size |

- **Result:** scalar double: hour angle of the Sun, westward, 0 to 2 pi radians.
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is not a number or is outside the limits in the table. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.sun_hour_angle(2460390.25, 69, -1.8);
fprintf('%.12g\n', r);
```

Printed result:

```text
6.02237585888
```

- **Method:** It takes the local apparent sidereal time minus the right ascension of the Sun.


### `sun_position`

- **In plain words:** Tells you where the Sun is on the sky at a given time. You need it for sunrise, shadows and solar panels.

- **Call:** `ricemath.sky.sun_position(jd_tt)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | real numeric array or scalar (class double or any real numeric or logical) | TT Julian days | Julian day in TT | within 365250 days of J2000.0 |

- **Result:** a scalar struct with these fields. Each field is a scalar double (a whole number is a double with a whole value) for scalar input; for array input each field has the broadcast shape:
  - `true_longitude`: radians
  - `apparent_longitude`: radians
  - `distance`: au (km for the Moon, au for the Sun)
  - `right_ascension`: radians
  - `declination`: radians
- **Errors:**
  - `ricemath:sky:invalid_input` when `jd_tt` is not a number, or it is more than 365250 days from J2000.0. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.sun_position(2460390);
fprintf('true_longitude: %.12g\n', r.true_longitude);
fprintf('apparent_longitude: %.12g\n', r.apparent_longitude);
fprintf('distance: %.12g\n', r.distance);
fprintf('right_ascension: %.12g\n', r.right_ascension);
fprintf('declination: %.12g\n', r.declination);
```

Printed result:

```text
true_longitude: 0.00657465770971
apparent_longitude: 0.00645142511847
distance: 0.995987400353
right_ascension: 0.00591911101524
declination: 0.00256614258246
```

- **Method:** It sums a short series for the orbit of the Earth and corrects the result for the wobble and for the speed of light.


### `local_solar_eclipse`

- **In plain words:** Tells you what one place sees of a solar eclipse: when the Moon first touches the Sun, when the eclipse is deepest, when it ends, and how much of the Sun is covered.

- **Call:** `ricemath.sky.local_solar_eclipse(jd_tt, delta_t, latitude, longitude, height_m)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | real numeric array or scalar (class double or any real numeric or logical) | TT Julian days | a time near the eclipse | within 365250 days of J2000.0 |
| `delta_t` | real numeric array or scalar (class double or any real numeric or logical) | seconds | TT minus UT1 | at most 1000000 in size |
| `latitude` | real numeric array or scalar (class double or any real numeric or logical) | radians | geodetic latitude (north is positive) | -pi/2 to pi/2 |
| `longitude` | real numeric array or scalar (class double or any real numeric or logical) | radians | longitude (east is positive) | finite |
| `height_m` | real numeric array or scalar (class double or any real numeric or logical) | metres | height above the ellipsoid | -10000 to 100000 |

- **Result:** a struct with these fields, each with the broadcast shape of the inputs. Times are TT Julian days and altitudes are radians. An absent part is NaN.
  - `has_eclipse`: 1 when the disks overlap within 0.25 day of `jd_tt`, else 0
  - `has_second_contact`, `has_third_contact`: 1 for a total or annular eclipse, else 0
  - `kind`: 0 partial, 1 annular, 2 total
  - `maximum_jd_tt`, `maximum_sun_altitude`: the deepest point
  - `magnitude`: fraction of the Sun diameter covered
  - `moon_sun_ratio`: Moon diameter divided by Sun diameter
  - `first_contact_jd_tt`, `first_contact_sun_altitude` and the same for `second`, `third` and `fourth`: the contacts
- A negative Sun altitude means the Sun is below the horizon. No refraction is applied.
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is not a number or is outside its range, or the input shapes cannot broadcast together. Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
- **Example:**

```matlab
r = ricemath.sky.local_solar_eclipse(2460409.26, 69, 0.57, -1.69, 150);
fprintf('kind: %.12g\n', r.kind);
fprintf('maximum_jd_tt: %.12g\n', r.maximum_jd_tt);
fprintf('magnitude: %.12g\n', r.magnitude);
fprintf('first_contact_jd_tt: %.12g\n', r.first_contact_jd_tt);
fprintf('fourth_contact_jd_tt: %.12g\n', r.fourth_contact_jd_tt);
```

Printed result:

```text
kind: 2
maximum_jd_tt: 2460409.28069
magnitude: 1.02066432402
first_contact_jd_tt: 2460409.22558
fourth_contact_jd_tt: 2460409.33629
```

- **Method:** The Rust function `local_solar_eclipse` computes it.

### `sun_rise_set`

- **In plain words:** Tells you when the Sun rises, when it is highest and when it sets on a given day at a given place.

- **Call:** `ricemath.sky.sun_rise_set(jd_ut1_start, delta_t, latitude, longitude)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_ut1_start` | real numeric array or scalar (class double or any real numeric or logical) | UT1 Julian days | start of the day, as a UT1 Julian day | within 365250 days of J2000.0 |
| `delta_t` | real numeric array or scalar (class double or any real numeric or logical) | seconds | TT minus UT1 | at most 1000000 in size |
| `latitude` | real numeric array or scalar (class double or any real numeric or logical) | radians | geodetic latitude (north is positive) | -pi/2 to pi/2 |
| `longitude` | real numeric array or scalar (class double or any real numeric or logical) | radians | longitude (east is positive); for ecliptic and galactic conversions, the sky longitude | at most 2 pi in size |

- **Result:** a scalar struct with these fields. Each field is a scalar double (a whole number is a double with a whole value) for scalar input; for array input each field has the broadcast shape:
  - `rise`: UT1 Julian days (NaN when the event does not happen; this is not an error)
  - `transit`: UT1 Julian days (NaN when the event does not happen; this is not an error)
  - `set`: UT1 Julian days (NaN when the event does not happen; this is not an error)
  - `has_rise`: none (1 when the event happens, 0 when it does not)
  - `has_transit`: none (1 when the event happens, 0 when it does not)
  - `has_set`: none (1 when the event happens, 0 when it does not)
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is not a number or is outside its range, or the Sun position has no value. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.sun_rise_set(2460390.5, 69, 0.6967, -1.8326);
fprintf('rise: %.12g\n', r.rise);
fprintf('transit: %.12g\n', r.transit);
fprintf('set: %.12g\n', r.set);
fprintf('has_rise: %.12g\n', r.has_rise);
fprintf('has_transit: %.12g\n', r.has_transit);
fprintf('has_set: %.12g\n', r.has_set);
```

Printed result:

```text
rise: 2460391.04222
transit: 2460391.29648
set: 2460390.5505
has_rise: 1
has_transit: 1
has_set: 1
```

- **Method:** It calls `rise_transit_set` with the Sun and the standard altitude of -50 arcminutes.


### `topocentric_equatorial`

- **In plain words:** Tells you where a near body, such as the Moon, appears from your place, and not from the centre of the Earth. You need it when a body is close enough that your position matters.

- **Call:** `ricemath.sky.topocentric_equatorial(right_ascension, declination, distance_km, latitude, height_m, local_sidereal_time)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `right_ascension` | real numeric array or scalar (class double or any real numeric or logical) | radians | right ascension | finite |
| `declination` | real numeric array or scalar (class double or any real numeric or logical) | radians | declination | -pi/2 to pi/2 |
| `distance_km` | real numeric array or scalar (class double or any real numeric or logical) | km | distance of the body | finite |
| `latitude` | real numeric array or scalar (class double or any real numeric or logical) | radians | geodetic latitude (north is positive) | -pi/2 to pi/2 |
| `height_m` | real numeric array or scalar (class double or any real numeric or logical) | metres | height above the ellipsoid | finite |
| `local_sidereal_time` | real numeric array or scalar (class double or any real numeric or logical) | radians | local sidereal time | finite |

- **Result:** a scalar struct with these fields. Each field is a scalar double (a whole number is a double with a whole value) for scalar input; for array input each field has the broadcast shape:
  - `right_ascension`: radians
  - `declination`: radians
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is not a number or is outside its range. The error names the first input that fails. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.topocentric_equatorial(1, 0.2, 384400, 0.7, 1600, 0.5);
fprintf('right_ascension: %.12g\n', r.right_ascension);
fprintf('declination: %.12g\n', r.declination);
```

Printed result:

```text
right_ascension: 1.00628965568
declination: 0.191681174247
```

- **Method:** It subtracts the parallax shift that the position of the observer causes.


### `tt_from_ut1`

- **In plain words:** Changes a time on the Earth-turning scale (UT1) to the smooth scale (TT). You need it when you have a clock time and a function asks for TT.

- **Call:** `ricemath.sky.tt_from_ut1(jd_ut1, delta_t)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_ut1` | real numeric array or scalar (class double or any real numeric or logical) | UT1 Julian days | Julian day in UT1 | within 365250 days of J2000.0 |
| `delta_t` | real numeric array or scalar (class double or any real numeric or logical) | seconds | TT minus UT1 | at most 1000000 in size |

- **Result:** scalar double: TT Julian day.
- **Errors:**
  - `ricemath:sky:invalid_input` when `jd_ut1` is not a number, or `delta_t` is not a number or is larger than 1000000 seconds in size. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.tt_from_ut1(2460390, 69);
fprintf('%.12g\n', r);
```

Printed result:

```text
2460390.0008
```

- **Method:** It adds `delta_t`, changed to days, to the Julian day.


### `twilight`

- **In plain words:** Tells you when the sky becomes light in the morning and dark in the evening. You choose how dark: civil, nautical or astronomical.

- **Call:** `ricemath.sky.twilight(jd_ut1_start, delta_t, latitude, longitude, kind)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_ut1_start` | real numeric array or scalar (class double or any real numeric or logical) | UT1 Julian days | start of the day, as a UT1 Julian day | within 365250 days of J2000.0 |
| `delta_t` | real numeric array or scalar (class double or any real numeric or logical) | seconds | TT minus UT1 | at most 1000000 in size |
| `latitude` | real numeric array or scalar (class double or any real numeric or logical) | radians | geodetic latitude (north is positive) | -pi/2 to pi/2 |
| `longitude` | real numeric array or scalar (class double or any real numeric or logical) | radians | longitude (east is positive); for ecliptic and galactic conversions, the sky longitude | at most 2 pi in size |
| `kind` | real numeric array or scalar (class double or any real numeric or logical) | none | twilight level: 0 civil, 1 nautical, 2 astronomical | 0, 1 or 2 |

- **Result:** a scalar struct with these fields. Each field is a scalar double (a whole number is a double with a whole value) for scalar input; for array input each field has the broadcast shape:
  - `rise`: UT1 Julian days (NaN when the event does not happen; this is not an error)
  - `transit`: UT1 Julian days (NaN when the event does not happen; this is not an error)
  - `set`: UT1 Julian days (NaN when the event does not happen; this is not an error)
  - `has_rise`: none (1 when the event happens, 0 when it does not)
  - `has_transit`: none (1 when the event happens, 0 when it does not)
  - `has_set`: none (1 when the event happens, 0 when it does not)
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is not a number or is outside its range, or the Sun position has no value. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.twilight(2460390.5, 69, 0.6967, -1.8326, 0);
fprintf('rise: %.12g\n', r.rise);
fprintf('transit: %.12g\n', r.transit);
fprintf('set: %.12g\n', r.set);
fprintf('has_rise: %.12g\n', r.has_rise);
fprintf('has_transit: %.12g\n', r.has_transit);
fprintf('has_set: %.12g\n', r.has_set);
```

Printed result:

```text
rise: 2460391.02348
transit: 2460391.29648
set: 2460390.56926
has_rise: 1
has_transit: 1
has_set: 1
```

- **Method:** It calls `rise_transit_set` with the Sun, at the depression that you chose.


### `unix_from_jd`

- **In plain words:** Turns a Julian day into Unix time, in seconds. You need it to give a result to a computer clock.

- **Call:** `ricemath.sky.unix_from_jd(jd)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd` | real numeric array or scalar (class double or any real numeric or logical) | Julian days | Julian day | year -9999 to 9999 (within 365250 days of J2000.0 for most functions) |

- **Result:** scalar double: Unix seconds.
- **Errors:**
  - `ricemath:sky:invalid_input` when an input is not a number or is outside the limits in the table. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.unix_from_jd(2460390.5);
fprintf('%.12g\n', r);
```

Printed result:

```text
1710979200
```

- **Method:** It reverses the formula of `jd_from_unix`.


### `ut1_from_tt`

- **In plain words:** Changes a time on the smooth scale (TT) to the Earth-turning scale (UT1). You need it to go back from an astronomy time to a clock time.

- **Call:** `ricemath.sky.ut1_from_tt(jd_tt, delta_t)`
- **Inputs:**

| Name | Class and size | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | real numeric array or scalar (class double or any real numeric or logical) | TT Julian days | Julian day in TT | within 365250 days of J2000.0 |
| `delta_t` | real numeric array or scalar (class double or any real numeric or logical) | seconds | TT minus UT1 | at most 1000000 in size |

- **Result:** scalar double: UT1 Julian day.
- **Errors:**
  - `ricemath:sky:invalid_input` when `jd_tt` is not a number, or `delta_t` is not a number or is larger than 1000000 seconds in size. It is also thrown when the input shapes cannot broadcast together or when an input has a wrong type (for example complex, sparse or text). Correct the input. In the two-output form, the call gives `[out, err]` and `err.kind_name` is `invalid_input`.
    Catch it with `try ... catch e`, then test `e.identifier`.
- **Example:**

```matlab
r = ricemath.sky.ut1_from_tt(2460390, 69);
fprintf('%.12g\n', r);
```

Printed result:

```text
2460389.9992
```

- **Method:** It subtracts `delta_t`, changed to days, from the Julian day.


### `version`

- **In plain words:** Gives the version text of the library. You need it to report which build you use.

- **Call:** `ricemath.sky.version()`
- **Inputs:**

None. The function takes no input.

- **Result:** character vector: the version of the library.
- **Errors:**
  - None. The function takes no input and does not fail.
- **Example:**

```matlab
fprintf('%s\n', ricemath.sky.version());
```

Printed result:

```text
0.1.2
```

- **Method:** It returns the version string of the compiled library.

## Batch calls

`ricemath.sky.mean_obliquity_batch(jd_tt)`, `ricemath.sky.greenwich_mean_sidereal_time_batch(jd_ut1)`,
`ricemath.sky.illuminated_fraction_batch(phase_angle)`, `ricemath.sky.tt_from_ut1_batch(jd_ut1, delta_t)`
and `ricemath.sky.ut1_from_tt_batch(jd_tt, delta_t)` take real numeric arrays of one size and make one call
of the C batch function. The result has the size of the input. An element with an invalid input is NaN and
the other elements are still computed. With two outputs, `[out, err] = ...` returns `err`, the error of the
first invalid element, or `[]`; its `index` field is the position of that element counted from 0, as in the C
library. With one output an invalid element raises an error. Empty arrays give empty results.

## Errors

There are two call forms:

- `out = ricemath.sky.function_name(...)`: when the call fails, it throws an error with the identifier `ricemath:sky:<kind_name>` and the error text of the core. Catch it with `try ... catch e` and read `e.identifier` and `e.message`.
- `[out, err] = ricemath.sky.function_name(...)`: when the call works, `err` is `[]`. When it fails, `out` is `[]` and `err` is a scalar struct. The call stops at the first failed element. It returns no partial array.

The fields of `err` are `status`, `kind_name`, `message`, `code`, `set`, `field` and `reason`. `code` equals `status`. The status is the error kind plus 256 times (the argument position plus one). For example, month 13 gives 513: kind 1 at argument position 1. The fields `expected`, `found`, `index`, `expected_value` and `found_value` appear only when the core sets them. The core sets none of them today.

The identifier suffixes are `invalid_input`, `no_value`, `no_convergence`, `null_pointer`, `panic` and `unknown_error` (or `unknown` for an unknown kind). The binding itself throws `ricemath:sky:invalid_input` for shapes that cannot broadcast and for input of a wrong type. When the callback of `rise_transit_set` throws an error, the one-output form throws the original identifier. The two-output form returns the failure in the error struct.

## Number types

- Inputs: full, real numeric and logical arrays are converted to `double`. Sparse, complex and non-numeric input is rejected with `ricemath:sky:invalid_input`.
- Array input: scalar expansion and broadcasting of singleton dimensions work. The result keeps the broadcast shape.
- Results: scalar results and struct fields (also the integer codes and the flags) are `double`. `version` returns a character vector.
- Single precision: the library works in `double` only. A `single` input is converted to `double`, and the result is `double`. There is no separate single-precision call.
- Units: angles are in radians. Azimuth is measured from north towards east. Longitude is positive east. TT and UT1 days are not UTC. Delta T is TT minus UT1 in seconds. Height is in metres, pressure in hPa, temperature in degrees Celsius, Moon distance in km, and Sun distance in au.
- Codes: quarter 0 new, 1 first quarter, 2 full, 3 last quarter. Twilight `kind` 0 civil, 1 nautical, 2 astronomical. `equinox_solstice` `k` 0 March, 1 June, 2 September, 3 December. Lunar eclipse `kind` 0 penumbral, 1 partial, 2 total. Solar eclipse `kind` 0 partial, 1 annular, 2 total.
- Absent events: `rise`, `transit` and `set` are NaN and the `has_*` flags are 0. This is a result, not an error.

### MATLAB and Octave differences

- Octave uses the package `ricemath-sky` (`pkg install -local`, `pkg load`). MATLAB uses `addpath` and its own compiled MEX file. The package and `build_pkg` are for Octave only.
- The MEX file is built with `mkoctfile --mex` in Octave and with `mex -R2018a` in MATLAB. Build it again for each operating system, processor type and compatible Octave version.
- The repository tests run in Octave. The MATLAB build needs a MATLAB licence, and the repository gate does not run it.

## Measured inputs

Plain calls do not change. A call with numbers gives the same result, the same errors and the same speed as before.

You can also pass a measured value in place of a number. A measured value is a scalar struct with the fields `value` and `std_dev`. Mix numbers and measured values in the original argument order. A plain number counts as exact (`std_dev` is 0). A struct array is an error. The functions with a calculated slope take measured values: the sidereal time, frame, Sun, Moon, parallax, refraction and time functions, `angular_separation`, `phase_angle` and the `next_*` event functions. `julian_day` takes a measured `day` only. A measured call takes scalars only.

Side by side:

```matlab
plain = ricemath.sky.equatorial_to_horizontal(0.7, 0.2, 0.8);
measured = ricemath.sky.equatorial_to_horizontal(struct('value', 0.7, 'std_dev', 0.001), 0.2, ...
                                                 struct('value', 0.8, 'std_dev', 0.002));
fprintf('%.6f %.6f\n', plain.altitude, measured.altitude.value);
fprintf('std_dev %.6f\n', measured.altitude.std_dev);
```

Printed result:

```text
0.727180 0.727180
std_dev 0.001220
```

The measured call returns the same nominal bits as the plain call. A function with one result gives `value`, `std_dev` and `gradient` at the top. A function with a struct result gives a struct of such records, one per field. `gradient` is a row vector: the slope of the result with respect to each input, in argument order (an exact input is included).

The inputs are independent: `std_dev` is calculated with an identity correlation matrix. For correlated inputs, use the gradient `g` yourself. The variance is the sum over i and j of `g(i) * g(j) * u(i) * u(j) * r(i, j)`, with `u` the standard deviations and `r` your correlation matrix:

```matlab
measured = ricemath.sky.equatorial_to_horizontal(struct('value', 0.7, 'std_dev', 0.001), 0.2, ...
                                                 struct('value', 0.8, 'std_dev', 0.002));
g = measured.altitude.gradient;
u = [0.001, 0, 0.002];
r = [1, 0, 0.5; 0, 1, 0; 0.5, 0, 1];
fprintf('independent %.6f\n', sqrt(sum((g .* u) .^ 2)));
fprintf('correlated %.6f\n', sqrt((g .* u) * r * (g .* u)'));
```

Printed result:

```text
independent 0.001220
correlated 0.001456
```

A measured input that is near a limit, or whose range of two standard deviations leaves its limits, makes a `ricemath:sky:near_limit` warning that names the input. The full result is kept. At a seam with no single slope, the affected outputs are `NaN`, the reason is in the `unavailable` struct, and the other outputs stay normal. If every output is lost, the call raises an error. A negative or non-finite `std_dev` raises `ricemath:sky:invalid_input` that names `std_dev`.

A RiceMath `Uncertain` handle that you store as an ordinary double cannot be recognized. The call sees a plain number, so its correlations with the other inputs are lost. Pass `value` and `std_dev` structs and use the gradient.

## Accuracy

The library is a model of the sky, not a copy of an ephemeris file. The Sun is correct to about 0.01 degree. The Moon is correct to about 10 arcseconds. The binding gives the same bits as the Rust core: the tests compare every call through MATLAB or Octave with the core, including signed zeros and NaN for absent events. The largest difference of that comparison is zero. This test checks that the binding agrees with the core. It does not measure accuracy against an independent ephemeris.

## Release notes

Newest first. Only changes that a MATLAB and Octave user can see are listed.

- **Unreleased:** MATLAB and Octave: you can use the library as `ricemath.sky`, with all 54 functions through one MEX file. Build it from a checkout of the repository. It is in no package registry.
- **0.1.1 (2026-12-08, Rust crate) and the Python and JavaScript packages (2026-12-11):** no change for MATLAB and Octave. The binding calls the same Rust core.

The full list of changes is in the [CHANGELOG.md](https://github.com/ricemath/ricemath-sky/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-sky/issues).

## Technical notes

This part is for people who maintain the binding.

### Status

The `ricemath.sky` binding covers every numerical C export through one MEX gateway. The gateway manages the C output and detail pointers. The C status of an error is described in the [C error details](https://github.com/ricemath/ricemath-sky/blob/main/docs/c-api.md#status-and-error-details). The C names and their MATLAB calls:

| C export | MATLAB call |
|---|---|
| `rm_sky_angular_separation` | `ricemath.sky.angular_separation` |
| `rm_sky_bright_limb_angle` | `ricemath.sky.bright_limb_angle` |
| `rm_sky_calendar_date` | `ricemath.sky.calendar_date` |
| `rm_sky_day_of_week` | `ricemath.sky.day_of_week` |
| `rm_sky_day_of_year` | `ricemath.sky.day_of_year` |
| `rm_sky_delta_t` | `ricemath.sky.delta_t` |
| `rm_sky_ecliptic_to_equatorial` | `ricemath.sky.ecliptic_to_equatorial` |
| `rm_sky_equation_of_time` | `ricemath.sky.equation_of_time` |
| `rm_sky_equatorial_to_ecliptic` | `ricemath.sky.equatorial_to_ecliptic` |
| `rm_sky_equatorial_to_galactic` | `ricemath.sky.equatorial_to_galactic` |
| `rm_sky_equatorial_to_horizontal` | `ricemath.sky.equatorial_to_horizontal` |
| `rm_sky_equinox_solstice` | `ricemath.sky.equinox_solstice` |
| `rm_sky_galactic_to_equatorial` | `ricemath.sky.galactic_to_equatorial` |
| `rm_sky_geocentric_observer` | `ricemath.sky.geocentric_observer` |
| `rm_sky_greenwich_apparent_sidereal_time` | `ricemath.sky.greenwich_apparent_sidereal_time` |
| `rm_sky_greenwich_mean_sidereal_time` | `ricemath.sky.greenwich_mean_sidereal_time` |
| `rm_sky_gregorian_easter` | `ricemath.sky.gregorian_easter` |
| `rm_sky_horizontal_to_equatorial` | `ricemath.sky.horizontal_to_equatorial` |
| `rm_sky_illuminated_fraction` | `ricemath.sky.illuminated_fraction` |
| `rm_sky_jd_from_unix` | `ricemath.sky.jd_from_unix` |
| `rm_sky_julian_day` | `ricemath.sky.julian_day` |
| `rm_sky_lunar_shadow_radii` | `ricemath.sky.lunar_shadow_radii` |
| `rm_sky_mean_obliquity` | `ricemath.sky.mean_obliquity` |
| `rm_sky_moon_horizontal` | `ricemath.sky.moon_horizontal` |
| `rm_sky_moon_illumination` | `ricemath.sky.moon_illumination` |
| `rm_sky_moon_position` | `ricemath.sky.moon_position` |
| `rm_sky_moon_rise_set` | `ricemath.sky.moon_rise_set` |
| `rm_sky_moon_topocentric` | `ricemath.sky.moon_topocentric` |
| `rm_sky_next_lunar_eclipse` | `ricemath.sky.next_lunar_eclipse` |
| `rm_sky_next_apsis_kepler` | `ricemath.sky.next_apsis_kepler` |
| `rm_sky_next_apsis_search` | `ricemath.sky.next_apsis_search` |
| `rm_sky_next_moon_apsis` | `ricemath.sky.next_moon_apsis` |
| `rm_sky_next_moon_node` | `ricemath.sky.next_moon_node` |
| `rm_sky_next_moon_quarter` | `ricemath.sky.next_moon_quarter` |
| `rm_sky_next_solar_eclipse` | `ricemath.sky.next_solar_eclipse` |
| `rm_sky_local_solar_eclipse` | `ricemath.sky.local_solar_eclipse` |
| `rm_sky_next_solar_longitude` | `ricemath.sky.next_solar_longitude` |
| `rm_sky_nutation` | `ricemath.sky.nutation` |
| `rm_sky_parallactic_angle` | `ricemath.sky.parallactic_angle` |
| `rm_sky_phase_angle` | `ricemath.sky.phase_angle` |
| `rm_sky_planet_transit_search` | `ricemath.sky.planet_transit_search` |
| `rm_sky_precess_equatorial` | `ricemath.sky.precess_equatorial` |
| `rm_sky_refraction_from_apparent` | `ricemath.sky.refraction_from_apparent` |
| `rm_sky_refraction_from_true` | `ricemath.sky.refraction_from_true` |
| `rm_sky_rise_transit_set` | `ricemath.sky.rise_transit_set` |
| `rm_sky_sun_horizontal` | `ricemath.sky.sun_horizontal` |
| `rm_sky_sun_hour_angle` | `ricemath.sky.sun_hour_angle` |
| `rm_sky_sun_position` | `ricemath.sky.sun_position` |
| `rm_sky_sun_rise_set` | `ricemath.sky.sun_rise_set` |
| `rm_sky_topocentric_equatorial` | `ricemath.sky.topocentric_equatorial` |
| `rm_sky_tt_from_ut1` | `ricemath.sky.tt_from_ut1` |
| `rm_sky_twilight` | `ricemath.sky.twilight` |
| `rm_sky_unix_from_jd` | `ricemath.sky.unix_from_jd` |
| `rm_sky_ut1_from_tt` | `ricemath.sky.ut1_from_tt` |
| `rm_sky_version` | `ricemath.sky.version` |

### Bits

The binding preserves the Rust core's double bits through C, including signed zeros and absent-event NaNs. Broadcasting arranges inputs; transcendental
operations remain in Rust `libm`. Replay checks model agreement, not accuracy against an independent ephemeris.

### Lint and tests

Run `nice -n 10 tools/gate.sh`. Generated wrappers are checked with `python3 -I tools/matlab/gen_mex.py --check`. The gate runs `mh_style`, `mh_lint`,
`mh_metric --ci`, and gateway C lint (GCC warnings as errors, clang-tidy and cppcheck where available), builds the MEX, and generates the native fixture stream.
`matlab/tests/run_tests.m` runs every `test_*.m` file's `%!test` blocks: bits, shapes, errors, callbacks, fixture replay, documentation and package
installation. The Octave test step must finish within one minute.

The current gate calls an undefined `have` helper for its optional MATLAB steps; it can print `GATE GREEN` while skipping those steps. Until the gate is
repaired, run the checks explicitly after the build above:

```sh
mh_style matlab
mh_lint matlab
mh_metric --ci matlab
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-sky-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_SKY_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

MATLAB lint exceptions use only `% mh:ignore_style -- <reason>` or `%| pragma Justify(mh_metric, "<metric>", "<reason>");` on the smallest item. Generated files
belong to `tools/matlab/gen_mex.py`; do not edit them by hand. `test_docs.m` compares the following code and output byte for byte and reports the first
differing output line. `test_pkg.m` installs into a temporary prefix and package list in a fresh Octave process, loads the package without checkout paths, calls
it, uninstalls it and removes temporary folders with `onCleanup`.

`test_docs.m` also runs each example block of this page and compares its printed result with the text block after it.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

`local_solar_eclipse_u`: not exported; this Rust uncertainty form requires a separate matlab binding task.
