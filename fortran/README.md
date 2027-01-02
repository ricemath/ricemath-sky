# ricemath sky, for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-sky/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sky/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sky/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sky/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sky/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-sky/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-sky/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sky/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sky/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sky/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sky/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sky/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sky/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sky/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sky/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sky/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sky/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sky/blob/main/vb/README.md)

`ricemath-sky` is a library of astronomy math. You give it a date, a place on Earth, or the position of a star. It gives you back an answer that you can use in your own program. It can tell you when the Sun rises, how full the Moon is, and where the Sun and Moon are.

The library reads no data file and needs no network. It is a model of the sky, not a perfect copy. The Sun is correct to about 0.01 degree. The Moon is correct to about 10 arcseconds.

Fortran programs use the C library of `ricemath-sky` through the module `ricemath_sky`. You need gfortran and `fpm`.

## Install

1. Get the source folder of the library.
2. Build the C library. You need Rust for this step:

```sh
cargo build --release -p ricemath-sky-capi
```

3. In `fortran/`, build and test with `fpm`, and give it the folder of the C library:

```sh
cd fortran
LIBRARY_PATH=../target/release LD_LIBRARY_PATH=../target/release \
  fpm test --profile release --link-flag "-L../target/release"
```

To use the library in your own project, add `fortran/` as a path dependency in your `fpm.toml` and use the same link flag.

## Example

```fortran
! Julian day of 2026-12-17 12:00, the angle between two stars, and how to read an error.
program example
  use, intrinsic :: iso_c_binding
  use ricemath_sky
  implicit none
  real(c_double) :: jd, sep
  type(sky_error) :: err

  call sky_julian_day(2026, 12, 17.5_c_double, jd, err)
  if (err%code /= 0) stop 1
  print '(a,f12.2)', 'Julian day: ', jd

  call sky_angular_separation(1.0_c_double, 0.3_c_double, 1.4_c_double, -0.2_c_double, sep, err)
  if (err%code /= 0) stop 1
  print '(a,f10.6)', 'Separation (radians): ', sep

  ! Month 13 does not exist: the call gives an error, and writes no result.
  call sky_julian_day(2026, 13, 1.0_c_double, jd, err)
  if (err%code /= 0) print '(4a)', 'Error in ', trim(err%field), ': ', trim(err%reason)
end program example
```

The output:

```
Julian day:   2461392.00
Separation (radians):   0.637355
Error in month: must be in 1 ..= 12
```

## How to read an error

Each function has the last argument `err`, a `type(sky_error)`. `err%code` is 0 when the call worked. Any other value is an error. The program does not stop, and `out` is not written. `err%kind` is 1 for an invalid input (`SKY_INVALID_INPUT`), 2 for no value, 3 for no convergence, 4 for a null pointer, 5 for an internal fault and 6 for an unknown error. `err%field` is the name of the wrong input, and `err%reason` is a short text.

An event that does not happen (a rise at the pole, for example) is not an error. The record has a flag, such as `has_rise`, that is 0.

## Functions

Every function is a `subroutine` with the name `sky_` and the name below. The inputs come first, then the result, then `err`. All reals are `real(c_double)`. Angles are in radians. Times are Julian days (TT or UT1, as the input says). Distances are in km, unless the input says metres or au.

### `angular_separation`

**In plain words:** Tells you how far apart two points on the sky are, as an angle. You need it to ask if two bodies are close.

**Inputs:**
- `ra1`, `ra2`: right ascensions of the two points, in radians. Any finite number.
- `dec1`, `dec2`: declinations of the two points, in radians. From -pi/2 to pi/2.

**Result:** the angle between the two points, in radians, from 0 to pi.

**It fails when:** an input is not a number, or a declination is outside -pi/2 to pi/2.

**Fortran:**

```fortran
call sky_angular_separation(ra1, dec1, ra2, dec2, out, err)
```

### `ecliptic_to_equatorial`

**In plain words:** Changes a place on the sky from ecliptic coordinates to right ascension and declination. You need it when a position comes as a longitude along the Sun's path.

**Inputs:**
- `longitude`: ecliptic longitude, in radians. Any finite number.
- `latitude`: ecliptic latitude, in radians. From -pi/2 to pi/2.
- `obliquity`: tilt of the axis, in radians. From -pi/2 to pi/2. Use `mean_obliquity`.

**Result:** an `Equatorial` with `right_ascension` (0 up to 2 pi) and `declination`, in radians.

**It fails when:** an input is not a number, `latitude` is outside -pi/2 to pi/2, or `obliquity` is outside -pi/2 to pi/2.

**Fortran:**

```fortran
call sky_ecliptic_to_equatorial(longitude, latitude, obliquity, out, err)
```
The output `out` is a record `type(sky_equatorial)`. Its fields have the names in **Result**.

### `equatorial_to_horizontal`

**In plain words:** Tells you where in your own sky a body is: its compass direction and its height above the horizon. You need it to point a telescope or to know if a body is up.

**Inputs:**
- `hour_angle`: hour angle of the body, in radians. Any finite number.
- `declination`: declination of the body, in radians. From -pi/2 to pi/2.
- `latitude`: latitude of the observer, in radians. From -pi/2 to pi/2.

**Result:** a `Horizontal` with `azimuth` (0 up to 2 pi, from the north to the east) and `altitude`, in radians.

**It fails when:** an input is not a number, or `declination` or `latitude` is outside -pi/2 to pi/2.

**Fortran:**

```fortran
call sky_equatorial_to_horizontal(hour_angle, declination, latitude, out, err)
```
The output `out` is a record `type(sky_horizontal)`. Its fields have the names in **Result**.

### `greenwich_apparent_sidereal_time`

**In plain words:** Tells you the star time at Greenwich with the wobble of the axis included. Use it when you need the most exact answer.

**Inputs:**
- `jd_ut1`: Julian day in UT1, in days. Within 365250 days of J2000.0.
- `jd_tt`: the same instant in TT, in days. Within 365250 days of J2000.0.

**Result:** the apparent sidereal time at Greenwich, in radians, from 0 up to 2 pi.

**It fails when:** `jd_ut1` or `jd_tt` is not a number, or is more than 365250 days from J2000.0.

**Fortran:**

```fortran
call sky_greenwich_apparent_sidereal_time(jd_ut1, jd_tt, out, err)
```

### `greenwich_mean_sidereal_time`

**In plain words:** Tells you which part of the sky is on the meridian at Greenwich, in star time. You need it to find the hour angle of a body.

**Inputs:**
- `jd_ut1`: Julian day in UT1, in days. Within 365250 days of J2000.0.

**Result:** the mean sidereal time at Greenwich, in radians, from 0 up to 2 pi.

**It fails when:** `jd_ut1` is not a number, or it is more than 365250 days from J2000.0.

**Fortran:**

```fortran
call sky_greenwich_mean_sidereal_time(jd_ut1, out, err)
```

### `mean_obliquity`

**In plain words:** Tells you the tilt of the Earth's axis at a given time. You need it to change between ecliptic and equatorial coordinates.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0.

**Result:** the mean tilt of the axis, in radians. It is about 0.409 radians.

**It fails when:** `jd_tt` is not a number, or it is more than 365250 days from J2000.0.

**Fortran:**

```fortran
call sky_mean_obliquity(jd_tt, out, err)
```

### `nutation`

**In plain words:** Tells you how much the Earth's axis wobbles at a given time. You need it when you want sky positions that are exact to a few arcseconds.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0.

**Result:** a `Nutation` with `longitude` and `obliquity`, both small angles in radians.

**It fails when:** `jd_tt` is not a number, or it is more than 365250 days from J2000.0.

**Fortran:**

```fortran
call sky_nutation(jd_tt, out, err)
```
The output `out` is a record `type(sky_nutation_values)`. Its fields have the names in **Result**.

### `bright_limb_angle`

**In plain words:** Tells you which way the lit edge of the Moon points in the sky. You need it to draw the Moon with the right tilt.

**Inputs:**
- `sun_right_ascension`: right ascension of the Sun, in radians.
- `sun_declination`: declination of the Sun, in radians. From -pi/2 to pi/2.
- `moon_right_ascension`: right ascension of the Moon, in radians.
- `moon_declination`: declination of the Moon, in radians. From -pi/2 to pi/2.

**Result:** the angle of the lit edge, in radians. It is measured from the north point of the Moon to the east.

**It fails when:** an input is not a number, or a declination is outside -pi/2 to pi/2.

**Fortran:**

```fortran
call sky_bright_limb_angle(sun_right_ascension, sun_declination, moon_right_ascension, moon_declination, out, err)
```

### `illuminated_fraction`

**In plain words:** Tells you how much of the Moon's face is lit, from 0 (dark) to 1 (fully lit). You need it to draw the Moon or to say how bright the night is.

**Inputs:**
- `phase_angle`: phase angle, in radians. From 0 to pi.

**Result:** the lit fraction, from 0 to 1.

**It fails when:** `phase_angle` is not a number, or it is outside 0 to pi.

**Fortran:**

```fortran
call sky_illuminated_fraction(phase_angle, out, err)
```

### `phase_angle`

**In plain words:** Tells you the angle Sun-Moon-Earth, seen from the Moon. It is small when the Moon looks full and large when it looks new.

**Inputs:**
- `elongation`: angle between the Sun and the Moon in the sky, in radians. From 0 to pi.
- `sun_distance_km`: distance from the Earth to the Sun, in kilometres. Above 0.
- `moon_distance_km`: distance from the Earth to the Moon, in kilometres. Above 0.

**Result:** the phase angle, in radians, from 0 to pi.

**It fails when:** an input is not a number, `elongation` is outside 0 to pi, or a distance is not above 0.

**Fortran:**

```fortran
call sky_phase_angle(elongation, sun_distance_km, moon_distance_km, out, err)
```

### `moon_position`

**In plain words:** Tells you where the Moon is on the sky at a given time, and how far away it is. You need it for moonrise, eclipses and tides.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0.

**Result:** a `MoonPosition` with ecliptic `longitude`, `latitude` and `apparent_longitude`, `right_ascension`, `declination`, `parallax` (all in radians) and `distance` (in kilometres). The error is about 10 arcseconds.

**It fails when:** `jd_tt` is not a number, or it is more than 365250 days from J2000.0.

**Fortran:**

```fortran
call sky_moon_position(jd_tt, out, err)
```
The output `out` is a record `type(sky_moon_position_values)`. Its fields have the names in **Result**.

### `moon_rise_set`

**In plain words:** Tells you when the Moon rises, when it is highest and when it sets on a given day at a given place. The Moon can rise late, so a day can have no moonrise.

**Inputs:**
- `jd_ut1_start`: start of the day, as a UT1 Julian day. Within 365250 days of J2000.0.
- `delta_t`: TT minus UT1, in seconds. At most 1000000 in size.
- `latitude`: geodetic latitude, in radians. From -pi/2 to pi/2.
- `longitude`: longitude, in radians. East is positive. At most 2 pi in size.

**Result:** a `DayEvents` with `rise`, `transit` and `set`. A missing event is `None`.

**It fails when:** an input is not a number or is outside its range, or the Moon state is not finite.

**Fortran:**

```fortran
call sky_moon_rise_set(jd_ut1_start, delta_t, latitude, longitude, out, err)
```
The output `out` is a record `type(sky_day_events)`. Its fields have the names in **Result**.

### `geocentric_observer`

**In plain words:** Tells you where an observer stands, as seen from the centre of the Earth. The Earth is a little flat, so this takes more than the latitude. You need it before `topocentric_equatorial`.

**Inputs:**
- `latitude`: geodetic latitude, in radians. From -pi/2 to pi/2.
- `height_m`: height above sea level, in metres. From -10000 to 100000.

**Result:** an `ObserverPosition` with `rho_sin` and `rho_cos`. They are lengths in units of the equatorial radius of the Earth.

**It fails when:** an input is not a number, `latitude` is outside -pi/2 to pi/2, or `height_m` is outside -10000 to 100000.

**Fortran:**

```fortran
call sky_geocentric_observer(latitude, height_m, out, err)
```
The output `out` is a record `type(sky_observer_position)`. Its fields have the names in **Result**.

### `topocentric_equatorial`

**In plain words:** Tells you where a near body, such as the Moon, appears from your place, and not from the centre of the Earth. You need it when a body is close enough that your position matters.

**Inputs:**
- `right_ascension`: right ascension seen from the centre of the Earth, in radians.
- `declination`: declination seen from the centre of the Earth, in radians. From -pi/2 to pi/2.
- `distance_km`: distance of the body, in kilometres. It must be above 0.
- `latitude`: geodetic latitude of the observer, in radians. From -pi/2 to pi/2.
- `height_m`: height of the observer, in metres. From -10000 to 100000.
- `local_sidereal_time`: sidereal time at the observer, in radians.

**Result:** an `Equatorial` with the new `right_ascension` and `declination`, in radians.

**It fails when:** an input is not a number or is outside its range. The error names the first input that fails.

**Fortran:**

```fortran
call sky_topocentric_equatorial(right_ascension, declination, distance_km, latitude, height_m, local_sidereal_time, out, err)
```
The output `out` is a record `type(sky_equatorial)`. Its fields have the names in **Result**.

### `moon_illumination`

**In plain words:** Tells you how lit the Moon is at a given time. It gives the elongation, the phase angle and the lit fraction in one call.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0.

**Result:** a `MoonIllumination` with `elongation`, `phase_angle` (both in radians) and `illuminated_fraction` (from 0 to 1).

**It fails when:** `jd_tt` is not a number, or it is more than 365250 days from J2000.0.

**Fortran:**

```fortran
call sky_moon_illumination(jd_tt, out, err)
```
The output `out` is a record `type(sky_moon_illumination_values)`. Its fields have the names in **Result**.

### `next_moon_quarter`

**In plain words:** Tells you the next new Moon, first quarter, full Moon or last quarter after a given time, and when it happens.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0. The search needs up to ten more days inside that range.

**Result:** a `MoonQuarter` with `quarter` (`New`, `FirstQuarter`, `Full` or `LastQuarter`) and `jd_tt`, the time of the event in TT.

**It fails when:** `jd_tt` is not a number, the search leaves the range, or the search finds no quarter in ten days.

**Fortran:**

```fortran
call sky_next_moon_quarter(jd_tt, out, err)
```
The output `out` is a record `type(sky_moon_quarter)`. Its fields have the names in **Result**.

### `refraction_from_apparent`

**In plain words:** Tells you how much the air lifts a body that you see at a given height. Use it to find the true height from the height that you see.

**Inputs:**
- `altitude`: the height that you see above the horizon, in radians. From -2 degrees to pi/2.
- `pressure_hpa`: air pressure, in hectopascals. Zero or more.
- `temperature_c`: air temperature, in degrees Celsius. Above -273.

**Result:** the lift by the air, in radians.

**It fails when:** an input is not a number, `altitude` is outside its range, `pressure_hpa` is below 0, or `temperature_c` is not above -273.

**Fortran:**

```fortran
call sky_refraction_from_apparent(altitude, pressure_hpa, temperature_c, out, err)
```

### `refraction_from_true`

**In plain words:** Tells you how much the air lifts a body at a given true height. Use it to find the height that you will see from the true height.

**Inputs:**
- `altitude`: the true height above the horizon, in radians. From -2 degrees to pi/2.
- `pressure_hpa`: air pressure, in hectopascals. Zero or more.
- `temperature_c`: air temperature, in degrees Celsius. Above -273.

**Result:** the lift by the air, in radians.

**It fails when:** an input is not a number, `altitude` is outside its range, `pressure_hpa` is below 0, or `temperature_c` is not above -273.

**Fortran:**

```fortran
call sky_refraction_from_true(altitude, pressure_hpa, temperature_c, out, err)
```

### `rise_transit_set`

**In plain words:** Finds when any body rises, crosses the meridian and sets in one day at one place. You need it for a body that the library has no ready function for. You give the body as a small function.

**Inputs:**
- `jd_ut1_start`: start of the day, as a UT1 Julian day. Within 365250 days of J2000.0.
- `delta_t`: TT minus UT1, in seconds. At most 1000000 in size.
- `latitude`: geodetic latitude, in radians. From -pi/2 to pi/2.
- `longitude`: longitude, in radians. East is positive. At most 2 pi in size.
- `body`: a function that gives a `BodyState` (right ascension, declination and the standard altitude of the event) for a TT time.

**Result:** a `DayEvents` with `rise`, `transit` and `set`. Each is a time or `None` when the event does not happen that day. `None` is not an error.

**It fails when:** an input is not a number or is outside its range. It also fails when `body` gives a value that is not finite or a declination above pi/2 in size, or when `body` itself fails.

**Fortran:**

```fortran
call sky_rise_transit_set(jd_ut1_start, delta_t, latitude, longitude, body, ctx, out, err)
```
The output `out` is a record `type(sky_day_events)`. Its fields have the names in **Result**.

### `sun_position`

**In plain words:** Tells you where the Sun is on the sky at a given time. You need it for sunrise, shadows and solar panels.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0.

**Result:** a `SunPosition` with `true_longitude`, `apparent_longitude`, `distance` (in astronomical units), `right_ascension` and `declination`. Angles are in radians. The error is about 0.01 degree.

**It fails when:** `jd_tt` is not a number, or it is more than 365250 days from J2000.0.

**Fortran:**

```fortran
call sky_sun_position(jd_tt, out, err)
```
The output `out` is a record `type(sky_sun_position_values)`. Its fields have the names in **Result**.

### `sun_rise_set`

**In plain words:** Tells you when the Sun rises, when it is highest and when it sets on a given day at a given place.

**Inputs:**
- `jd_ut1_start`: start of the day, as a UT1 Julian day. Within 365250 days of J2000.0.
- `delta_t`: TT minus UT1, in seconds. At most 1000000 in size.
- `latitude`: geodetic latitude, in radians. From -pi/2 to pi/2.
- `longitude`: longitude, in radians. East is positive. At most 2 pi in size.

**Result:** a `DayEvents` with `rise`, `transit` and `set` as UT1 Julian days. Near the poles, in polar day or night, `rise` and `set` can be `None`.

**It fails when:** an input is not a number or is outside its range, or the Sun position has no value.

**Fortran:**

```fortran
call sky_sun_rise_set(jd_ut1_start, delta_t, latitude, longitude, out, err)
```
The output `out` is a record `type(sky_day_events)`. Its fields have the names in **Result**.

### `twilight`

**In plain words:** Tells you when the sky becomes light in the morning and dark in the evening. You choose how dark: civil, nautical or astronomical.

**Inputs:**
- `jd_ut1_start`: start of the day, as a UT1 Julian day. Within 365250 days of J2000.0.
- `delta_t`: TT minus UT1, in seconds. At most 1000000 in size.
- `latitude`: geodetic latitude, in radians. From -pi/2 to pi/2.
- `longitude`: longitude, in radians. East is positive. At most 2 pi in size.
- `kind`: `Civil` (Sun 6 degrees below the horizon), `Nautical` (12 degrees) or `Astronomical` (18 degrees).

**Result:** a `DayEvents`. `rise` is dawn, `transit` is solar noon and `set` is dusk. A missing event is `None`.

**It fails when:** an input is not a number or is outside its range, or the Sun position has no value.

**Fortran:**

```fortran
call sky_twilight(jd_ut1_start, delta_t, latitude, longitude, kind, out, err)
```
The output `out` is a record `type(sky_day_events)`. Its fields have the names in **Result**.

### `calendar_date`

**In plain words:** Turns a Julian day number back into a calendar date. You need it to show a result to a person.

**Inputs:**
- `jd`: Julian day, in days. It must give a year from -9999 to 9999.

**Result:** a `CalendarDate` with `year`, `month` and `day`. The day has the fraction of the day.

**It fails when:** `jd` is not a number, or it is outside the years -9999 to 9999.

**Fortran:**

```fortran
call sky_calendar_date(jd, out, err)
```
The output `out` is a record `type(sky_calendar_date_values)`. Its fields have the names in **Result**.

### `delta_t`

**In plain words:** Tells you how much the Earth's turning differs from a perfect clock in a given year. You need it for the time functions and for sunrise and moonrise.

**Inputs:**
- `year`: year with a fraction (2026.5 is the middle of 2026). From -9999 to 9999.

**Result:** Delta T, in seconds (TT minus UT1).

**It fails when:** `year` is not a number, or it is outside -9999 to 9999.

**Fortran:**

```fortran
call sky_delta_t(year, out, err)
```

### `julian_day`

**In plain words:** Turns a calendar date into a Julian day number. You need it when you want to do math with dates. Use it first, before most other functions.

**Inputs:**
- `year`: whole number, from -9999 to 9999. Year 0 is 1 BC.
- `month`: whole number, from 1 to 12.
- `day`: day of the month, with the fraction of the day after the decimal point (0.5 is noon). From 1 up to, but not including, the number of days in the month plus 1.

**Result:** the Julian day, as a number of days. It has the same time scale as the date that you gave.

**It fails when:** the year is outside -9999 to 9999, the month is outside 1 to 12, or the day is not a number or is outside the days of that month.

**Fortran:**

```fortran
call sky_julian_day(year, month, day, out, err)
```

### `tt_from_ut1`

**In plain words:** Changes a time on the Earth-turning scale (UT1) to the smooth scale (TT). You need it when you have a clock time and a function asks for TT.

**Inputs:**
- `jd_ut1`: Julian day in UT1, in days.
- `delta_t`: TT minus UT1, in seconds. At most 1000000 in size.

**Result:** the Julian day in TT, in days.

**It fails when:** `jd_ut1` is not a number, or `delta_t` is not a number or is larger than 1000000 seconds in size.

**Fortran:**

```fortran
call sky_tt_from_ut1(jd_ut1, delta_t, out, err)
```

### `ut1_from_tt`

**In plain words:** Changes a time on the smooth scale (TT) to the Earth-turning scale (UT1). You need it to go back from an astronomy time to a clock time.

**Inputs:**
- `jd_tt`: Julian day in TT, in days.
- `delta_t`: TT minus UT1, in seconds. At most 1000000 in size.

**Result:** the Julian day in UT1, in days.

**It fails when:** `jd_tt` is not a number, or `delta_t` is not a number or is larger than 1000000 seconds in size.

**Fortran:**

```fortran
call sky_ut1_from_tt(jd_tt, delta_t, out, err)
```

### `constellation_at`

**In plain words:** Tells you in which constellation a direction on the sky lies, for a date. You give the table of boundaries yourself. The library has no table of its own.

**Inputs:**
- `right_ascension`: radians, 0 up to 2 pi (a value outside this is wrapped).
- `declination`: radians, from -pi/2 to pi/2.
- `jd_tt`: TT Julian day of the date of the direction. The library turns the direction back to the B1875.0 frame with the precession.
- `boundaries`: an array of `type(sky_constellation_boundary)` with `ra_low`, `ra_high`, `dec_low` (radians, B1875.0) and `abbreviation` (3 characters). The rows go from north to south, with `dec_low` falling.

**Result:** `out`, a `type(sky_constellation)`. `sky_constellation_label(out)` is the 3 characters, or empty text when no row holds the direction.

**It fails when:** an angle is not a number, the declination is outside -pi/2 to pi/2, `jd_tt` is more than 365250 days from J2000.0, or the rows are not in order. `err%field` names the input (for example `boundaries`).

**Fortran:**

```fortran
call sky_constellation_at(right_ascension, declination, jd_tt, boundaries, out, err)
```

### `constellation_at_b1875`

**In plain words:** Tells you in which constellation a direction lies, when the direction is already in the B1875.0 frame. It is the same as `constellation_at` without the date.

**Inputs:** the same as `constellation_at`, without `jd_tt`.

**Result:** the same as `constellation_at`.

**It fails when:** the same as `constellation_at`.

**Fortran:**

```fortran
call sky_constellation_at_b1875(right_ascension, declination, boundaries, out, err)
```

### `local_solar_eclipse`

**In plain words:** Tells you what a solar eclipse looks like from one place: its kind, its size, and the times of its contacts. You give a time near the eclipse.

**Inputs:**
- `jd_tt`: TT Julian day near the eclipse, within 365250 days of J2000.0.
- `delta_t`: TT minus UT1, in seconds, at most 1000000 in size.
- `latitude`: radians, from -pi/2 to pi/2.
- `longitude`: radians, east is positive. It must be a number.
- `height_m`: height above the sea, in metres, from -10000 to 100000.

**Result:** `out`, a `type(sky_local_eclipse)`. `has_eclipse` is 0 when the place sees no eclipse. Else `kind` is 0 partial, 1 annular or 2 total, with `magnitude`, `moon_sun_ratio`, and `maximum_jd_tt` with `maximum_sun_altitude` (radians). The contacts `first_contact_jd_tt` to `fourth_contact_jd_tt` each have a `..._sun_altitude`. `has_second_contact` and `has_third_contact` are 0 when the eclipse is partial.

**It fails when:** an input is not a number or is outside its range. `err%field` names it (for example `latitude`).

**Fortran:**

```fortran
call sky_local_solar_eclipse(jd_tt, delta_t, latitude, longitude, height_m, out, err)
```

## Batch calls

`sky_mean_obliquity_batch(jd_tt, out, err)`, `sky_greenwich_mean_sidereal_time_batch(jd_ut1, out, err)`,
`sky_illuminated_fraction_batch(phase_angle, out, err)`, `sky_tt_from_ut1_batch(jd_ut1, delta_t, out, err)`
and `sky_ut1_from_tt_batch(jd_tt, delta_t, out, err)` take `real(c_double)` arrays and make one call of
the C batch function. `out` has the size of the inputs; the two time conversions need inputs of equal
size. An element with an invalid input is NaN and the other elements are still computed. `err%code` is not 0
when an element is invalid, and `err%index` is the position (counted from 1) of the first invalid element.
A size mismatch gives an error and leaves `out` unchanged. Arrays of size 0 are valid.

## Plain call

```fortran
use ricemath_sky
real(c_double) :: sep
type(sky_error) :: err
call sky_angular_separation(1.0_c_double, 0.3_c_double, 1.4_c_double, -0.2_c_double, sep, err)
if (err%code /= 0) print *, trim(err%field), ' ', trim(err%reason)
```

## Numbers with an uncertainty

Each input becomes one `measured(value, std_dev)`, in the same order as the plain call. The generic interface has the same name as the plain procedure. The result is a `sky_measured_result` with `value`, `std_dev`, `gradient` (one entry for each input) and a `note`.

```fortran
type(sky_measured_result) :: r
call sky_angular_separation(measured(1.0_c_double, 0.01_c_double), measured(0.3_c_double, 0.01_c_double), &
  measured(1.4_c_double, 0.01_c_double), measured(-0.2_c_double, 0.01_c_double), r, err)
! r%value has the same bits as the plain call.
```

A function with several outputs (for example `sky_sun_position`) takes an array `type(sky_measured_result) :: out(5)`.

The last, optional argument is the correlation matrix (`corr`, n by n). When it is absent, the matrix is the identity: `call sky_angular_separation(..., r, err, corr)`.

How to read the note: `sky_note_text(r)` gives an empty text, `near_limit: <input>` (the result is complete and `err%code` is 0), or `unavailable: <reason>`. A bad std_dev (negative, infinite or NaN) or an error of the core sets `err%code` and names the reason in `err%field` and `err%reason`.

Plain calls do not change.

Every function that the C library has with the ending `_propagate` has a form with `measured` arguments: the generic name is the plain name, and the specific subroutine is `sky_<name>_m`. The result is a `sky_measured_result` (one for each output; an array when the function has more than one output). The event functions (`sky_next_moon_quarter`, `sky_next_moon_apsis`, `sky_next_moon_node`, `sky_next_lunar_eclipse`, `sky_next_solar_eclipse`, `sky_next_apsis_kepler`) give the event time (and the distance for `sky_next_apsis_kepler`). `tools/fortran/gen_measured.py` writes these forms. The test `fortran/test/test_measured_all.f90` calls each one with a good input, an exact input and an invalid input, and `tests/uncertainty_coverage_js_excel_fortran.rs` fails when one is missing.

## Release notes

See `CHANGELOG.md` in the source folder.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### `sun_times`

```fortran
call sky_sun_times(year, month, day, utc_offset_hours, latitude_deg, longitude_deg, out, err)
```

The date inputs are `integer(c_int32_t)`; the other inputs are `real(c_double)`.
The Gregorian date must exist, with year in [-9999, 9999]. The UTC offset
includes summer time and is in [-14, 14] hours. Latitude is in [-90, 90]
degrees north and longitude in [-180, 180] degrees east. Invalid or nonfinite
inputs produce `sky_error` as with the other calls.
`out` is `type(sky_sun_times_values)`: `sunrise`, `noon`, `sunset`, `civil_dawn`,
`civil_dusk`, `nautical_dawn`, `nautical_dusk`, `astronomical_dawn`,
`astronomical_dusk` are local clock hours. Each has a `has_` flag, 0 for absent
(the time is zero), 1 for present. `day_length` is hours; `kind` is 0 normal,
1 polar day, 2 polar night; `delta_t` is seconds.
