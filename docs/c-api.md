# ricemath-sky, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-sky/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sky/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sky/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sky/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sky/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-sky/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-sky/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sky/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sky/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sky/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sky/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sky/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sky/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sky/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sky/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sky/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sky/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sky/blob/main/vb/README.md)

`ricemath-sky` is a library of astronomy math. A library is a set of ready-made functions that a program can call. You give it a date, a place on Earth, or the position of a star. It gives you back an answer that you can use in your own program.

The library answers everyday questions about the sky. When does the Sun rise at my house? When does it get dark? Is the Moon full tonight? How high is the Moon above the horizon right now?

Weather apps, garden planners, photo planners, boat and hiking tools, and school projects use questions like these. The library reads no data file and needs no network. It is small, and it gives the same answer on every computer.

Example: you want to know when the Sun sets in Denver on a given day. You call `sun_rise_set` with the day, the latitude and the longitude of Denver. It gives you the time of sunrise, solar noon and sunset.

The library is a model, not a perfect copy of the sky. The Sun is correct to about 0.01 degree. The Moon is correct to about 10 arcseconds. That is good enough for planning, for display and for teaching.

This page is for the C language. The C library is a thin layer over the Rust crate. It gives the same numbers as the crate, bit for bit. The header also works in C++.

Quick links: [Install](#install), [Quick start](#quick-start), [Functions](#functions), [Errors](#errors), [Number types](#number-types), [Accuracy](#accuracy).

## Install

The C library is in this repository. It is in no package registry. You build it from a checkout of the repository.

- **You need:** a C99 compiler (`cc`), a Rust toolchain (Rust 1.85 or newer) and `cargo`.
- **Platforms:** Linux is tested. The library also builds as a static library for the microcontroller target `thumbv7em-none-eabihf`, without `std`.
- **Import line:** `#include "ricemath_sky.h"`. The header is `capi/include/ricemath_sky.h`.
- **Shared library:** the library names itself `libricemath_sky_capi.so` (Linux) or `@rpath/libricemath_sky_capi.dylib` (macOS), not a build folder, so a program finds it through an rpath or a standard folder where it is installed; during development, set `LD_LIBRARY_PATH` (`DYLD_LIBRARY_PATH` on macOS) to the folder with the library.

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

This library holds a panic handler. Firmware must link only one Rust static library. The archive is in `target/thumbv7em-none-eabihf/release/`.

## Prebuilt archives

Download the C archives from [GitHub Releases](https://github.com/ricemath/ricemath-sky/releases).
The workflow builds archives for these targets.
The normal archive of a target is first in its group and is the one to use.

| Target | Level | System | Archive |
|---|---|---|---|
| `x86_64-unknown-linux-gnu` | baseline (normal, recommended) | Linux x86_64 (Ubuntu 24.04) | `.tar.gz` |
| `aarch64-unknown-linux-gnu` | baseline (normal, recommended) | Linux ARM64 (Ubuntu 24.04) | `.tar.gz` |
| `x86_64-apple-darwin` | baseline (normal, recommended) | macOS Intel | `.tar.gz` |
| `aarch64-apple-darwin` | baseline (normal, recommended) | macOS Apple silicon | `.tar.gz` |
| `x86_64-pc-windows-msvc` | baseline (normal, recommended) | Windows x86_64 | `.zip` |
| `aarch64-pc-windows-msvc` | baseline (normal, recommended) | Windows ARM64 | `.zip` |
| `x86_64-unknown-linux-gnu` | `x86-64-v3` | Linux x86_64, processor level v3 | `.tar.gz` |
| `x86_64-unknown-linux-gnu` | `x86-64-v4` | Linux x86_64, processor level v4 | `.tar.gz` |
| `x86_64-pc-windows-msvc` | `x86-64-v3` | Windows x86_64, processor level v3 | `.zip` |
| `x86_64-pc-windows-msvc` | `x86-64-v4` | Windows x86_64, processor level v4 | `.zip` |

The level archives are named `ricemath-sky-capi-<version>-<target>-<level>`.
They use `-C target-cpu=<level>` and `-C target-feature=-fma`, so no fused multiply-add changes a result bit.
Each one is replayed against the results of the baseline build before it is packed.
If the build runner has no `x86-64-v4` processor, the archive is built and not run.
The release text then says `<target> x86-64-v4: built and not run`.

To see the level of a processor on Linux, run:

```sh
/lib64/ld-linux-x86-64.so.2 --help
```

The list at the end shows lines such as `x86-64-v3 (supported, searched)`.
A program stops on a processor below the level of its archive.
Use the normal archive when you do not know the level.

The name is `ricemath-sky-capi-<version>-<target>.tar.gz`.
Windows uses `ricemath-sky-capi-<version>-<target>.zip`.
Each archive has a directory with the same name, without the archive suffix.
It contains `include/ricemath_sky.h`, the libraries in `lib/`, and the licence files.
Windows includes the DLL, its import library, and the static library.
Linux and macOS include shared and static libraries.
The Linux libraries need a system compatible with Ubuntu 24.04.

Download `SHA256SUMS.txt` from the same release.
Put it in the directory with the archives.
To check all the archives, run:

```sh
sha256sum -c SHA256SUMS.txt
```

If you download only one archive, select its line from `SHA256SUMS.txt` before you run the check.
Each checked archive must show `OK`.
Do not use an archive if its check fails.
Extract the archive after the check.
Use the header and libraries from the same archive.

A `v<version>` or `c-v<version>` tag uploads the archives to its GitHub Release.
The tag must match the versions in `Cargo.toml` and `capi/Cargo.toml`.
A manual workflow run builds archives for inspection.
It does not create or update a release.
The workflow fixes the Rust version and uses `Cargo.lock`.
Archive entries use fixed order, permissions, and timestamps.

## Quick start

This program gets a result. It finds sunrise and sunset at Greenwich on 21 June 2024.

```c
#include "ricemath_sky.h"
#include <stdio.h>

int main(void) {
    double jd = 0.0;
    rm_sky_day_events sun = {0};
    const double latitude = 51.48 * (3.141592653589793 / 180.0);
    if (rm_sky_julian_day(2024, 6, 21.0, &jd, NULL) != 0) { return 1; }
    if (rm_sky_sun_rise_set(jd, 74.17, latitude, 0.0, &sun, NULL) != 0) { return 1; }
    (void)printf("sunrise %.6f\nsunset %.6f\n", sun.rise, sun.set);
    return 0;
}
```

It prints times as UT1 Julian days:

```output
sunrise 2460482.654743
sunset 2460483.347923
```

This program shows an error. Month 13 does not exist. The call gives a status code, and `detail` says which input was wrong.

```c
#include "ricemath_sky.h"
#include <stdio.h>

int main(void) {
    double jd = 0.0;
    rm_sky_error_detail detail = {0};
    int32_t code = rm_sky_julian_day(2024, 13, 1.0, &jd, &detail);
    if (code != 0) {
        (void)printf("code %d, kind %s, argument %d\n", (int)code,
                     rm_sky_error_kind_name(code), (int)code / 256 - 1);
        (void)printf("field %s: %s\n", detail.field, detail.reason);
    }
    return 0;
}
```

It prints:

```output
code 513, kind invalid_input, argument 1
field month: must be in 1 ..= 12
```

The complete C99 program [capi/examples/example.c](https://github.com/ricemath/ricemath-sky/blob/main/capi/examples/example.c) computes midsummer events at Greenwich and prints the detail of an invalid month. It builds with both the static and the shared library. Each run prints this output:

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

## Functions

All names have the prefix `rm_sky_`. The section of each function is under its short name, such as `julian_day`. The C name is `rm_sky_julian_day`.

Rules for all functions:

- Each function returns an `int32_t` status. 0 means success. Read [Errors](#errors) for the other values.
- The arguments are the inputs, in the order of the Rust function. Then comes `out`, a pointer to the result. Then comes `detail`, a pointer to an error record. `detail` can be null.
- `out` must not be null. On failure, `out` is not changed.
- Angles are radians. Times are Julian days in the scale that the argument name gives: TT or UT1, not UTC. Delta T is TT minus UT1, in seconds.
- Every number must be finite. Most time inputs must be within 365250 days of J2000.0 (Julian day 2451545.0).

Index of the sections:

- Time: [`julian_day`](#julian_day), [`calendar_date`](#calendar_date), [`delta_t`](#delta_t), [`tt_from_ut1`](#tt_from_ut1), [`ut1_from_tt`](#ut1_from_tt)
- Frames: [`mean_obliquity`](#mean_obliquity), [`nutation`](#nutation), [`ecliptic_to_equatorial`](#ecliptic_to_equatorial), [`equatorial_to_horizontal`](#equatorial_to_horizontal), [`greenwich_mean_sidereal_time`](#greenwich_mean_sidereal_time), [`greenwich_apparent_sidereal_time`](#greenwich_apparent_sidereal_time), [`angular_separation`](#angular_separation)
- Positions: [`sun_position`](#sun_position), [`moon_position`](#moon_position)
- Observer and atmosphere: [`geocentric_observer`](#geocentric_observer), [`topocentric_equatorial`](#topocentric_equatorial), [`refraction_from_apparent`](#refraction_from_apparent), [`refraction_from_true`](#refraction_from_true)
- Events: [`rise_transit_set`](#rise_transit_set), [`sun_rise_set`](#sun_rise_set), [`twilight`](#twilight), [`moon_rise_set`](#moon_rise_set)
- Illumination and phases: [`phase_angle`](#phase_angle), [`illuminated_fraction`](#illuminated_fraction), [`bright_limb_angle`](#bright_limb_angle), [`moon_illumination`](#moon_illumination), [`next_moon_quarter`](#next_moon_quarter)
- More C functions: the [table of all 50 functions](#all-50-functions) lists 23 more.

Each example is a short C function. It needs the two lines `#include "ricemath_sky.h"` and `#include <stdio.h>` at the top. The test of this page compiles each example, runs it, and compares its output with the text under it.

### `julian_day`

- **In plain words:** Turns a calendar date into a Julian day number. You need it when you want to do math with dates. Use it first, before most other functions.

- **Call:** `int32_t rm_sky_julian_day(int32_t year, uint32_t month, double day, double *out, rm_sky_error_detail *detail);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `year` | `int32_t` | years | astronomical year (year 0 is 1 BC) | -9999 to 9999 |
  | `month` | `uint32_t` | none | month number | 1 to 12 |
  | `day` | `double` | days | day of the month, with the fraction of the day (0.5 is noon) | from 1 up to, but not including, the days in the month plus 1 |
  | `out` | `double *` | days | receives the Julian day | not null |
  | `detail` | `rm_sky_error_detail *` | none | receives error detail | null is allowed |

- **Result:** `*out` is the Julian day, a `double`, in days. It has the same time scale as the date that you gave.

- **Errors:** kind 1 (`invalid_input`) when the year is outside -9999 to 9999 (correct `year`), the month is outside 1 to 12 (correct `month`), or the day is not a number or is outside the days of that month (correct `day`). A `year` or `month` that does not fit the C type also gives kind 1.

- **Example:** noon on 21 June 2024.

  ```c
  static void example(void) {
      double jd = 0.0;
      if (rm_sky_julian_day(2024, 6, 21.5, &jd, NULL) != 0) { return; }
      (void)printf("%.1f\n", jd);
  }
  ```

  ```output
  2460483.0
  ```

- **Method:** It counts the days with the rules of the Gregorian calendar, which the library also uses for years before 1582.

### `calendar_date`

- **In plain words:** Turns a Julian day number back into a calendar date. You need it to show a result to a person.

- **Call:** `int32_t rm_sky_calendar_date(double jd, rm_sky_calendar_date_values *out, rm_sky_error_detail *detail);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `jd` | `double` | days | Julian day | must give a year from -9999 to 9999 |
  | `out` | `rm_sky_calendar_date_values *` | see Result | receives the date | not null |
  | `detail` | `rm_sky_error_detail *` | none | receives error detail | null is allowed |

- **Result:** a `rm_sky_calendar_date_values` with `year` (`int32_t`, astronomical year), `month` (`uint32_t`, 1 to 12) and `day` (`double`, days, with the fraction of the day).

- **Errors:** kind 1 (`invalid_input`) when `jd` is not a number, or it is outside the years -9999 to 9999. Correct `jd`.

- **Example:** the Julian day 2460482.75 is 6 hours after 0 h on 21 June 2024. The `day` field is 21.25, which is 21 days and a quarter of a day.

  ```c
  static void example(void) {
      rm_sky_calendar_date_values date = {0};
      if (rm_sky_calendar_date(2460482.75, &date, NULL) != 0) { return; }
      (void)printf("%d-%02u-%.2f\n", (int)date.year, date.month, date.day);
  }
  ```

  ```output
  2024-06-21.25
  ```

- **Method:** It reverses the day count of `julian_day`.

### `delta_t`

- **In plain words:** Tells you how much the Earth's turning differs from a perfect clock in a given year. You need it for the time functions and for sunrise and moonrise.

- **Call:** `int32_t rm_sky_delta_t(double year, double *out, rm_sky_error_detail *detail);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `year` | `double` | years | year with a fraction (2026.5 is the middle of 2026) | -9999 to 9999 |
  | `out` | `double *` | seconds | receives Delta T | not null |
  | `detail` | `rm_sky_error_detail *` | none | receives error detail | null is allowed |

- **Result:** `*out` is Delta T, a `double`, in seconds (TT minus UT1).

- **Errors:** kind 1 (`invalid_input`) when `year` is not a number, or it is outside -9999 to 9999. Correct `year`.

- **Example:** Delta T in the middle of 2024.

  ```c
  static void example(void) {
      double seconds = 0.0;
      if (rm_sky_delta_t(2024.5, &seconds, NULL) != 0) { return; }
      (void)printf("%.3f s\n", seconds);
  }
  ```

  ```output
  74.168 s
  ```

- **Method:** It uses a fixed rule that is stated in the crate documentation. It is an estimate, and it is less sure for years far from today.

### `tt_from_ut1`

- **In plain words:** Changes a time on the Earth-turning scale (UT1) to the smooth scale (TT). You need it when you have a clock time and a function asks for TT.

- **Call:** `int32_t rm_sky_tt_from_ut1(double jd_ut1, double delta_t, double *out, rm_sky_error_detail *detail);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `jd_ut1` | `double` | days | Julian day in UT1 | finite |
  | `delta_t` | `double` | seconds | TT minus UT1 | at most 1000000 in size |
  | `out` | `double *` | days | receives the Julian day in TT | not null |
  | `detail` | `rm_sky_error_detail *` | none | receives error detail | null is allowed |

- **Result:** `*out` is the Julian day in TT, a `double`, in days.

- **Errors:** kind 1 (`invalid_input`) when `jd_ut1` is not a number (correct `jd_ut1`), or `delta_t` is not a number or is larger than 1000000 seconds in size (correct `delta_t`).

- **Example:** TT for 0 h UT1 on 21 June 2024.

  ```c
  static void example(void) {
      double tt = 0.0;
      if (rm_sky_tt_from_ut1(2460482.5, 74.168, &tt, NULL) != 0) { return; }
      (void)printf("%.9f\n", tt);
  }
  ```

  ```output
  2460482.500858426
  ```

- **Method:** It adds `delta_t`, changed to days, to the Julian day.

### `ut1_from_tt`

- **In plain words:** Changes a time on the smooth scale (TT) to the Earth-turning scale (UT1). You need it to go back from an astronomy time to a clock time.

- **Call:** `int32_t rm_sky_ut1_from_tt(double jd_tt, double delta_t, double *out, rm_sky_error_detail *detail);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `jd_tt` | `double` | days | Julian day in TT | finite |
  | `delta_t` | `double` | seconds | TT minus UT1 | at most 1000000 in size |
  | `out` | `double *` | days | receives the Julian day in UT1 | not null |
  | `detail` | `rm_sky_error_detail *` | none | receives error detail | null is allowed |

- **Result:** `*out` is the Julian day in UT1, a `double`, in days.

- **Errors:** kind 1 (`invalid_input`) when `jd_tt` is not a number (correct `jd_tt`), or `delta_t` is not a number or is larger than 1000000 seconds in size (correct `delta_t`).

- **Example:** the reverse of the `tt_from_ut1` example.

  ```c
  static void example(void) {
      double ut1 = 0.0;
      if (rm_sky_ut1_from_tt(2460482.500858426, 74.168, &ut1, NULL) != 0) { return; }
      (void)printf("%.9f\n", ut1);
  }
  ```

  ```output
  2460482.500000000
  ```

- **Method:** It subtracts `delta_t`, changed to days, from the Julian day.

### `mean_obliquity`

- **In plain words:** Tells you the tilt of the Earth's axis at a given time. You need it to change between ecliptic and equatorial coordinates.

- **Call:** `int32_t rm_sky_mean_obliquity(double jd_tt, double *out, rm_sky_error_detail *detail);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `jd_tt` | `double` | days | Julian day in TT | within 365250 days of J2000.0 |
  | `out` | `double *` | radians | receives the tilt | not null |
  | `detail` | `rm_sky_error_detail *` | none | receives error detail | null is allowed |

- **Result:** `*out` is the mean tilt of the axis, a `double`, in radians. It is about 0.409 radians.

- **Errors:** kind 1 (`invalid_input`) when `jd_tt` is not a number, or it is more than 365250 days from J2000.0. Correct `jd_tt`.

- **Example:** the tilt on 21 June 2024.

  ```c
  static void example(void) {
      double obliquity = 0.0;
      if (rm_sky_mean_obliquity(2460482.5, &obliquity, NULL) != 0) { return; }
      (void)printf("%.9f rad\n", obliquity);
  }
  ```

  ```output
  0.409037267 rad
  ```

- **Method:** It evaluates a polynomial in time that gives the slow change of the tilt.

### `nutation`

- **In plain words:** Tells you how much the Earth's axis wobbles at a given time. You need it when you want sky positions that are exact to a few arcseconds.

- **Call:** `int32_t rm_sky_nutation(double jd_tt, rm_sky_nutation_values *out, rm_sky_error_detail *detail);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `jd_tt` | `double` | days | Julian day in TT | within 365250 days of J2000.0 |
  | `out` | `rm_sky_nutation_values *` | see Result | receives the wobble | not null |
  | `detail` | `rm_sky_error_detail *` | none | receives error detail | null is allowed |

- **Result:** a `rm_sky_nutation_values` with `longitude` and `obliquity`, both `double`, small angles in radians.

- **Errors:** kind 1 (`invalid_input`) when `jd_tt` is not a number, or it is more than 365250 days from J2000.0. Correct `jd_tt`.

- **Example:**

  ```c
  static void example(void) {
      rm_sky_nutation_values n = {0};
      if (rm_sky_nutation(2460482.5, &n, NULL) != 0) { return; }
      (void)printf("longitude %.9f rad, obliquity %.9f rad\n", n.longitude, n.obliquity);
  }
  ```

  ```output
  longitude -0.000016967 rad, obliquity 0.000040034 rad
  ```

- **Method:** It adds the terms of a short series of the wobble.

### `ecliptic_to_equatorial`

- **In plain words:** Changes a place on the sky from ecliptic coordinates to right ascension and declination. You need it when a position comes as a longitude along the Sun's path.

- **Call:** `int32_t rm_sky_ecliptic_to_equatorial(double longitude, double latitude, double obliquity, rm_sky_equatorial *out, rm_sky_error_detail *detail);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `longitude` | `double` | radians | ecliptic longitude | any finite number |
  | `latitude` | `double` | radians | ecliptic latitude | -pi/2 to pi/2 |
  | `obliquity` | `double` | radians | tilt of the axis; use `mean_obliquity` | -pi/2 to pi/2 |
  | `out` | `rm_sky_equatorial *` | see Result | receives the position | not null |
  | `detail` | `rm_sky_error_detail *` | none | receives error detail | null is allowed |

- **Result:** a `rm_sky_equatorial` with `right_ascension` (0 up to 2 pi) and `declination`, both `double`, in radians.

- **Errors:** kind 1 (`invalid_input`) when an input is not a number, `latitude` is outside -pi/2 to pi/2, or `obliquity` is outside -pi/2 to pi/2. Correct the input that `field` names.

- **Example:** the point at ecliptic longitude 90 degrees, on the ecliptic.

  ```c
  static void example(void) {
      rm_sky_equatorial eq = {0};
      const double deg = 3.141592653589793 / 180.0;
      if (rm_sky_ecliptic_to_equatorial(90.0 * deg, 0.0, 23.4393 * deg, &eq, NULL) != 0) { return; }
      (void)printf("ra %.6f rad, dec %.6f rad\n", eq.right_ascension, eq.declination);
  }
  ```

  ```output
  ra 1.570796 rad, dec 0.409093 rad
  ```

- **Method:** It turns the coordinates about the axis by the angle of the tilt.

### `equatorial_to_horizontal`

- **In plain words:** Tells you where in your own sky a body is: its compass direction and its height above the horizon. You need it to point a telescope or to know if a body is up.

- **Call:** `int32_t rm_sky_equatorial_to_horizontal(double hour_angle, double declination, double latitude, rm_sky_horizontal *out, rm_sky_error_detail *detail);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `hour_angle` | `double` | radians | hour angle of the body | any finite number |
  | `declination` | `double` | radians | declination of the body | -pi/2 to pi/2 |
  | `latitude` | `double` | radians | latitude of the observer | -pi/2 to pi/2 |
  | `out` | `rm_sky_horizontal *` | see Result | receives the direction | not null |
  | `detail` | `rm_sky_error_detail *` | none | receives error detail | null is allowed |

- **Result:** a `rm_sky_horizontal` with `azimuth` (0 up to 2 pi, from the north to the east) and `altitude`, both `double`, in radians.

- **Errors:** kind 1 (`invalid_input`) when an input is not a number, or `declination` or `latitude` is outside -pi/2 to pi/2. Correct the input that `field` names.

- **Example:** a body with declination 20 degrees, on the meridian, seen at latitude 51.48 degrees. It is due south, so the azimuth is pi.

  ```c
  static void example(void) {
      rm_sky_horizontal h = {0};
      const double deg = 3.141592653589793 / 180.0;
      if (rm_sky_equatorial_to_horizontal(0.0, 20.0 * deg, 51.48 * deg, &h, NULL) != 0) { return; }
      (void)printf("azimuth %.6f rad, altitude %.6f rad\n", h.azimuth, h.altitude);
  }
  ```

  ```output
  azimuth 3.141593 rad, altitude 1.021367 rad
  ```

- **Method:** It turns the equatorial coordinates into the local frame of the observer with spherical trigonometry.

### `greenwich_mean_sidereal_time`

- **In plain words:** Tells you which part of the sky is on the meridian at Greenwich, in star time. You need it to find the hour angle of a body.

- **Call:** `int32_t rm_sky_greenwich_mean_sidereal_time(double jd_ut1, double *out, rm_sky_error_detail *detail);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `jd_ut1` | `double` | days | Julian day in UT1 | within 365250 days of J2000.0 |
  | `out` | `double *` | radians | receives the sidereal time | not null |
  | `detail` | `rm_sky_error_detail *` | none | receives error detail | null is allowed |

- **Result:** `*out` is the mean sidereal time at Greenwich, a `double`, in radians, from 0 up to 2 pi.

- **Errors:** kind 1 (`invalid_input`) when `jd_ut1` is not a number, or it is more than 365250 days from J2000.0. Correct `jd_ut1`.

- **Example:**

  ```c
  static void example(void) {
      double angle = 0.0;
      if (rm_sky_greenwich_mean_sidereal_time(2460482.5, &angle, NULL) != 0) { return; }
      (void)printf("%.9f rad\n", angle);
  }
  ```

  ```output
  4.706873353 rad
  ```

- **Method:** It evaluates a polynomial in time that gives the angle of the Earth.

### `greenwich_apparent_sidereal_time`

- **In plain words:** Tells you the star time at Greenwich with the wobble of the axis included. Use it when you need the most exact answer.

- **Call:** `int32_t rm_sky_greenwich_apparent_sidereal_time(double jd_ut1, double jd_tt, double *out, rm_sky_error_detail *detail);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `jd_ut1` | `double` | days | Julian day in UT1 | within 365250 days of J2000.0 |
  | `jd_tt` | `double` | days | the same instant in TT | within 365250 days of J2000.0 |
  | `out` | `double *` | radians | receives the sidereal time | not null |
  | `detail` | `rm_sky_error_detail *` | none | receives error detail | null is allowed |

- **Result:** `*out` is the apparent sidereal time at Greenwich, a `double`, in radians, from 0 up to 2 pi.

- **Errors:** kind 1 (`invalid_input`) when `jd_ut1` or `jd_tt` is not a number, or is more than 365250 days from J2000.0. Correct the input that `field` names.

- **Example:**

  ```c
  static void example(void) {
      double angle = 0.0;
      if (rm_sky_greenwich_apparent_sidereal_time(2460482.5, 2460482.500858426, &angle, NULL) != 0) { return; }
      (void)printf("%.9f rad\n", angle);
  }
  ```

  ```output
  4.706857786 rad
  ```

- **Method:** It adds the effect of the nutation to the mean sidereal time.

### `angular_separation`

- **In plain words:** Tells you how far apart two points on the sky are, as an angle. You need it to ask if two bodies are close.

- **Call:** `int32_t rm_sky_angular_separation(double ra1, double dec1, double ra2, double dec2, double *out, rm_sky_error_detail *detail);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ra1`, `ra2` | `double` | radians | right ascensions of the two points | any finite number |
  | `dec1`, `dec2` | `double` | radians | declinations of the two points | -pi/2 to pi/2 |
  | `out` | `double *` | radians | receives the angle | not null |
  | `detail` | `rm_sky_error_detail *` | none | receives error detail | null is allowed |

- **Result:** `*out` is the angle between the two points, a `double`, in radians, from 0 to pi.

- **Errors:** kind 1 (`invalid_input`) when an input is not a number, or a declination is outside -pi/2 to pi/2. Correct the input that `field` names.

- **Example:**

  ```c
  static void example(void) {
      double angle = 0.0;
      if (rm_sky_angular_separation(0.0, 0.0, 1.0, 0.5, &angle, NULL) != 0) { return; }
      (void)printf("%.9f rad\n", angle);
  }
  ```

  ```output
  1.076786745 rad
  ```

- **Method:** It uses a formula of spherical trigonometry that stays exact for very small angles.

### `sun_position`

- **In plain words:** Tells you where the Sun is on the sky at a given time. You need it for sunrise, shadows and solar panels.

- **Call:** `int32_t rm_sky_sun_position(double jd_tt, rm_sky_sun_position_values *out, rm_sky_error_detail *detail);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `jd_tt` | `double` | days | Julian day in TT | within 365250 days of J2000.0 |
  | `out` | `rm_sky_sun_position_values *` | see Result | receives the position | not null |
  | `detail` | `rm_sky_error_detail *` | none | receives error detail | null is allowed |

- **Result:** a `rm_sky_sun_position_values` with `true_longitude`, `apparent_longitude`, `distance` (in astronomical units), `right_ascension` and `declination`, all `double`. Angles are in radians. The error is about 0.01 degree.

- **Errors:** kind 1 (`invalid_input`) when `jd_tt` is not a number, or it is more than 365250 days from J2000.0. Correct `jd_tt`.

- **Example:**

  ```c
  static void example(void) {
      rm_sky_sun_position_values sun = {0};
      if (rm_sky_sun_position(2460482.500858426, &sun, NULL) != 0) { return; }
      (void)printf("true_longitude %.6f\napparent_longitude %.6f\ndistance %.6f\n",
                   sun.true_longitude, sun.apparent_longitude, sun.distance);
      (void)printf("right_ascension %.6f\ndeclination %.6f\n", sun.right_ascension, sun.declination);
  }
  ```

  ```output
  true_longitude 1.573131
  apparent_longitude 1.573014
  distance 1.016242
  right_ascension 1.573214
  declination 0.409080
  ```

- **Method:** It sums a short series for the orbit of the Earth and corrects the result for the wobble and for the speed of light.

### `moon_position`

- **In plain words:** Tells you where the Moon is on the sky at a given time, and how far away it is. You need it for moonrise, eclipses and tides.

- **Call:** `int32_t rm_sky_moon_position(double jd_tt, rm_sky_moon_position_values *out, rm_sky_error_detail *detail);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `jd_tt` | `double` | days | Julian day in TT | within 365250 days of J2000.0 |
  | `out` | `rm_sky_moon_position_values *` | see Result | receives the position | not null |
  | `detail` | `rm_sky_error_detail *` | none | receives error detail | null is allowed |

- **Result:** a `rm_sky_moon_position_values` with ecliptic `longitude`, `latitude` and `apparent_longitude`, `right_ascension`, `declination`, `parallax` (all in radians) and `distance` (in kilometres). All fields are `double`. The error is about 10 arcseconds.

- **Errors:** kind 1 (`invalid_input`) when `jd_tt` is not a number, or it is more than 365250 days from J2000.0. Correct `jd_tt`.

- **Example:**

  ```c
  static void example(void) {
      rm_sky_moon_position_values moon = {0};
      if (rm_sky_moon_position(2460482.500858426, &moon, NULL) != 0) { return; }
      (void)printf("longitude %.6f\nlatitude %.6f\ndistance %.3f\nparallax %.6f\n",
                   moon.longitude, moon.latitude, moon.distance, moon.parallax);
      (void)printf("apparent_longitude %.6f\nright_ascension %.6f\ndeclination %.6f\n",
                   moon.apparent_longitude, moon.right_ascension, moon.declination);
  }
  ```

  ```output
  longitude 4.486935
  latitude -0.079229
  distance 384401.311
  parallax 0.016593
  apparent_longitude 4.486918
  right_ascension 4.458817
  declination -0.476975
  ```

- **Method:** It sums the terms of a shortened lunar series.

### `geocentric_observer`

- **In plain words:** Tells you where an observer stands, as seen from the centre of the Earth. The Earth is a little flat, so this takes more than the latitude. You need it before `topocentric_equatorial`.

- **Call:** `int32_t rm_sky_geocentric_observer(double latitude, double height_m, rm_sky_observer_position *out, rm_sky_error_detail *detail);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `latitude` | `double` | radians | geodetic latitude | -pi/2 to pi/2 |
  | `height_m` | `double` | metres | height above sea level | -10000 to 100000 |
  | `out` | `rm_sky_observer_position *` | see Result | receives the position | not null |
  | `detail` | `rm_sky_error_detail *` | none | receives error detail | null is allowed |

- **Result:** a `rm_sky_observer_position` with `rho_sin` and `rho_cos`, both `double`. They are lengths in units of the equatorial radius of the Earth.

- **Errors:** kind 1 (`invalid_input`) when an input is not a number, `latitude` is outside -pi/2 to pi/2, or `height_m` is outside -10000 to 100000. Correct the input that `field` names.

- **Example:** latitude 0.8984 radians (51.5 degrees), 100 metres high.

  ```c
  static void example(void) {
      rm_sky_observer_position p = {0};
      if (rm_sky_geocentric_observer(0.8984, 100.0, &p, NULL) != 0) { return; }
      (void)printf("rho_sin %.6f\nrho_cos %.6f\n", p.rho_sin, p.rho_cos);
  }
  ```

  ```output
  rho_sin 0.778703
  rho_cos 0.624152
  ```

- **Method:** It uses the flattened shape of the Earth to find the distances from the equator plane and from the polar axis.

### `topocentric_equatorial`

- **In plain words:** Tells you where a near body, such as the Moon, appears from your place, and not from the centre of the Earth. You need it when a body is close enough that your position matters.

- **Call:** `int32_t rm_sky_topocentric_equatorial(double right_ascension, double declination, double distance_km, double latitude, double height_m, double local_sidereal_time, rm_sky_equatorial *out, rm_sky_error_detail *detail);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `right_ascension` | `double` | radians | right ascension seen from the centre of the Earth | finite |
  | `declination` | `double` | radians | declination seen from the centre of the Earth | -pi/2 to pi/2 |
  | `distance_km` | `double` | kilometres | distance of the body | above 0 |
  | `latitude` | `double` | radians | geodetic latitude of the observer | -pi/2 to pi/2 |
  | `height_m` | `double` | metres | height of the observer | -10000 to 100000 |
  | `local_sidereal_time` | `double` | radians | sidereal time at the observer | finite |
  | `out` | `rm_sky_equatorial *` | see Result | receives the position | not null |
  | `detail` | `rm_sky_error_detail *` | none | receives error detail | null is allowed |

- **Result:** a `rm_sky_equatorial` with the new `right_ascension` and `declination`, both `double`, in radians.

- **Errors:** kind 1 (`invalid_input`) when an input is not a number or is outside its range. The error names the first input that fails in `field`. Correct that input.

- **Example:** the Moon at 384400 km seen from latitude 0.8984 radians.

  ```c
  static void example(void) {
      rm_sky_equatorial eq = {0};
      if (rm_sky_topocentric_equatorial(1.0, 0.2, 384400.0, 0.8984, 100.0, 2.0, &eq, NULL) != 0) { return; }
      (void)printf("ra %.6f rad, dec %.6f rad\n", eq.right_ascension, eq.declination);
  }
  ```

  ```output
  ra 0.991057 rad, dec 0.188348 rad
  ```

- **Method:** It subtracts the parallax shift that the position of the observer causes.

### `refraction_from_apparent`

- **In plain words:** Tells you how much the air lifts a body that you see at a given height. Use it to find the true height from the height that you see.

- **Call:** `int32_t rm_sky_refraction_from_apparent(double altitude, double pressure_hpa, double temperature_c, double *out, rm_sky_error_detail *detail);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `altitude` | `double` | radians | the height that you see above the horizon | -2 degrees to pi/2 |
  | `pressure_hpa` | `double` | hectopascals | air pressure | zero or more |
  | `temperature_c` | `double` | degrees Celsius | air temperature | above -273 |
  | `out` | `double *` | radians | receives the lift by the air | not null |
  | `detail` | `rm_sky_error_detail *` | none | receives error detail | null is allowed |

- **Result:** `*out` is the lift by the air, a `double`, in radians.

- **Errors:** kind 1 (`invalid_input`) when an input is not a number, `altitude` is outside its range, `pressure_hpa` is below 0, or `temperature_c` is not above -273. Correct the input that `field` names.

- **Example:** a body that you see at 0.1 radians, in 1010 hPa and 10 degrees Celsius.

  ```c
  static void example(void) {
      double lift = 0.0;
      if (rm_sky_refraction_from_apparent(0.1, 1010.0, 10.0, &lift, NULL) != 0) { return; }
      (void)printf("%.9f rad\n", lift);
  }
  ```

  ```output
  0.002572561 rad
  ```

- **Method:** It uses an empirical formula for the bending of light, scaled for pressure and temperature.

### `refraction_from_true`

- **In plain words:** Tells you how much the air lifts a body at a given true height. Use it to find the height that you will see from the true height.

- **Call:** `int32_t rm_sky_refraction_from_true(double altitude, double pressure_hpa, double temperature_c, double *out, rm_sky_error_detail *detail);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `altitude` | `double` | radians | the true height above the horizon | -2 degrees to pi/2 |
  | `pressure_hpa` | `double` | hectopascals | air pressure | zero or more |
  | `temperature_c` | `double` | degrees Celsius | air temperature | above -273 |
  | `out` | `double *` | radians | receives the lift by the air | not null |
  | `detail` | `rm_sky_error_detail *` | none | receives error detail | null is allowed |

- **Result:** `*out` is the lift by the air, a `double`, in radians.

- **Errors:** kind 1 (`invalid_input`) when an input is not a number, `altitude` is outside its range, `pressure_hpa` is below 0, or `temperature_c` is not above -273. Correct the input that `field` names.

- **Example:** a body at the true height of 0.1 radians, in 1010 hPa and 10 degrees Celsius.

  ```c
  static void example(void) {
      double lift = 0.0;
      if (rm_sky_refraction_from_true(0.1, 1010.0, 10.0, &lift, NULL) != 0) { return; }
      (void)printf("%.9f rad\n", lift);
  }
  ```

  ```output
  0.002533446 rad
  ```

- **Method:** It uses an empirical formula for the bending of light, scaled for pressure and temperature.

### `rise_transit_set`

- **In plain words:** Finds when any body rises, crosses the meridian and sets in one day at one place. You need it for a body that the library has no ready function for. You give the body as a small function.

- **Call:** `int32_t rm_sky_rise_transit_set(double jd_ut1_start, double delta_t, double latitude, double longitude, rm_sky_body_fn body, void *ctx, rm_sky_day_events *out, rm_sky_error_detail *detail);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `jd_ut1_start` | `double` | days | start of the day, as a UT1 Julian day | within 365250 days of J2000.0 |
  | `delta_t` | `double` | seconds | TT minus UT1 | at most 1000000 in size |
  | `latitude` | `double` | radians | geodetic latitude | -pi/2 to pi/2 |
  | `longitude` | `double` | radians | longitude, east is positive | at most 2 pi in size |
  | `body` | `rm_sky_body_fn` | none | callback that gives the state of the body for a TT time | not null |
  | `ctx` | `void *` | none | passed unchanged to `body` | null is allowed |
  | `out` | `rm_sky_day_events *` | see Result | receives the events | not null |
  | `detail` | `rm_sky_error_detail *` | none | receives error detail | null is allowed |

  The callback has this type. It runs on the calling thread. It writes a complete `rm_sky_body_state` (`right_ascension`, `declination` and `standard_altitude`, all radians) and returns 0 on success. It must not unwind across the C boundary. It must not keep the `out` pointer. Its context must stay valid for the call.

  ```c
  int32_t body(void *ctx, double jd_tt, rm_sky_body_state *out);
  ```

- **Result:** a `rm_sky_day_events` with `rise`, `transit` and `set` (`double`, UT1 days) and the flags `has_rise`, `has_transit` and `has_set` (`int32_t`, 0 or 1). An event that does not happen that day has flag 0 and its time is NaN. That is not an error.

- **Errors:** kind 1 (`invalid_input`) when an input is not a number or is outside its range (correct the input that `field` names). Kind 1 at argument 4 (code 1281) when `body` returns a value that is not 0; make the callback return 0. Kind 1 also when `body` gives a value that is not finite or a declination above pi/2 in size. Kind 4 (`null_pointer`) when `body` or `out` is null.

- **Example:** a fixed star at declination 0.2 radians. The context passes the declination to the callback.

  ```c
  static int32_t star(void *ctx, double jd_tt, rm_sky_body_state *out) {
      (void)jd_tt;
      out->right_ascension = 1.0;
      out->declination = *(const double *)ctx;
      out->standard_altitude = -0.0145;
      return 0;
  }

  static void example(void) {
      double declination = 0.2;
      rm_sky_day_events e = {0};
      if (rm_sky_rise_transit_set(2460482.5, 74.168, 0.8984, 0.0, star, &declination, &e, NULL) != 0) { return; }
      (void)printf("rise %.6f\ntransit %.6f\nset %.6f\n", e.rise, e.transit, e.set);
  }
  ```

  ```output
  rise 2460482.614825
  transit 2460482.908916
  set 2460483.203006
  ```

- **Method:** It samples the height of the body through the day and refines each crossing of the standard altitude. The samples are one hour apart, so two crossings within an hour can be missed.

### `sun_rise_set`

- **In plain words:** Tells you when the Sun rises, when it is highest and when it sets on a given day at a given place.

- **Call:** `int32_t rm_sky_sun_rise_set(double jd_ut1_start, double delta_t, double latitude, double longitude, rm_sky_day_events *out, rm_sky_error_detail *detail);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `jd_ut1_start` | `double` | days | start of the day, as a UT1 Julian day | within 365250 days of J2000.0 |
  | `delta_t` | `double` | seconds | TT minus UT1 | at most 1000000 in size |
  | `latitude` | `double` | radians | geodetic latitude | -pi/2 to pi/2 |
  | `longitude` | `double` | radians | longitude, east is positive | at most 2 pi in size |
  | `out` | `rm_sky_day_events *` | see Result | receives the events | not null |
  | `detail` | `rm_sky_error_detail *` | none | receives error detail | null is allowed |

- **Result:** a `rm_sky_day_events` with `rise`, `transit` and `set` as UT1 Julian days, and the flags `has_rise`, `has_transit` and `has_set`. Near the poles, in polar day or night, the rise and set flags can be 0. Then the time is NaN.

- **Errors:** kind 1 (`invalid_input`) when an input is not a number or is outside its range (correct the input that `field` names). Kind 2 (`no_value`) when the Sun position has no value.

- **Example:** the Sun at Greenwich, on 21 June 2024.

  ```c
  static void example(void) {
      rm_sky_day_events e = {0};
      if (rm_sky_sun_rise_set(2460482.5, 74.168, 0.8984, 0.0, &e, NULL) != 0) { return; }
      (void)printf("rise %.6f\ntransit %.6f\nset %.6f\n", e.rise, e.transit, e.set);
  }
  ```

  ```output
  rise 2460482.654764
  transit 2460483.001341
  set 2460483.347902
  ```

- **Method:** It calls `rise_transit_set` with the Sun and the standard altitude of -50 arcminutes.

### `twilight`

- **In plain words:** Tells you when the sky becomes light in the morning and dark in the evening. You choose how dark: civil, nautical or astronomical.

- **Call:** `int32_t rm_sky_twilight(double jd_ut1_start, double delta_t, double latitude, double longitude, int32_t kind, rm_sky_day_events *out, rm_sky_error_detail *detail);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `jd_ut1_start` | `double` | days | start of the day, as a UT1 Julian day | within 365250 days of J2000.0 |
  | `delta_t` | `double` | seconds | TT minus UT1 | at most 1000000 in size |
  | `latitude` | `double` | radians | geodetic latitude | -pi/2 to pi/2 |
  | `longitude` | `double` | radians | longitude, east is positive | at most 2 pi in size |
  | `kind` | `int32_t` | code | `RM_SKY_TWILIGHT_CIVIL` (0, Sun 6 degrees below the horizon), `RM_SKY_TWILIGHT_NAUTICAL` (1, 12 degrees) or `RM_SKY_TWILIGHT_ASTRONOMICAL` (2, 18 degrees) | 0, 1 or 2 |
  | `out` | `rm_sky_day_events *` | see Result | receives the events | not null |
  | `detail` | `rm_sky_error_detail *` | none | receives error detail | null is allowed |

- **Result:** a `rm_sky_day_events`. `rise` is dawn, `transit` is solar noon and `set` is dusk. A missing event has its flag at 0 and its time is NaN.

- **Errors:** kind 1 (`invalid_input`) when an input is not a number or is outside its range, or `kind` is not 0, 1 or 2 (correct the input that `field` names). Kind 2 (`no_value`) when the Sun position has no value.

- **Example:** civil twilight at Greenwich, on 21 June 2024.

  ```c
  static void example(void) {
      rm_sky_day_events e = {0};
      if (rm_sky_twilight(2460482.5, 74.168, 0.8984, 0.0, RM_SKY_TWILIGHT_CIVIL, &e, NULL) != 0) { return; }
      (void)printf("dawn %.6f\nnoon %.6f\ndusk %.6f\n", e.rise, e.transit, e.set);
  }
  ```

  ```output
  dawn 2460482.621638
  noon 2460483.001341
  dusk 2460483.381022
  ```

- **Method:** It calls `rise_transit_set` with the Sun, at the depression that you chose.

### `moon_rise_set`

- **In plain words:** Tells you when the Moon rises, when it is highest and when it sets on a given day at a given place. The Moon can rise late, so a day can have no moonrise.

- **Call:** `int32_t rm_sky_moon_rise_set(double jd_ut1_start, double delta_t, double latitude, double longitude, rm_sky_day_events *out, rm_sky_error_detail *detail);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `jd_ut1_start` | `double` | days | start of the day, as a UT1 Julian day | within 365250 days of J2000.0 |
  | `delta_t` | `double` | seconds | TT minus UT1 | at most 1000000 in size |
  | `latitude` | `double` | radians | geodetic latitude | -pi/2 to pi/2 |
  | `longitude` | `double` | radians | longitude, east is positive | at most 2 pi in size |
  | `out` | `rm_sky_day_events *` | see Result | receives the events | not null |
  | `detail` | `rm_sky_error_detail *` | none | receives error detail | null is allowed |

- **Result:** a `rm_sky_day_events` with `rise`, `transit` and `set` and the flags `has_rise`, `has_transit` and `has_set`. A missing event has its flag at 0 and its time is NaN.

- **Errors:** kind 1 (`invalid_input`) when an input is not a number or is outside its range, or the Moon state is not finite. Correct the input that `field` names.

- **Example:** the Moon at Greenwich, on 21 June 2024. The Moon sets first and then rises later in the same UT1 day, so `set` is before `rise`.

  ```c
  static void example(void) {
      rm_sky_day_events e = {0};
      if (rm_sky_moon_rise_set(2460482.5, 74.168, 0.8984, 0.0, &e, NULL) != 0) { return; }
      (void)printf("has_rise %d rise %.6f\nhas_set %d set %.6f\n", (int)e.has_rise, e.rise, (int)e.has_set, e.set);
  }
  ```

  ```output
  has_rise 1 rise 2460483.363382
  has_set 1 set 2460482.600080
  ```

- **Method:** It calls `rise_transit_set` with the position of the Moon.

### `phase_angle`

- **In plain words:** Tells you the angle Sun-Moon-Earth, seen from the Moon. It is small when the Moon looks full and large when it looks new.

- **Call:** `int32_t rm_sky_phase_angle(double elongation, double sun_distance_km, double moon_distance_km, double *out, rm_sky_error_detail *detail);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `elongation` | `double` | radians | angle between the Sun and the Moon in the sky | 0 to pi |
  | `sun_distance_km` | `double` | kilometres | distance from the Earth to the Sun | above 0 |
  | `moon_distance_km` | `double` | kilometres | distance from the Earth to the Moon | above 0 |
  | `out` | `double *` | radians | receives the phase angle | not null |
  | `detail` | `rm_sky_error_detail *` | none | receives error detail | null is allowed |

- **Result:** `*out` is the phase angle, a `double`, in radians, from 0 to pi.

- **Errors:** kind 1 (`invalid_input`) when an input is not a number, `elongation` is outside 0 to pi, or a distance is not above 0. Correct the input that `field` names.

- **Example:** a Moon that is 0.5 radians from the Sun is nearly new, so the phase angle is large.

  ```c
  static void example(void) {
      double angle = 0.0;
      if (rm_sky_phase_angle(0.5, 149597870.7, 384400.0, &angle, NULL) != 0) { return; }
      (void)printf("%.9f rad\n", angle);
  }
  ```

  ```output
  2.640357960 rad
  ```

- **Method:** It solves the triangle Earth-Moon-Sun.

### `illuminated_fraction`

- **In plain words:** Tells you how much of the Moon's face is lit, from 0 (dark) to 1 (fully lit). You need it to draw the Moon or to say how bright the night is.

- **Call:** `int32_t rm_sky_illuminated_fraction(double phase_angle, double *out, rm_sky_error_detail *detail);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `phase_angle` | `double` | radians | phase angle | 0 to pi |
  | `out` | `double *` | none | receives the lit fraction | not null |
  | `detail` | `rm_sky_error_detail *` | none | receives error detail | null is allowed |

- **Result:** `*out` is the lit fraction, a `double`, from 0 to 1.

- **Errors:** kind 1 (`invalid_input`) when `phase_angle` is not a number, or it is outside 0 to pi. Correct `phase_angle`.

- **Example:**

  ```c
  static void example(void) {
      double fraction = 0.0;
      if (rm_sky_illuminated_fraction(1.0, &fraction, NULL) != 0) { return; }
      (void)printf("%.9f\n", fraction);
  }
  ```

  ```output
  0.770151153
  ```

- **Method:** It evaluates (1 + cos of the phase angle) divided by 2.

### `bright_limb_angle`

- **In plain words:** Tells you which way the lit edge of the Moon points in the sky. You need it to draw the Moon with the right tilt.

- **Call:** `int32_t rm_sky_bright_limb_angle(double sun_right_ascension, double sun_declination, double moon_right_ascension, double moon_declination, double *out, rm_sky_error_detail *detail);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `sun_right_ascension` | `double` | radians | right ascension of the Sun | finite |
  | `sun_declination` | `double` | radians | declination of the Sun | -pi/2 to pi/2 |
  | `moon_right_ascension` | `double` | radians | right ascension of the Moon | finite |
  | `moon_declination` | `double` | radians | declination of the Moon | -pi/2 to pi/2 |
  | `out` | `double *` | radians | receives the angle of the lit edge | not null |
  | `detail` | `rm_sky_error_detail *` | none | receives error detail | null is allowed |

- **Result:** `*out` is the angle of the lit edge, a `double`, in radians. It is measured from the north point of the Moon to the east.

- **Errors:** kind 1 (`invalid_input`) when an input is not a number, or a declination is outside -pi/2 to pi/2. Correct the input that `field` names.

- **Example:**

  ```c
  static void example(void) {
      double angle = 0.0;
      if (rm_sky_bright_limb_angle(1.5, 0.4, 1.0, 0.2, &angle, NULL) != 0) { return; }
      (void)printf("%.9f rad\n", angle);
  }
  ```

  ```output
  1.106641584 rad
  ```

- **Method:** It uses a formula of spherical trigonometry on the positions of the Sun and the Moon.

### `moon_illumination`

- **In plain words:** Tells you how lit the Moon is at a given time. It gives the elongation, the phase angle and the lit fraction in one call.

- **Call:** `int32_t rm_sky_moon_illumination(double jd_tt, rm_sky_moon_illumination_values *out, rm_sky_error_detail *detail);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `jd_tt` | `double` | days | Julian day in TT | within 365250 days of J2000.0 |
  | `out` | `rm_sky_moon_illumination_values *` | see Result | receives the phase data | not null |
  | `detail` | `rm_sky_error_detail *` | none | receives error detail | null is allowed |

- **Result:** a `rm_sky_moon_illumination_values` with `elongation`, `phase_angle` (both in radians) and `illuminated_fraction` (from 0 to 1). All fields are `double`.

- **Errors:** kind 1 (`invalid_input`) when `jd_tt` is not a number, or it is more than 365250 days from J2000.0. Correct `jd_tt`.

- **Example:**

  ```c
  static void example(void) {
      rm_sky_moon_illumination_values m = {0};
      if (rm_sky_moon_illumination(2460482.500858426, &m, NULL) != 0) { return; }
      (void)printf("elongation %.6f\nphase_angle %.6f\nilluminated_fraction %.6f\n",
                   m.elongation, m.phase_angle, m.illuminated_fraction);
  }
  ```

  ```output
  elongation 2.900739
  phase_angle 0.240252
  illuminated_fraction 0.985639
  ```

- **Method:** It finds the Sun and the Moon with `sun_position` and `moon_position`, then it finds the phase from the angle between them.

### `next_moon_quarter`

- **In plain words:** Tells you the next new Moon, first quarter, full Moon or last quarter after a given time, and when it happens.

- **Call:** `int32_t rm_sky_next_moon_quarter(double jd_tt, rm_sky_moon_quarter *out, rm_sky_error_detail *detail);`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `jd_tt` | `double` | days | Julian day in TT | within 365250 days of J2000.0; the search needs up to ten more days inside that range |
  | `out` | `rm_sky_moon_quarter *` | see Result | receives the quarter | not null |
  | `detail` | `rm_sky_error_detail *` | none | receives error detail | null is allowed |

- **Result:** a `rm_sky_moon_quarter` with `quarter` (`int32_t` code: `RM_SKY_QUARTER_NEW` 0, `RM_SKY_QUARTER_FIRST_QUARTER` 1, `RM_SKY_QUARTER_FULL` 2, `RM_SKY_QUARTER_LAST_QUARTER` 3; -1 for an unknown quarter) and `jd_tt` (`double`), the time of the event in TT days.

- **Errors:** kind 1 (`invalid_input`) when `jd_tt` is not a number, or the search leaves the range (correct `jd_tt`). Kind 3 (`no_convergence`) or kind 2 (`no_value`) when the search finds no quarter in ten days.

- **Example:** code 2 is a full Moon.

  ```c
  static void example(void) {
      rm_sky_moon_quarter q = {0};
      if (rm_sky_next_moon_quarter(2460482.500858426, &q, NULL) != 0) { return; }
      (void)printf("quarter %d at %.6f\n", (int)q.quarter, q.jd_tt);
  }
  ```

  ```output
  quarter 2 at 2460483.548077
  ```

- **Method:** It steps forward in time and then bisects, which means it halves the search window, until the Moon and Sun longitudes have the angle of the quarter.

### All 50 functions

The C library has 50 functions. The 27 above have their own sections. This table lists all of them. Arguments list inputs only. Append a pointer to the result as `out` and an optional error detail pointer. Unless the table says otherwise, numerical inputs are doubles, angles are radians, `jd_tt` is TT days, `jd_ut1` and `jd_ut1_start` are UT1 days, and `delta_t` is seconds. Result struct fields use the units in [Number types](#number-types).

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

Lunar eclipse kinds use `RM_SKY_LUNAR_ECLIPSE_*`. Solar eclipse kinds use `RM_SKY_SOLAR_ECLIPSE_*`. The header also declares more functions that the table does not list; read `capi/include/ricemath_sky.h`.

## Errors

Every function that can fail returns an `int32_t` status. 0 (`RM_SKY_OK`) means success. Any other value is an error. The status is `kind + 256 * (position + 1)` when a C argument is identified. The position is zero-based and counts `out`. A code with no position is the kind alone.

For example, month 13 gives 513: kind 1 at position 1. For a positioned error, `code / 256 - 1` gives the position. Do not use it for an error with no position. `rm_sky_error_kind(code)` returns `code & 255`.

| Kind | Constant | `rm_sky_error_kind_name(code)` |
|---|---|---|
| 1 | `RM_SKY_INVALID_INPUT` | `invalid_input` |
| 2 | `RM_SKY_NO_VALUE` | `no_value` |
| 3 | `RM_SKY_NO_CONVERGENCE` | `no_convergence` |
| 4 | `RM_SKY_NULL_POINTER` | `null_pointer` |
| 5 | `RM_SKY_PANIC` | `panic` |
| 6 | `RM_SKY_UNKNOWN_ERROR` | `unknown_error` |

- **Kind 1, `invalid_input`:** an input is not a number or is outside its limits. Correct the input that `field` names.
- **Kind 2, `no_value`:** the math has no answer for these inputs.
- **Kind 3, `no_convergence`:** a search did not end. Try other inputs.
- **Kind 4, `null_pointer`:** `out` or the body callback is null. Pass a valid pointer. A null `detail` is never an error.
- **Kind 5, `panic`:** an internal Rust panic was caught. Report it as a bug.
- **Kind 6, `unknown_error`:** an error that the C layer does not know. Report it as a bug.

The name helper returns `ok` for 0 and `unknown` for an unrecognized kind. `rm_sky_version(void)` returns the crate version string. Both string helpers return static, zero-terminated text. Do not modify or free it.

### The error detail

`detail` is caller-owned. Null is allowed. The library writes the whole struct once per call. On success every byte is zero. On failure `code` is the returned status, `field` is the core input name, and `reason` is the core reason or a fixed C layer text (for example, `the pointer is null`). The status identifies the C argument. `field` can name an input internal to the core. Strings are UTF-8, zero-terminated and truncated at a character boundary to fit their arrays.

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

Presence bits are `RM_SKY_DETAIL_EXPECTED` (1), `RM_SKY_DETAIL_FOUND` (2), `RM_SKY_DETAIL_INDEX` (4), `RM_SKY_DETAIL_EXPECTED_VALUE` (8), and `RM_SKY_DETAIL_FOUND_VALUE` (16). This library gives no numeric error values: `set` is always 0 and all optional numeric fields are zero.

### Pointers, panics and threads

The library checks null pointers, converts inputs, calls the core, writes `out` only on success, writes `detail`, then returns the status. On failure, `out` is unchanged. A null `out` or body callback gives kind 4 with its C argument position. A null `detail` is never an error. Other non-null pointers must be valid, aligned and writable for their types. The library cannot check this. `detail` must not overlap any other argument. The library does not check overlap.

Each call in progress needs its own detail struct. There is no stored error state. Calls can run at the same time on any thread. Callers synchronize shared outputs and callback contexts. With `std`, an unwinding internal Rust panic is caught and returns kind 5. Abort panics cannot be caught. Without `std`, there is no unwind catch, and the microcontroller panic handler loops. Callbacks must never unwind.

## Number types

All real inputs and outputs are `double`. The library has no single-precision (`float`) function. Counts and codes use `int32_t` and `uint32_t`. All structs have C layout. The fields are listed in order.

Angles are radians. Right ascension, azimuth and sidereal time are in `[0, 2*pi)`. Latitude-type coordinates are in `[-pi/2, pi/2]`. Times are Julian days in the scale that the argument names: TT or UT1, not UTC. Delta T means TT minus UT1, in seconds.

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
| `rm_sky_error_detail` | Status, presence bits, optional numbers and text; layout in [Errors](#errors) |

An absent event has `has_* = 0` and its time is NaN. A present event has flag 1. An absent rise or set is a successful call, including polar day and night. Transit is upper transit. Searches use hourly samples over one UT1 day. Two crossings within an hour can be missed.

| Group | C constant | Code | Meaning |
|---|---|---|---|
| Quarter | `RM_SKY_QUARTER_NEW` | 0 | New Moon |
| Quarter | `RM_SKY_QUARTER_FIRST_QUARTER` | 1 | First quarter |
| Quarter | `RM_SKY_QUARTER_FULL` | 2 | Full Moon |
| Quarter | `RM_SKY_QUARTER_LAST_QUARTER` | 3 | Last quarter |
| Twilight | `RM_SKY_TWILIGHT_CIVIL` | 0 | Sun at -6 degrees |
| Twilight | `RM_SKY_TWILIGHT_NAUTICAL` | 1 | Sun at -12 degrees |
| Twilight | `RM_SKY_TWILIGHT_ASTRONOMICAL` | 2 | Sun at -18 degrees |

## Accuracy

The library is a model of the sky. It is not a perfect copy.

- The Sun is correct to about 0.01 degree.
- The Moon is correct to about 10 arcseconds.
- Delta T is an estimate. It is less sure for years far from today.
- Rise and set searches use hourly samples over one UT1 day. Two crossings within an hour can be missed.
- Every C function gives the same bits as the Rust function of the same name. The tests of the C library replay the results of the Rust library and compare each bit.

## Uncertainty (optional header)

Include `ricemath_sky_uncertain.h` to get the `_propagate` functions. It includes the plain header, which stays unchanged. The functions are `rm_sky_julian_day_propagate`, `rm_sky_delta_t_propagate`, `rm_sky_sun_position_propagate`, `rm_sky_moon_illumination_propagate`, `rm_sky_illuminated_fraction_propagate` and `rm_sky_angular_separation_propagate`, each with an `_f32` form.

Inputs come in plain parameter order as `value` and `std_dev` arrays. `corr` is NULL (independent inputs) or an n by n row-major matrix. `out_grad` is NULL or row-major: `out_grad[k * n + i]` is the derivative of output k by input i, also for an exact input. A call with a note returns status 0. `out_note[k]` is 0, or `kind + 256 * (input position + 1)`: kind 1 is near_limit, and kind 2 is unavailable (value and `std_dev` are NaN). `rm_sky_note_text(note)` gives a static text. The measured types `rm_measured`, `rm_measured_out`, `rm_measured_f32` and `rm_measured_out_f32` each sit in their own include guard, so two headers can define them.

Errors keep every result buffer as it was. A bad `std_dev` (negative, infinite or NaN) is an invalid-input error that names `std_dev`. New error numbers: 7 bad correlation, 8 unavailable (a jump left no output). The test `capi/tests/uncertain.c` (run by `capi/tests/uncertain.rs`) checks layout, both include orders in C99 and C++, the reference replay of `tests/data/uncertain_reference.tsv`, correlation, limits, corners, jumps and errors.

## Numbers with an uncertainty

Some inputs are measured. A measured number has a value and a standard deviation (`std_dev`, one sigma). Include `ricemath_sky_uncertain.h` instead of `ricemath_sky.h`: it includes the plain header, so both forms work in one program.

### Plain and measured calls side by side

| Plain call | Measured call |
|---|---|
| `rm_sky_julian_day(2000, 1, 1.0, &jd, &detail)` | `rm_sky_julian_day_u(2000, 1, day, &out, &detail)` |
| `double jd` | `rm_measured_out out` (`value`, `std_dev`, `note`) |
| each real input is a `double` | each real input is an `rm_measured` (`value`, `std_dev`) |
| several results are in `rm_sky_<name>_values` | several results are in `rm_sky_<name>_measured`, one `rm_measured_out` for each field |

Integer inputs (year and month of `julian_day`, a kind, a body) stay plain. The `value` of the result has the same bits as the plain call. The `f32` form is `rm_sky_<name>_f32_u` with `rm_measured_f32`.

### Input units

Each input has the unit of the plain function: radians for angles, days for a Julian day, hPa for pressure. The `std_dev` has the same unit as its value. A temperature in degrees Celsius has a `std_dev` in kelvin. A temperature difference has the same size in degrees Celsius and in kelvin, so give `std_dev` as a difference and never add 273.15 to it. An input that is exact (a constant, or a value without error) has `std_dev` 0.0. An exact input adds nothing to the result, and its gradient is still available.

### Notes

The status tells you if the call worked. After status 0, always read `note` of each output. The note is 0 for an ordinary result. Else it is `kind + 256 * position`, where `position` is the one-based input that caused it. Kind 1 (`RM_SKY_NOTE_NEAR_LIMIT`) is a warning: the value is valid and `std_dev` is larger, because the input or a seam of the formula is within 2 standard deviations of a limit. Kind 2 (`RM_SKY_NOTE_UNAVAILABLE`) means that this output has no value: `value` and `std_dev` are NaN, and the other outputs of the call stay valid. `rm_sky_note_text(note)` gives a static text. This program prints the note after status 0 and names the input that caused it:

```c
#include "ricemath_sky_uncertain.h"
#include <stdio.h>

int main(void) {
    rm_measured day = {1.0, 0.2};
    rm_measured_out out = {0.0, 0.0, 0};
    rm_sky_error_detail detail = {0};
    double plain = 0.0;
    int32_t code;
    if (rm_sky_julian_day(2000, 1, 1.0, &plain, NULL) != 0) { return 1; }
    code = rm_sky_julian_day_u(2000, 1, day, &out, &detail);
    if (code != 0) { return 1; }
    (void)printf("plain %.3f\nmeasured %.3f +- %.3f\n", plain, out.value, out.std_dev);
    if (out.note != 0) {
        (void)printf("note %d: %s\n", (int)out.note, rm_sky_note_text(out.note));
        (void)printf("kind %d, input %d\n", (int)(out.note % 256), (int)(out.note / 256));
    }
    return 0;
}
```

It prints:

```output
plain 2451544.500
measured 2451544.500 +- 0.200
note 257: near_limit: an input or a seam is near a limit
kind 1, input 1
```

### Errors

A bad `std_dev` (negative, infinite or NaN), a nominal value outside the range of the function, and a jump of the only output are errors. The status names the reason (`rm_sky_error_kind_name`, `detail`). Error 8 means that a jump left no output. Error 7 means a bad correlation. After an error, the output memory is as it was before the call.

### Partial availability

A call with several outputs can have a jump in one of them. The status is 0, and only that output has the note unavailable. Check each `note` before you use its `value`. Calls that return events, quarters, kinds or orbit structs have no measured form yet.

### The lower-level propagation form

The `_propagate` functions take arrays. Inputs and outputs have the plain parameter order, and integer inputs come first as plain arguments. `value` and `std_dev` have one entry for each real input. `corr` is NULL (independent inputs) or an n by n row-major matrix: `corr[i * n + j]` is the correlation of input i with input j. `out_value`, `out_std_dev` and `out_note` have one entry for each output. `out_grad` is NULL or row-major with m rows and n columns: `out_grad[k * n + i]` is the derivative of output k by input i. It is also set for an exact input. This program calls both forms for the same angular separation. The values and `std_dev` are equal:

```c
#include "ricemath_sky_uncertain.h"
#include <stdio.h>

int main(void) {
    const double value[4] = {1.0, 0.5, 1.2, 0.4};
    const double std_dev[4] = {1e-4, 1e-4, 1e-4, 1e-4};
    double out_value[1] = {0.0};
    double out_std_dev[1] = {0.0};
    int32_t out_note[1] = {0};
    double out_grad[4] = {0.0, 0.0, 0.0, 0.0};
    rm_measured ra1 = {1.0, 1e-4};
    rm_measured dec1 = {0.5, 1e-4};
    rm_measured ra2 = {1.2, 1e-4};
    rm_measured dec2 = {0.4, 1e-4};
    rm_measured_out out = {0.0, 0.0, 0};
    if (rm_sky_angular_separation_propagate(value, std_dev, NULL, out_value, out_std_dev,
                                            out_note, out_grad, NULL) != 0) { return 1; }
    if (rm_sky_angular_separation_u(ra1, dec1, ra2, dec2, &out, NULL) != 0) { return 1; }
    (void)printf("propagate %.9f +- %.3e note %d\n", out_value[0], out_std_dev[0], (int)out_note[0]);
    (void)printf("measured  %.9f +- %.3e note %d\n", out.value, out.std_dev, (int)out.note);
    (void)printf("gradient %.6f %.6f %.6f %.6f\n", out_grad[0], out_grad[1], out_grad[2], out_grad[3]);
    return 0;
}
```

It prints:

```output
propagate 0.205829253 +- 1.306e-04 note 0
measured  0.205829253 +- 1.306e-04 note 0
gradient -0.785726 0.445404 0.785726 -0.521803
```

### Measured calls

`ricemath_sky_uncertain.h` also declares `rm_sky_<name>_u` (double) and `rm_sky_<name>_f32_u` (float) for each in-scope function with real inputs and real outputs (see `docs/uncertainty-scope.md`). Integer inputs stay first and plain; each real input becomes one `rm_measured` (or `rm_measured_f32`) passed by value, in the plain order. One output is an `rm_measured_out`; several outputs are a struct `rm_sky_<name>_measured` (or `_measured_f32`) with one `rm_measured_out` for each field. The error detail pointer is last. To inspect a note, pass `note` to `rm_sky_note_text`: 0 is an ordinary result, else kind + 256 times the one-based input position. A result with status 0 is complete; an unavailable field has NaN value and `std_dev`. Any error leaves `out` as it was. Calls that return events, quarters, kinds or orbit structs (rise and set, quarters, apsides, nodes, eclipses, `next_apsis_kepler`) have no measured form yet: next rows.

## Release notes

Newest first. These notes list what a user of the C library can see. The [full change list](https://github.com/ricemath/ricemath-sky/blob/main/CHANGELOG.md) is in CHANGELOG.md.

- **Unreleased:**
  - C library: a static and a shared library with a header file. Build it from a checkout of the repository. It is in no package registry.
  - Plain-language pages for every function.
- **Rust crate 0.1.1 and 0.1.0 (2026-12-08):** the 27 functions that the C library wraps. The Sun is correct to about 0.01 degree. The Moon is correct to about 10 arcseconds. The library does not read an ephemeris file.

## Help

If you find a fault or have a question, open an issue: [issues page](https://github.com/ricemath/ricemath-sky/issues).

## Technical notes

These notes are for maintainers.

- `capi/` is a thin, stateless C layer over the Rust crate. It has no formulas of its own. Each numerical result has the bits of the Rust result.
- The core allocates nothing and forbids unsafe code. The C library uses unsafe code at the boundary.
- The C99 header `capi/include/ricemath_sky.h` is generated from the boundary by `python3 -I tools/gen_capi.py`. The gate checks that it is current.
- Function names are `rm_sky_<function>`. The generic event function also takes `ctx` after `body`. The three helpers `rm_sky_error_kind`, `rm_sky_error_kind_name` and `rm_sky_version` have no `out` or `detail` argument.
- The gate compiles `capi/examples/example.c` with the static and the shared library and compares the run with the output above. The test `capi/tests/c_page_examples.rs` compiles and runs each `c` example of this page and compares it with the block after it.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Number types

The plain functions use `double`. Add `_f32` for `float` inputs and outputs;
structure results use corresponding structs ending in `_f32`. Calculations use
double precision and round once. A finite result outside the float range is an
error. For example, `rm_sky_illuminated_fraction_f32(0.0f, &value, NULL)` writes
`1.0f` and returns 0.

Add `_ratio` to supply each real input as `rm_ratio { int64_t num; int64_t den; }`.
A zero denominator is an error. Rounded forms return the plain double result.
The exact time conversions return a reduced `rm_ratio`; an exact result that
cannot fit its signed 64 bit fields is an error. For example,
`rm_sky_tt_from_ut1_ratio((rm_ratio){1, 2}, (rm_ratio){43200, 1}, &ratio, NULL)`
writes `{1, 1}` and returns 0.

Add `_i64` to supply each real input as `int64_t`; its result matches `_ratio`.
For example, `rm_sky_tt_from_ut1_i64(1, 86400, &ratio, NULL)` writes `{2, 1}`.
An `int32_t` enters this form without loss. This form is necessary because C
converts an `int64_t` to double silently, including integers above 2^53.
Rounded forms refuse integers that double cannot represent, including 2^53 + 1;
exact forms keep them when the result fits. Outputs remain unchanged on error.
For lunar shadow radii the forms write one `rm_sky_shadow_radii` result containing
`umbra` and `penumbra`.

The shared list in `docs/number-forms.tsv` controls which forms exist.
The [C number form omissions](c-number-form-gaps.md) names functions without a form and gives
each reason. Callers provide all storage; these forms allocate no memory.
