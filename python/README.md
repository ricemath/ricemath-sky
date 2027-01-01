# pyrmathsky

**Languages:** [Rust](https://github.com/ricemath/ricemath-sky/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sky/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sky/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sky/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sky/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-sky/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-sky/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sky/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sky/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sky/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sky/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sky/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sky/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sky/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sky/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sky/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sky/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sky/blob/main/vb/README.md)

`ricemath-sky` is a library of astronomy math. A library is a set of ready-made functions that a program can call. You give it a date, a place on Earth, or the position of a star. It gives you back an answer that you can use in your own program.

The library answers everyday questions about the sky. When does the Sun rise at my house? When does it get dark? Is the Moon full tonight? How high is the Moon above the horizon right now?

Weather apps, garden planners, photo planners, boat and hiking tools, and school projects use questions like these. The library reads no data file and needs no network. It is small, and it gives the same answer on every computer.

Example: you want to know when the Sun sets in Denver on a given day. You call `sun_rise_set` with the day, the latitude and the longitude of Denver. It gives you the time of sunrise, solar noon and sunset.

The library is a model, not a perfect copy of the sky. The Sun is correct to about 0.01 degree. The Moon is correct to about 10 arcseconds. That is good enough for planning, for display and for teaching.

`pyrmathsky` is the Python package of this library. It is for people who write Python. You do not need to know Rust.

## Install

```sh
pip install pyrmathsky
```

Then import the package in your program:

```python
import pyrmathsky as sky
```

`pyrmathsky` needs CPython 3.11 or later.
The wheels are for these platforms:

- Linux x86_64 and aarch64
- macOS x86_64 and arm64
- Windows x86_64 (AMD64)

A wheel has no runtime dependency.
You do not need a Rust toolchain to use it.
For more, read the [install guide](https://github.com/ricemath/ricemath-sky/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-sky/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-sky/blob/main/docs/python-notes.md).

**Platforms and packages**

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows (CPython 3.11 and later) | abi3 wheels | built by `wheels.yml` and published on a tag |
| Other systems that have Rust (for example FreeBSD, riscv64, ppc64le) | source package | not on PyPI yet |
| Free-threaded Python (3.14t) | own wheels (feature `free-threaded`) | built by `wheels.yml` for a manual run or a `.0.0` tag, not on PyPI yet |

## Quick start

This program calculates sunrise, solar noon and sunset at Greenwich.
The latitude and longitude are in radians, and longitude is positive east.
The date is a UT1 date, not a UTC date.
The package does not convert UTC to UT1.

```python
import math

import pyrmathsky as sky

start = sky.julian_day(2024, 3, 20.0)
latitude = math.radians(51.48)
events = sky.sun_rise_set(start, sky.delta_t(2024.0), latitude, 0.0)
for name, jd in (("sunrise", events.rise), ("noon", events.transit), ("sunset", events.set)):
    text = "none" if jd is None else f"{(jd - start) * 24:.2f} h UT1"
    print(name, text)
```

```text
sunrise 6.03 h UT1
noon 12.12 h UT1
sunset 18.23 h UT1
```

This program gives an input that is not valid.
Month 13 does not exist, so the call raises an error.
The program reads the attributes of the error:

```python
import pyrmathsky as sky

try:
    sky.julian_day(2024, 13, 1.0)
except sky.InvalidInputError as error:
    print("kind:", error.kind_name)
    print("field:", error.field)
    print("reason:", error.reason)
```

```text
kind: invalid_input
field: month
reason: must be in 1 ..= 12
```

## Functions

Each function has its own section below. Angles are in radians. Times are Julian days in TT or UT1. A Julian day is a count of days, with a fraction for the time of day. The list of words at the end of the section [Number types](#number-types) explains the other technical words.

| Function | What it does |
|---|---|
| [`julian_day`](#julian_day) | Dates and time scales: Gregorian date to Julian day |
| [`calendar_date`](#calendar_date) | Dates and time scales: Julian day to Gregorian date |
| [`delta_t`](#delta_t) | Dates and time scales: estimate of TT minus UT1, in seconds |
| [`tt_from_ut1`](#tt_from_ut1) | Dates and time scales: UT1 to TT |
| [`ut1_from_tt`](#ut1_from_tt) | Dates and time scales: TT to UT1 |
| [`mean_obliquity`](#mean_obliquity) | Frames and sidereal time: mean obliquity of the ecliptic |
| [`nutation`](#nutation) | Frames and sidereal time: nutation in longitude and obliquity |
| [`ecliptic_to_equatorial`](#ecliptic_to_equatorial) | Frames and sidereal time: ecliptic to equatorial coordinates |
| [`equatorial_to_horizontal`](#equatorial_to_horizontal) | Frames and sidereal time: azimuth and altitude |
| [`greenwich_mean_sidereal_time`](#greenwich_mean_sidereal_time) | Frames and sidereal time: mean sidereal time |
| [`greenwich_apparent_sidereal_time`](#greenwich_apparent_sidereal_time) | Frames and sidereal time: apparent sidereal time |
| [`angular_separation`](#angular_separation) | Frames and sidereal time: angle between two directions |
| [`sun_position`](#sun_position) | Positions and observer corrections: Sun coordinates and distance in au |
| [`moon_position`](#moon_position) | Positions and observer corrections: Moon coordinates and distance in km |
| [`geocentric_observer`](#geocentric_observer) | Positions and observer corrections: observer position on the Earth |
| [`topocentric_equatorial`](#topocentric_equatorial) | Positions and observer corrections: coordinates as the observer sees them |
| [`moon_topocentric`](#moon_topocentric) | Positions and observer corrections: topocentric Moon equatorial coordinates |
| [`moon_horizontal`](#moon_horizontal) | Positions and observer corrections: topocentric Moon horizontal coordinates |
| [`refraction_from_apparent`](#refraction_from_apparent) | Positions and observer corrections: refraction from apparent altitude |
| [`refraction_from_true`](#refraction_from_true) | Positions and observer corrections: refraction from true altitude |
| [`phase_angle`](#phase_angle) | Moon light and phases: Moon phase angle |
| [`illuminated_fraction`](#illuminated_fraction) | Moon light and phases: lit part of the disc |
| [`bright_limb_angle`](#bright_limb_angle) | Moon light and phases: direction of the bright limb |
| [`moon_illumination`](#moon_illumination) | Moon light and phases: elongation, phase angle and lit fraction |
| [`next_moon_quarter`](#next_moon_quarter) | Moon light and phases: next principal phase |
| [`local_solar_eclipse`](#local_solar_eclipse) | Eclipses: a solar eclipse as one observer sees it |
| [`next_apsis_kepler`](#next_apsis_kepler) | Planet events: perihelion or aphelion from a two-body orbit |
| [`next_apsis_search`](#next_apsis_search) | Planet events: perihelion or aphelion from a distance function |
| [`planet_transit_search`](#planet_transit_search) | Planet events: transit of a planet across the Sun |
| [`sun_rise_set`](#sun_rise_set) | Rise, transit, set and twilight: sunrise, solar noon and sunset |
| [`sun_times`](#sun_times) | Rise, transit, set and twilight: the whole sun-times task of one day in one call |
| [`moon_rise_set`](#moon_rise_set) | Rise, transit, set and twilight: moonrise, transit and moonset |
| [`twilight`](#twilight) | Rise, transit, set and twilight: civil, nautical or astronomical twilight |
| [`rise_transit_set`](#rise_transit_set) | Rise, transit, set and twilight: events for a body that you supply |
| [`constellation_at`](#constellation_at) | Constellation lookup: label of a direction at the date you give |
| [`constellation_at_b1875`](#constellation_at_b1875) | Constellation lookup: label of a direction already at B1875.0 |
| [`day_of_week`](#day_of_week) | Dates and time scales: day of the week |
| [`jd_from_unix`](#jd_from_unix) | Dates and time scales: Unix seconds to Julian day |
| [`unix_from_jd`](#unix_from_jd) | Dates and time scales: Julian day to Unix seconds |
| [`equinox_solstice`](#equinox_solstice) | Dates and time scales: equinox or solstice of a year |
| [`equation_of_time`](#equation_of_time) | Positions and observer corrections: equation of time |
| [`sun_hour_angle`](#sun_hour_angle) | Positions and observer corrections: hour angle of the Sun |
| [`sun_horizontal`](#sun_horizontal) | Positions and observer corrections: Sun azimuth and altitude |
| [`parallactic_angle`](#parallactic_angle) | Frames and sidereal time: parallactic angle |
| [`equatorial_to_ecliptic`](#equatorial_to_ecliptic) | Frames and sidereal time: equatorial to ecliptic coordinates |
| [`horizontal_to_equatorial`](#horizontal_to_equatorial) | Frames and sidereal time: horizontal to equatorial coordinates |
| [`equatorial_to_galactic`](#equatorial_to_galactic) | Frames and sidereal time: equatorial to galactic coordinates |
| [`galactic_to_equatorial`](#galactic_to_equatorial) | Frames and sidereal time: galactic to equatorial coordinates |
| [`precess_equatorial`](#precess_equatorial) | Frames and sidereal time: precession between two dates |
| [`lunar_shadow_radii`](#lunar_shadow_radii) | Eclipses: radii of the Earth shadow |
| [`next_solar_longitude`](#next_solar_longitude) | Rise, transit, set and twilight: next time the Sun has a longitude |
| [`next_moon_apsis`](#next_moon_apsis) | Moon light and phases: next perigee or apogee |
| [`next_moon_node`](#next_moon_node) | Moon light and phases: next node of the Moon |
| [`next_lunar_eclipse`](#next_lunar_eclipse) | Eclipses: next lunar eclipse |
| [`next_solar_eclipse`](#next_solar_eclipse) | Eclipses: next solar eclipse |
| [`mean_obliquity_batch`](#mean_obliquity_batch) | Table calls: Obliquity in radians for TT Julian days. |
| [`greenwich_mean_sidereal_time_batch`](#greenwich_mean_sidereal_time_batch) | Table calls: Greenwich mean sidereal time in radians for UT1 Julian days. |
| [`illuminated_fraction_batch`](#illuminated_fraction_batch) | Table calls: Illuminated fractions for phase angles in radians. |
| [`tt_from_ut1_batch`](#tt_from_ut1_batch) | Table calls: TT Julian days from UT1 Julian days and delta T in seconds. |
| [`ut1_from_tt_batch`](#ut1_from_tt_batch) | Table calls: UT1 Julian days from TT Julian days and delta T in seconds. |

A function that finds an event gives `None` for an event that does not occur. The event functions sample each hour, so they can miss two crossings within one hour.
Each function takes plain Python numbers and returns a number or a small result object with named fields.

### `julian_day`

- **In plain words:** Turns a calendar date into a Julian day number. You need it when you want to do math with dates. Use it first, before most other functions.

- **Call:** `julian_day(year: int, month: int, day: float) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `year` | `int` | calendar year | whole number, from -9999 to 9999. Year 0 is 1 BC. |
  | `month` | `int` | none | whole number, from 1 to 12. |
  | `day` | `float` | days | day of the month, with the fraction of the day after the decimal point (0.5 is noon). From 1 up to, but not including, the number of days in the month plus 1. |

- **Result:** Type `float`. The Julian day, as a number of days. It has the same time scale as the date that you gave.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: the year is outside -9999 to 9999, the month is outside 1 to 12, or the day is not a number or is outside the days of that month. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import math

import pyrmathsky as sky

print(sky.julian_day(2024, 3, 20.5))
```

```text
2460390.0
```

- **Method:** It counts the days with the rules of the Gregorian calendar, which the library also uses for years before 1582.

### `calendar_date`

- **In plain words:** Turns a Julian day number back into a calendar date. You need it to show a result to a person.

- **Call:** `calendar_date(jd: float) -> CalendarDate`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `jd` | `float` | days | Julian day, in days. It must give a year from -9999 to 9999. |

- **Result:** Type `CalendarDate`. A `CalendarDate` with `year`, `month` and `day`. The day has the fraction of the day. Fields of `CalendarDate`: `year: int`, `month: int`, `day: float`.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: `jd` is not a number, or it is outside the years -9999 to 9999. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import math

import pyrmathsky as sky

d = sky.calendar_date(2460389.5)
print(d.year, d.month, d.day)
```

```text
2024 3 20.0
```

- **Method:** It reverses the day count of `julian_day`.

### `delta_t`

- **In plain words:** Tells you how much the Earth's turning differs from a perfect clock in a given year. You need it for the time functions and for sunrise and moonrise.

- **Call:** `delta_t(year: float) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `year` | `float` | years | year with a fraction (2026.5 is the middle of 2026). From -9999 to 9999. |

- **Result:** Type `float`. Delta T, in seconds (TT minus UT1).
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: `year` is not a number, or it is outside -9999 to 9999. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import math

import pyrmathsky as sky

print(f"{sky.delta_t(2024.0):.2f} s")
```

```text
73.87 s
```

- **Method:** It uses a fixed rule that is stated in the library documentation. It is an estimate, and it is less sure for years far from today.

### `tt_from_ut1`

- **In plain words:** Changes a time on the Earth-turning scale (UT1) to the smooth scale (TT). You need it when you have a clock time and a function asks for TT.

- **Call:** `tt_from_ut1(jd_ut1: float, delta_t: float) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `jd_ut1` | `float` | days (UT1) | Julian day in UT1, in days. |
  | `delta_t` | `float` | seconds | TT minus UT1, in seconds. At most 1000000 in size. |

- **Result:** Type `float`. The Julian day in TT, in days.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: `jd_ut1` is not a number, or `delta_t` is not a number or is larger than 1000000 seconds in size. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import math

import pyrmathsky as sky

print(f"{sky.tt_from_ut1(2460389.5, 69.2):.6f}")
```

```text
2460389.500801
```

- **Method:** It adds `delta_t`, changed to days, to the Julian day.

### `ut1_from_tt`

- **In plain words:** Changes a time on the smooth scale (TT) to the Earth-turning scale (UT1). You need it to go back from an astronomy time to a clock time.

- **Call:** `ut1_from_tt(jd_tt: float, delta_t: float) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `jd_tt` | `float` | days (TT) | Julian day in TT, in days. |
  | `delta_t` | `float` | seconds | TT minus UT1, in seconds. At most 1000000 in size. |

- **Result:** Type `float`. The Julian day in UT1, in days.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: `jd_tt` is not a number, or `delta_t` is not a number or is larger than 1000000 seconds in size. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import math

import pyrmathsky as sky

print(f"{sky.ut1_from_tt(2460389.5, 69.2):.6f}")
```

```text
2460389.499199
```

- **Method:** It subtracts `delta_t`, changed to days, from the Julian day.

### `mean_obliquity`

- **In plain words:** Tells you the tilt of the Earth's axis at a given time. You need it to change between ecliptic and equatorial coordinates.

- **Call:** `mean_obliquity(jd_tt: float) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `jd_tt` | `float` | days (TT) | Julian day in TT, in days. Within 365250 days of J2000.0. |

- **Result:** Type `float`. The mean tilt of the axis, in radians. It is about 0.409 radians.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: `jd_tt` is not a number, or it is more than 365250 days from J2000.0. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import math

import pyrmathsky as sky

print(f"{math.degrees(sky.mean_obliquity(2460389.5)):.4f} degrees")
```

```text
23.4361 degrees
```

- **Method:** It evaluates a polynomial in time that gives the slow change of the tilt.

### `nutation`

- **In plain words:** Tells you how much the Earth's axis wobbles at a given time. You need it when you want sky positions that are exact to a few arcseconds.

- **Call:** `nutation(jd_tt: float) -> Nutation`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `jd_tt` | `float` | days (TT) | Julian day in TT, in days. Within 365250 days of J2000.0. |

- **Result:** Type `Nutation`. A `Nutation` with `longitude` and `obliquity`, both small angles in radians. Fields of `Nutation`: `longitude: float`, `obliquity: float`.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: `jd_tt` is not a number, or it is more than 365250 days from J2000.0. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import math

import pyrmathsky as sky

n = sky.nutation(2460389.5)
print(f"{n.longitude:.8f} {n.obliquity:.8f}")
```

```text
-0.00002205 0.00004483
```

- **Method:** It adds the terms of a short series of the wobble.

### `ecliptic_to_equatorial`

- **In plain words:** Changes a place on the sky from ecliptic coordinates to right ascension and declination. You need it when a position comes as a longitude along the Sun's path.

- **Call:** `ecliptic_to_equatorial(longitude: float, latitude: float, obliquity: float) -> Equatorial`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `longitude` | `float` | radians | ecliptic longitude, in radians. Any finite number. |
  | `latitude` | `float` | radians | ecliptic latitude, in radians. From -pi/2 to pi/2. |
  | `obliquity` | `float` | radians | tilt of the axis, in radians. From -pi/2 to pi/2. Use `mean_obliquity`. |

- **Result:** Type `Equatorial`. An `Equatorial` with `right_ascension` (0 up to 2 pi) and `declination`, in radians. Fields of `Equatorial`: `right_ascension: float`, `declination: float`.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: an input is not a number, `latitude` is outside -pi/2 to pi/2, or `obliquity` is outside -pi/2 to pi/2. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import math

import pyrmathsky as sky

eps = sky.mean_obliquity(2460389.5)
q = sky.ecliptic_to_equatorial(math.radians(90.0), 0.0, eps)
print(f"{q.right_ascension:.6f} {q.declination:.6f}")
```

```text
1.570796 0.409038
```

- **Method:** It turns the coordinates about the axis by the angle of the tilt.

### `equatorial_to_horizontal`

- **In plain words:** Tells you where in your own sky a body is: its compass direction and its height above the horizon. You need it to point a telescope or to know if a body is up.

- **Call:** `equatorial_to_horizontal(hour_angle: float, declination: float, latitude: float) -> Horizontal`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `hour_angle` | `float` | radians | hour angle of the body, in radians. Any finite number. |
  | `declination` | `float` | radians | declination of the body, in radians. From -pi/2 to pi/2. |
  | `latitude` | `float` | radians | latitude of the observer, in radians. From -pi/2 to pi/2. |

- **Result:** Type `Horizontal`. A `Horizontal` with `azimuth` (0 up to 2 pi, from the north to the east) and `altitude`, in radians. Fields of `Horizontal`: `azimuth: float`, `altitude: float`.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: an input is not a number, or `declination` or `latitude` is outside -pi/2 to pi/2. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import math

import pyrmathsky as sky

h = sky.equatorial_to_horizontal(math.radians(30.0), math.radians(20.0), math.radians(51.48))
print(f"{h.azimuth:.6f} {h.altitude:.6f}")
```

```text
3.978587 0.885793
```

- **Method:** It turns the equatorial coordinates into the local frame of the observer with spherical trigonometry.

### `greenwich_mean_sidereal_time`

- **In plain words:** Tells you which part of the sky is on the meridian at Greenwich, in star time. You need it to find the hour angle of a body.

- **Call:** `greenwich_mean_sidereal_time(jd_ut1: float) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `jd_ut1` | `float` | days (UT1) | Julian day in UT1, in days. Within 365250 days of J2000.0. |

- **Result:** Type `float`. The mean sidereal time at Greenwich, in radians, from 0 up to 2 pi.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: `jd_ut1` is not a number, or it is more than 365250 days from J2000.0. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import math

import pyrmathsky as sky

print(f"{sky.greenwich_mean_sidereal_time(2460389.5):.6f}")
```

```text
3.107014
```

- **Method:** It evaluates a polynomial in time that gives the angle of the Earth.

### `greenwich_apparent_sidereal_time`

- **In plain words:** Tells you the star time at Greenwich with the wobble of the axis included. Use it when you need the most exact answer.

- **Call:** `greenwich_apparent_sidereal_time(jd_ut1: float, jd_tt: float) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `jd_ut1` | `float` | days (UT1) | Julian day in UT1, in days. Within 365250 days of J2000.0. |
  | `jd_tt` | `float` | days (TT) | the same instant in TT, in days. Within 365250 days of J2000.0. |

- **Result:** Type `float`. The apparent sidereal time at Greenwich, in radians, from 0 up to 2 pi.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: `jd_ut1` or `jd_tt` is not a number, or is more than 365250 days from J2000.0. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import math

import pyrmathsky as sky

print(f"{sky.greenwich_apparent_sidereal_time(2460389.5, 2460389.5008):.6f}")
```

```text
3.106993
```

- **Method:** It adds the effect of the nutation to the mean sidereal time.

### `angular_separation`

- **In plain words:** Tells you how far apart two points on the sky are, as an angle. You need it to ask if two bodies are close.

- **Call:** `angular_separation(ra1: float, dec1: float, ra2: float, dec2: float) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `ra1` | `float` | radians | right ascensions of the two points, in radians. Any finite number. |
  | `ra2` | `float` | radians | right ascensions of the two points, in radians. Any finite number. |
  | `dec1` | `float` | radians | declinations of the two points, in radians. From -pi/2 to pi/2. |
  | `dec2` | `float` | radians | declinations of the two points, in radians. From -pi/2 to pi/2. |

- **Result:** Type `float`. The angle between the two points, in radians, from 0 to pi.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: an input is not a number, or a declination is outside -pi/2 to pi/2. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import math

import pyrmathsky as sky

d = sky.angular_separation(0.0, 0.0, math.radians(90.0), 0.0)
print(f"{math.degrees(d):.1f} degrees")
```

```text
90.0 degrees
```

- **Method:** It uses a formula of spherical trigonometry that stays exact for very small angles.

### `sun_position`

- **In plain words:** Tells you where the Sun is on the sky at a given time. You need it for sunrise, shadows and solar panels.

- **Call:** `sun_position(jd_tt: float) -> SunPosition`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `jd_tt` | `float` | days (TT) | Julian day in TT, in days. Within 365250 days of J2000.0. |

- **Result:** Type `SunPosition`. A `SunPosition` with `true_longitude`, `apparent_longitude`, `distance` (in astronomical units), `right_ascension` and `declination`. Angles are in radians. The error is about 0.01 degree. Fields of `SunPosition`: `true_longitude: float`, `apparent_longitude: float`, `distance: float`, `right_ascension: float`, `declination: float`.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: `jd_tt` is not a number, or it is more than 365250 days from J2000.0. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import math

import pyrmathsky as sky

s = sky.sun_position(2460389.5)
print(f"{s.apparent_longitude:.6f} {s.distance:.6f} {s.declination:.6f}")
```

```text
6.280966 0.995848 -0.000883
```

- **Method:** It sums a short series for the orbit of the Earth and corrects the result for the wobble and for the speed of light.

### `moon_position`

- **In plain words:** Tells you where the Moon is on the sky at a given time, and how far away it is. You need it for moonrise, eclipses and tides.

- **Call:** `moon_position(jd_tt: float) -> MoonPosition`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `jd_tt` | `float` | days (TT) | Julian day in TT, in days. Within 365250 days of J2000.0. |

- **Result:** Type `MoonPosition`. A `MoonPosition` with ecliptic `longitude`, `latitude` and `apparent_longitude`, `right_ascension`, `declination`, `parallax` (all in radians) and `distance` (in kilometres). The error is about 10 arcseconds. Fields of `MoonPosition`: `longitude: float`, `latitude: float`, `distance: float`, `parallax: float`, `apparent_longitude: float`, `right_ascension: float`, `declination: float`.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: `jd_tt` is not a number, or it is more than 365250 days from J2000.0. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import math

import pyrmathsky as sky

m = sky.moon_position(2460389.5)
print(f"{m.apparent_longitude:.6f} {m.distance:.1f} {m.declination:.6f}")
```

```text
2.133538 400815.5 0.428904
```

- **Method:** It sums the terms of a shortened lunar series.

### `geocentric_observer`

- **In plain words:** Tells you where an observer stands, as seen from the centre of the Earth. The Earth is a little flat, so this takes more than the latitude. You need it before `topocentric_equatorial`.

- **Call:** `geocentric_observer(latitude: float, height_m: float) -> ObserverPosition`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `latitude` | `float` | radians | geodetic latitude, in radians. From -pi/2 to pi/2. |
  | `height_m` | `float` | metres | height above sea level, in metres. From -10000 to 100000. |

- **Result:** Type `ObserverPosition`. An `ObserverPosition` with `rho_sin` and `rho_cos`. They are lengths in units of the equatorial radius of the Earth. Fields of `ObserverPosition`: `rho_sin: float`, `rho_cos: float`.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: an input is not a number, `latitude` is outside -pi/2 to pi/2, or `height_m` is outside -10000 to 100000. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import math

import pyrmathsky as sky

o = sky.geocentric_observer(math.radians(51.48), 100.0)
print(f"{o.rho_sin:.6f} {o.rho_cos:.6f}")
```

```text
0.778763 0.624078
```

- **Method:** It uses the flattened shape of the Earth to find the distances from the equator plane and from the polar axis.

### `topocentric_equatorial`

- **In plain words:** Tells you where a near body, such as the Moon, appears from your place, and not from the centre of the Earth. You need it when a body is close enough that your position matters.

- **Call:** `topocentric_equatorial(right_ascension: float, declination: float, distance_km: float, latitude: float, height_m: float, local_sidereal_time: float) -> Equatorial`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `right_ascension` | `float` | radians | right ascension seen from the centre of the Earth, in radians. |
  | `declination` | `float` | radians | declination seen from the centre of the Earth, in radians. From -pi/2 to pi/2. |
  | `distance_km` | `float` | kilometres | distance of the body, in kilometres. It must be above 0. |
  | `latitude` | `float` | radians | geodetic latitude of the observer, in radians. From -pi/2 to pi/2. |
  | `height_m` | `float` | metres | height of the observer, in metres. From -10000 to 100000. |
  | `local_sidereal_time` | `float` | radians | sidereal time at the observer, in radians. |

- **Result:** Type `Equatorial`. An `Equatorial` with the new `right_ascension` and `declination`, in radians.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: an input is not a number or is outside its range. The error names the first input that fails. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import math

import pyrmathsky as sky

t = sky.topocentric_equatorial(1.0, 0.2, 384400.0, math.radians(51.48), 100.0, 0.5)
print(f"{t.right_ascension:.6f} {t.declination:.6f}")
```

```text
1.005113 0.189013
```

- **Method:** It subtracts the parallax shift that the position of the observer causes.

### `moon_topocentric`

- **In plain words:** Tells you where the Moon appears in right ascension and declination from your place on Earth.

- **Call:** `moon_topocentric(jd_ut1: float, delta_t: float, latitude: float, longitude: float, height_m: float) -> Equatorial`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `jd_ut1` | `float` | days | UT1 Julian day. Within 365250 days of J2000.0. |
  | `delta_t` | `float` | seconds | TT minus UT1, in seconds. |
  | `latitude` | `float` | radians | geodetic latitude of the observer, in radians. From -pi/2 to pi/2. |
  | `longitude` | `float` | radians | east longitude of the observer, in radians. |
  | `height_m` | `float` | metres | height of the observer, in metres. From -10000 to 100000. |

- **Result:** Type `Equatorial`. An `Equatorial` with `right_ascension` and `declination`, in radians.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: an input is not a number or is outside its range.
  - `TypeError`. Cause: an argument has the wrong type.

- **Example:**

```python
import pyrmathsky as sky

t = sky.moon_topocentric(2451545.0, 69.0, 0.7, -1.7, 100.0)
print(f"{t.right_ascension:.6f} {t.declination:.6f}")
```

```text
3.890458 -0.202075
```

- **Method:** It computes the Moon's geocentric position and applies the observer parallax correction.

### `moon_horizontal`

- **In plain words:** Tells you where the Moon appears in azimuth and altitude from your place on Earth.

- **Call:** `moon_horizontal(jd_ut1: float, delta_t: float, latitude: float, longitude: float, height_m: float) -> Horizontal`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `jd_ut1` | `float` | days | UT1 Julian day. Within 365250 days of J2000.0. |
  | `delta_t` | `float` | seconds | TT minus UT1, in seconds. |
  | `latitude` | `float` | radians | geodetic latitude of the observer, in radians. From -pi/2 to pi/2. |
  | `longitude` | `float` | radians | east longitude of the observer, in radians. |
  | `height_m` | `float` | metres | height of the observer, in metres. From -10000 to 100000. |

- **Result:** Type `Horizontal`. A `Horizontal` with `azimuth` and `altitude`, in radians.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: an input is not a number or is outside its range.
  - `TypeError`. Cause: an argument has the wrong type.

- **Example:**

```python
import pyrmathsky as sky

h = sky.moon_horizontal(2451545.0, 69.0, 0.7, -1.7, 100.0)
print(f"{h.azimuth:.6f} {h.altitude:.6f}")
```

```text
2.364276 0.462205
```

- **Method:** It computes the Moon's topocentric equatorial coordinates and transforms them to horizontal coordinates.

### `refraction_from_apparent`

- **In plain words:** Tells you how much the air lifts a body that you see at a given height. Use it to find the true height from the height that you see.

- **Call:** `refraction_from_apparent(altitude: float, pressure_hpa: float, temperature_c: float) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `altitude` | `float` | radians | the height that you see above the horizon, in radians. From -2 degrees to pi/2. |
  | `pressure_hpa` | `float` | hPa | air pressure, in hectopascals. Zero or more. |
  | `temperature_c` | `float` | degrees Celsius | air temperature, in degrees Celsius. Above -273. |

- **Result:** Type `float`. The lift by the air, in radians.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: an input is not a number, `altitude` is outside its range, `pressure_hpa` is below 0, or `temperature_c` is not above -273. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import math

import pyrmathsky as sky

r = sky.refraction_from_apparent(math.radians(10.0), 1010.0, 10.0)
print(f"{math.degrees(r) * 60:.2f} arcminutes")
```

```text
5.39 arcminutes
```

- **Method:** It uses an empirical formula for the bending of light, scaled for pressure and temperature.

### `refraction_from_true`

- **In plain words:** Tells you how much the air lifts a body at a given true height. Use it to find the height that you will see from the true height.

- **Call:** `refraction_from_true(altitude: float, pressure_hpa: float, temperature_c: float) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `altitude` | `float` | radians | the true height above the horizon, in radians. From -2 degrees to pi/2. |
  | `pressure_hpa` | `float` | hPa | air pressure, in hectopascals. Zero or more. |
  | `temperature_c` | `float` | degrees Celsius | air temperature, in degrees Celsius. Above -273. |

- **Result:** Type `float`. The lift by the air, in radians.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: an input is not a number, `altitude` is outside its range, `pressure_hpa` is below 0, or `temperature_c` is not above -273. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import math

import pyrmathsky as sky

r = sky.refraction_from_true(math.radians(10.0), 1010.0, 10.0)
print(f"{math.degrees(r) * 60:.2f} arcminutes")
```

```text
5.41 arcminutes
```

- **Method:** It uses an empirical formula for the bending of light, scaled for pressure and temperature.

### `phase_angle`

- **In plain words:** Tells you the angle Sun-Moon-Earth, seen from the Moon. It is small when the Moon looks full and large when it looks new.

- **Call:** `phase_angle(elongation: float, sun_distance_km: float, moon_distance_km: float) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `elongation` | `float` | radians | angle between the Sun and the Moon in the sky, in radians. From 0 to pi. |
  | `sun_distance_km` | `float` | kilometres | distance from the Earth to the Sun, in kilometres. Above 0. |
  | `moon_distance_km` | `float` | kilometres | distance from the Earth to the Moon, in kilometres. Above 0. |

- **Result:** Type `float`. The phase angle, in radians, from 0 to pi.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: an input is not a number, `elongation` is outside 0 to pi, or a distance is not above 0. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import math

import pyrmathsky as sky

i = sky.phase_angle(math.radians(90.0), 149597870.7, 384400.0)
print(f"{math.degrees(i):.2f} degrees")
```

```text
89.85 degrees
```

- **Method:** It solves the triangle Earth-Moon-Sun.

### `illuminated_fraction`

- **In plain words:** Tells you how much of the Moon's face is lit, from 0 (dark) to 1 (fully lit). You need it to draw the Moon or to say how bright the night is.

- **Call:** `illuminated_fraction(phase_angle: float) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `phase_angle` | `float` | radians | phase angle, in radians. From 0 to pi. |

- **Result:** Type `float`. The lit fraction, from 0 to 1.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: `phase_angle` is not a number, or it is outside 0 to pi. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import math

import pyrmathsky as sky

print(f"{sky.illuminated_fraction(math.radians(90.0)):.3f}")
```

```text
0.500
```

- **Method:** It evaluates (1 + cos of the phase angle) divided by 2.

### `bright_limb_angle`

- **In plain words:** Tells you which way the lit edge of the Moon points in the sky. You need it to draw the Moon with the right tilt.

- **Call:** `bright_limb_angle(sun_right_ascension: float, sun_declination: float, moon_right_ascension: float, moon_declination: float) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `sun_right_ascension` | `float` | radians | right ascension of the Sun, in radians. |
  | `sun_declination` | `float` | radians | declination of the Sun, in radians. From -pi/2 to pi/2. |
  | `moon_right_ascension` | `float` | radians | right ascension of the Moon, in radians. |
  | `moon_declination` | `float` | radians | declination of the Moon, in radians. From -pi/2 to pi/2. |

- **Result:** Type `float`. The angle of the lit edge, in radians. It is measured from the north point of the Moon to the east.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: an input is not a number, or a declination is outside -pi/2 to pi/2. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import math

import pyrmathsky as sky

a = sky.bright_limb_angle(0.0, 0.0, math.radians(90.0), math.radians(10.0))
print(f"{math.degrees(a):.2f} degrees")
```

```text
270.00 degrees
```

- **Method:** It uses a formula of spherical trigonometry on the positions of the Sun and the Moon.

### `moon_illumination`

- **In plain words:** Tells you how lit the Moon is at a given time. It gives the elongation, the phase angle and the lit fraction in one call.

- **Call:** `moon_illumination(jd_tt: float) -> MoonIllumination`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `jd_tt` | `float` | days (TT) | Julian day in TT, in days. Within 365250 days of J2000.0. |

- **Result:** Type `MoonIllumination`. A `MoonIllumination` with `elongation`, `phase_angle` (both in radians) and `illuminated_fraction` (from 0 to 1). Fields of `MoonIllumination`: `elongation: float`, `phase_angle: float`, `illuminated_fraction: float`.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: `jd_tt` is not a number, or it is more than 365250 days from J2000.0. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import math

import pyrmathsky as sky

m = sky.moon_illumination(2460389.5)
print(f"{m.elongation:.4f} {m.phase_angle:.4f} {m.illuminated_fraction:.4f}")
```

```text
2.1333 1.0060 0.7676
```

- **Method:** It finds the Sun and the Moon with `sun_position` and `moon_position`, then it finds the phase from the angle between them.

### `next_moon_quarter`

- **In plain words:** Tells you the next new Moon, first quarter, full Moon or last quarter after a given time, and when it happens.

- **Call:** `next_moon_quarter(jd_tt: float) -> MoonQuarter`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `jd_tt` | `float` | days (TT) | Julian day in TT, in days. Within 365250 days of J2000.0. The search needs up to ten more days inside that range. |

- **Result:** Type `MoonQuarter`. A `MoonQuarter` with `quarter` (`New`, `FirstQuarter`, `Full` or `LastQuarter`) and `jd_tt`, the time of the event in TT. Fields of `MoonQuarter`: `quarter: Quarter`, `jd_tt: float`.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: `jd_tt` is not a number, the search leaves the range, or the search finds no quarter in ten days. Correct it: give inputs inside the limits of the table.
  - `NoConvergenceError` (also an `ArithmeticError`). Cause: the search finds no quarter in ten days. Correct it: choose another time.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import math

import pyrmathsky as sky

q = sky.next_moon_quarter(2460389.5)
print(q.quarter.name, f"{q.jd_tt:.4f}")
```

```text
FULL 2460394.7931
```

- **Method:** It steps forward in time and then bisects, which means it halves the search window, until the Moon and Sun longitudes have the angle of the quarter.

### `local_solar_eclipse`

- **In plain words:** Tells you if a place sees a solar eclipse near a given time, when it starts, peaks and ends there, and how much of the Sun is covered.

- **Call:** `local_solar_eclipse(jd_tt: float, delta_t: float, latitude: float, longitude: float, height_m: float) -> LocalSolarEclipse | None`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `jd_tt` | `float` | days (TT) | Julian day near the eclipse. Within 365250 days of J2000.0. |
  | `delta_t` | `float` | seconds | TT minus UT1. Its size is at most 1e6. |
  | `latitude` | `float` | radians | Geodetic latitude, from -pi/2 to pi/2. |
  | `longitude` | `float` | radians | Longitude, east positive. |
  | `height_m` | `float` | metres | Height of the observer, from -10000 to 100000. |

- **Result:** Type `LocalSolarEclipse`, or `None` when the disks do not overlap for this observer within 0.25 day of `jd_tt`. Fields of `LocalSolarEclipse`: `kind: LocalSolarEclipseKind` (`PARTIAL`, `ANNULAR` or `TOTAL`), `maximum: LocalContact`, `magnitude: float` (fraction of the Sun diameter covered), `moon_sun_ratio: float`, `first_contact: LocalContact`, `second_contact: LocalContact | None`, `third_contact: LocalContact | None`, `fourth_contact: LocalContact`. A `LocalContact` has `jd_tt: float` and `sun_altitude: float` (radians, without refraction). The function does not test the horizon: a negative altitude means that the Sun is down.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: an input is not a number or is outside the limits of the table. Correct it: give inputs inside the limits.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import math

import pyrmathsky as sky

e = sky.local_solar_eclipse(2460409.26, 69.0, math.radians(32.78), math.radians(-96.8), 150.0)
print(e.kind.name, f"{e.maximum.jd_tt:.4f}", f"{e.magnitude:.3f}")
```

```text
TOTAL 2460409.2809 1.018
```

- **Method:** It computes the topocentric Sun and Moon disks of the library model and searches for the times where they touch.

### `next_apsis_kepler`

- **In plain words:** Tells you the next time a planet is nearest to the Sun (perihelion) or farthest from it (aphelion), for a two-body orbit that you give.

- **Call:** `next_apsis_kepler(jd_tt: float, apsis: Apsis | int, epoch_jd_tt: float, mean_anomaly: float, mean_motion: float, semi_major_axis: float, eccentricity: float) -> ApsisEvent`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `jd_tt` | `float` | days (TT) | Search start. Within 365250 days of J2000.0. |
  | `apsis` | `Apsis` or `int` | none | `Apsis.PERIHELION` (0) or `Apsis.APHELION` (1). |
  | `epoch_jd_tt` | `float` | days (TT) | Epoch of the mean anomaly. |
  | `mean_anomaly` | `float` | radians | Mean anomaly at the epoch. |
  | `mean_motion` | `float` | radians per day | Must be greater than zero. |
  | `semi_major_axis` | `float` | au | Must be greater than zero. |
  | `eccentricity` | `float` | none | From 0 up to, but not including, 1. |

- **Result:** Type `ApsisEvent`. Fields: `jd_tt: float`, the time in TT, and `distance: float`, the distance in au.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: an input is not a number or is outside its limits. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import math

import pyrmathsky as sky

e = sky.next_apsis_kepler(
    2451601.25, sky.Apsis.PERIHELION, 2451600.25, 0.0, math.tau / 87.969, 0.387, 0.2056
)
print(f"{e.jd_tt:.4f} {e.distance:.4f}")
```

```text
2451688.2190 0.3074
```

- **Method:** It solves Kepler's equation for two-body motion. It does not include perturbations by other planets.

### `next_apsis_search`

- **In plain words:** Tells you the next perihelion or aphelion of a planet by searching for the smallest or largest distance that your function gives.

- **Call:** `next_apsis_search(jd_tt: float, apsis: Apsis | int, step_days: float, distance_au: Callable[[float], float]) -> ApsisEvent`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `jd_tt` | `float` | days (TT) | Search start. Within 365250 days of J2000.0. |
  | `apsis` | `Apsis` or `int` | none | `Apsis.PERIHELION` (0) or `Apsis.APHELION` (1). |
  | `step_days` | `float` | days | Scan step. Must be greater than zero. |
  | `distance_au` | `Callable[[float], float]` | au | Gives the distance for a time in TT days. |

- **Result:** Type `ApsisEvent`. Fields: `jd_tt: float`, the time in TT, and `distance: float`, the distance in au.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: an input is outside its limits, or your function raises an error. Correct it: give inputs inside the limits of the table.
  - `NoConvergenceError` (also an `ArithmeticError`). Cause: the search finds no extremum in its range. Correct it: change the start or the step.
  - `TypeError`. Cause: an argument has the wrong type. Correct it: pass a number and a function.

- **Example:**

```python
import math

import pyrmathsky as sky


def distance(jd):
    return 1.0 - 0.0167 * math.cos(math.tau * (jd - 2451547.0) / 365.25)


e = sky.next_apsis_search(2451560.0, sky.Apsis.APHELION, 5.0, distance)
print(f"{e.jd_tt:.1f} {e.distance:.4f}")
```

```text
2451729.6 1.0167
```

- **Method:** It scans with the step, then narrows the extremum with a golden-section search.

### `planet_transit_search`

- **In plain words:** Tells you when a planet crosses the disc of the Sun, as seen from the centre of the Earth, between two times.

- **Call:** `planet_transit_search(jd_tt_start: float, jd_tt_end: float, sun_radius_km: float, planet_radius_km: float, sun: Callable[[float], SkyPosition], planet: Callable[[float], SkyPosition]) -> Transit | None`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `jd_tt_start` | `float` | days (TT) | Start of the search. Within 365250 days of J2000.0. |
  | `jd_tt_end` | `float` | days (TT) | End of the search. Must be after the start. |
  | `sun_radius_km` | `float` | km | Must be greater than zero. |
  | `planet_radius_km` | `float` | km | Must be greater than zero. |
  | `sun` | `Callable[[float], SkyPosition]` | radians, au | Gives the Sun position for a time in TT days. |
  | `planet` | `Callable[[float], SkyPosition]` | radians, au | Gives the planet position for a time in TT days. |

- **Result:** Type `Transit` or `None` when there is no transit. Fields: `exterior_ingress`, `interior` (a pair or `None`), `greatest`, `exterior_egress` (all TT days) and `min_separation` (radians).
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: an input is outside its limits, or your function raises an error. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type. Correct it: pass numbers and functions.

- **Example:**

```python
import math

import pyrmathsky as sky

MID = 2458800.3


def sun(jd):
    return sky.SkyPosition(0.0, 0.0, 1.0)


def planet(t):
    return sky.SkyPosition((-0.02 * (t - MID)) % math.tau, 0.0, 0.5)


tr = sky.planet_transit_search(MID - 1.0, MID + 1.0, 700000.0, 6000.0, sun, planet)
print(f"{tr.greatest:.4f} {tr.min_separation:.6f}")
```

```text
2458800.3000 0.000000
```

- **Method:** It finds when the separation of the two centres equals the sum or the difference of the semi-diameters, by bisection, and takes the smallest separation as the greatest transit.

### `sun_rise_set`

- **In plain words:** Tells you when the Sun rises, when it is highest and when it sets on a given day at a given place.

- **Call:** `sun_rise_set(jd_ut1_start: float, delta_t: float, latitude: float, longitude: float) -> DayEvents`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `jd_ut1_start` | `float` | days (UT1) | start of the day, as a UT1 Julian day. Within 365250 days of J2000.0. |
  | `delta_t` | `float` | seconds | TT minus UT1, in seconds. At most 1000000 in size. |
  | `latitude` | `float` | radians | geodetic latitude, in radians. From -pi/2 to pi/2. |
  | `longitude` | `float` | radians | longitude, in radians. East is positive. At most 2 pi in size. |

- **Result:** Type `DayEvents`. A `DayEvents` with `rise`, `transit` and `set` as UT1 Julian days. Near the poles, in polar day or night, `rise` and `set` can be `None`. Fields of `DayEvents`: `rise: float | None`, `transit: float | None`, `set: float | None`.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: an input is not a number or is outside its range, or the Sun position has no value. Correct it: give inputs inside the limits of the table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the Sun position has no value. Correct it: choose another day or place.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import math

import pyrmathsky as sky

start = sky.julian_day(2024, 3, 20.0)
e = sky.sun_rise_set(start, sky.delta_t(2024.0), math.radians(51.48), 0.0)
for name, jd in (("rise", e.rise), ("transit", e.transit), ("set", e.set)):
    print(name, "none" if jd is None else f"{(jd - start) * 24:.2f} h UT1")
```

```text
rise 6.03 h UT1
transit 12.12 h UT1
set 18.23 h UT1
```

- **Method:** It calls `rise_transit_set` with the Sun and the standard altitude of -50 arcminutes.

### `sun_times`

- **In plain words:** Gives sunrise, solar noon, sunset, the three twilights and the length of the day for one day at one place, in one call.

- **Call:** `sun_times(year: int, month: int, day: int, utc_offset_hours: float, latitude_deg: float, longitude_deg: float) -> SunTimes`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `year` | `int` | year | calendar year of the local day. A whole number. |
  | `month` | `int` | month | month of the local day. From 1 to 12. |
  | `day` | `int` | day | day of the month. A real day of that month. |
  | `utc_offset_hours` | `float` | hours | local clock minus UTC, with summer time in it. At most 24 in size. |
  | `latitude_deg` | `float` | degrees | latitude, north is positive. From -90 to 90. |
  | `longitude_deg` | `float` | degrees | longitude, east is positive. From -180 to 180. |

  The inputs are plain numbers. A caller with measured inputs uses `sun_rise_set_u` and `twilight_u`.

- **Result:** Type `SunTimes`, a frozen record. Fields: `sunrise`, `noon`, `sunset`, `civil_dawn`, `civil_dusk`, `nautical_dawn`, `nautical_dusk`, `astronomical_dawn` and `astronomical_dusk` are local hours, or `None` when that time does not happen on the day. `day_length` is the time with the Sun up, in hours. `kind` is a `DayKind` (`NORMAL`, `POLAR_DAY` or `POLAR_NIGHT`). `delta_t` is the delta T that was used, in seconds.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: an input is not a number or is outside its range. Correct it: give inputs inside the limits of the table; the `field` of the error names the input.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import pyrmathsky as sky

t = sky.sun_times(
    year=2026, month=6, day=21, utc_offset_hours=1.0, latitude_deg=51.5, longitude_deg=-0.1
)
print(f"{t.sunrise:.2f} {t.sunset:.2f} {t.day_length:.2f} {sky.DayKind(t.kind).name}")
```

```text
4.72 21.36 16.64 NORMAL
```

- **Method:** It calls the sunrise and the twilight search of the Rust core for the local day and joins the results. The method is in `docs/methods/whole_task.md`.

### `moon_rise_set`

- **In plain words:** Tells you when the Moon rises, when it is highest and when it sets on a given day at a given place. The Moon can rise late, so a day can have no moonrise.

- **Call:** `moon_rise_set(jd_ut1_start: float, delta_t: float, latitude: float, longitude: float) -> DayEvents`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `jd_ut1_start` | `float` | days (UT1) | start of the day, as a UT1 Julian day. Within 365250 days of J2000.0. |
  | `delta_t` | `float` | seconds | TT minus UT1, in seconds. At most 1000000 in size. |
  | `latitude` | `float` | radians | geodetic latitude, in radians. From -pi/2 to pi/2. |
  | `longitude` | `float` | radians | longitude, in radians. East is positive. At most 2 pi in size. |

- **Result:** Type `DayEvents`. A `DayEvents` with `rise`, `transit` and `set`. A missing event is `None`.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: an input is not a number or is outside its range, or the Moon state is not finite. Correct it: give inputs inside the limits of the table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the Moon position has no value. Correct it: choose another day or place.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import math

import pyrmathsky as sky

start = sky.julian_day(2024, 3, 20.0)
e = sky.moon_rise_set(start, sky.delta_t(2024.0), math.radians(51.48), 0.0)
for name, jd in (("rise", e.rise), ("transit", e.transit), ("set", e.set)):
    print(name, "none" if jd is None else f"{(jd - start) * 24:.2f} h UT1")
```

```text
rise 12.82 h UT1
transit 21.19 h UT1
set 4.92 h UT1
```

- **Method:** It calls `rise_transit_set` with the position of the Moon.

### `twilight`

- **In plain words:** Tells you when the sky becomes light in the morning and dark in the evening. You choose how dark: civil, nautical or astronomical.

- **Call:** `twilight(jd_ut1_start: float, delta_t: float, latitude: float, longitude: float, kind: Twilight | int) -> DayEvents`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `jd_ut1_start` | `float` | days (UT1) | start of the day, as a UT1 Julian day. Within 365250 days of J2000.0. |
  | `delta_t` | `float` | seconds | TT minus UT1, in seconds. At most 1000000 in size. |
  | `latitude` | `float` | radians | geodetic latitude, in radians. From -pi/2 to pi/2. |
  | `longitude` | `float` | radians | longitude, in radians. East is positive. At most 2 pi in size. |
  | `kind` | `Twilight | int` | none | `Civil` (Sun 6 degrees below the horizon), `Nautical` (12 degrees) or `Astronomical` (18 degrees). |

- **Result:** Type `DayEvents`. A `DayEvents`. `rise` is dawn, `transit` is solar noon and `set` is dusk. A missing event is `None`.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: an input is not a number or is outside its range, or the Sun position has no value. Correct it: give inputs inside the limits of the table.
  - `NoValueError` (also an `ArithmeticError`). Cause: the Sun position has no value. Correct it: choose another day or place.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import math

import pyrmathsky as sky

start = sky.julian_day(2024, 3, 20.0)
e = sky.twilight(start, sky.delta_t(2024.0), math.radians(51.48), 0.0, sky.Twilight.CIVIL)
for name, jd in (("rise", e.rise), ("transit", e.transit), ("set", e.set)):
    print(name, "none" if jd is None else f"{(jd - start) * 24:.2f} h UT1")
```

```text
rise 5.48 h UT1
transit 12.12 h UT1
set 18.79 h UT1
```

- **Method:** It calls `rise_transit_set` with the Sun, at the depression that you chose.

### `rise_transit_set`

- **In plain words:** Finds when any body rises, crosses the meridian and sets in one day at one place. You need it for a body that the library has no ready function for. You give the body as a small function.

- **Call:** `rise_transit_set(jd_ut1_start: float, delta_t: float, latitude: float, longitude: float, body: Callable[[float], BodyState]) -> DayEvents`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `jd_ut1_start` | `float` | days (UT1) | start of the day, as a UT1 Julian day. Within 365250 days of J2000.0. |
  | `delta_t` | `float` | seconds | TT minus UT1, in seconds. At most 1000000 in size. |
  | `latitude` | `float` | radians | geodetic latitude, in radians. From -pi/2 to pi/2. |
  | `longitude` | `float` | radians | longitude, in radians. East is positive. At most 2 pi in size. |
  | `body` | `Callable[[float], BodyState]` | none | a function that gives a `BodyState` (right ascension, declination and the standard altitude of the event) for a TT time. |

- **Result:** Type `DayEvents`. A `DayEvents` with `rise`, `transit` and `set`. Each is a time or `None` when the event does not happen that day. `None` is not an error. The `body` function gives a `BodyState`. Fields of `BodyState`: `right_ascension: float`, `declination: float`, `standard_altitude: float`.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: an input is not a number or is outside its range. It also fails when `body` gives a value that is not finite or a declination above pi/2 in size, or when `body` itself fails. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import math

import pyrmathsky as sky


def sun_state(jd_tt):
    s = sky.sun_position(jd_tt)
    return sky.BodyState(s.right_ascension, s.declination, math.radians(-50 / 60))


start = sky.julian_day(2024, 3, 20.0)
e = sky.rise_transit_set(start, sky.delta_t(2024.0), math.radians(51.48), 0.0, sun_state)
for name, jd in (("rise", e.rise), ("transit", e.transit), ("set", e.set)):
    print(name, "none" if jd is None else f"{(jd - start) * 24:.2f} h UT1")
```

```text
rise 6.03 h UT1
transit 12.12 h UT1
set 18.23 h UT1
```

- **Method:** It samples the height of the body through the day and refines each crossing of the standard altitude.

### `constellation_at`

- **In plain words:** Gives the short name of the constellation that holds a direction, at the date of that direction. You give the boundary rows. This library does not include a list of real constellations.

- **Call:** `constellation_at(right_ascension: float, declination: float, jd_tt: float, boundaries: Sequence[tuple[float, float, float, str | bytes]]) -> str | None`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `right_ascension` | `float` | radians | right ascension at the equinox of `jd_tt`. Any finite number. It is reduced to the range 0 to 2 pi. |
  | `declination` | `float` | radians | declination at the equinox of `jd_tt`. From -pi/2 to pi/2. |
  | `jd_tt` | `float` | days (TT) | Julian day of the mean equinox of the coordinates. Within 365250 days of J2000.0. |
  | `boundaries` | sequence of rows | radians | rows in the B1875.0 frame. Each row is right ascension low, right ascension high, declination low, and a label of three ASCII characters or three bytes. `ra_low` is included and `ra_high` is excluded. Rows go from north to south: each `dec_low` is less than or equal to the one before it. |

- **Result:** Type `str` or `None`. The three-character label of the first row that holds the direction after it is moved to B1875.0, or `None` when no row holds it. `None` is not an error. An empty list of rows gives `None`.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: a number is not finite, the declination is outside -pi/2 to pi/2, `jd_tt` is outside its range, or a row is out of range or out of order. Correct it: give inputs inside the limits of the table.
  - `ValueError`. Cause: a label is not three bytes. Correct it: pass three ASCII characters, or three bytes.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str` where a number is required. Correct it: pass a number, and pass rows as a sequence of four-item rows.

- **Example:**

```python
import math

import pyrmathsky as sky

rows = [(0.0, math.tau, -math.pi / 2, "Aaa")]
print(sky.constellation_at(1.0, 0.5, 2451545.0, rows))
```

```text
Aaa
```

- **Method:** It moves the direction from the equinox of `jd_tt` to B1875.0 with the IAU 1976 precession, then uses the same row rule as `constellation_at_b1875`. Proper motion is not applied. The example row is made up and covers the whole sky, so the label is the label of that row.

### `constellation_at_b1875`

- **In plain words:** Gives the short name of the constellation that holds a direction that is already given for the epoch B1875.0. You give the boundary rows. This library does not include a list of real constellations.

- **Call:** `constellation_at_b1875(right_ascension: float, declination: float, boundaries: Sequence[tuple[float, float, float, str | bytes]]) -> str | None`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `right_ascension` | `float` | radians | right ascension in the B1875.0 frame. Any finite number. It is reduced to the range 0 to 2 pi. |
  | `declination` | `float` | radians | declination in the B1875.0 frame. From -pi/2 to pi/2. |
  | `boundaries` | sequence of rows | radians | rows in the B1875.0 frame. Each row is right ascension low, right ascension high, declination low, and a label of three ASCII characters or three bytes. `ra_low` is included and `ra_high` is excluded. Rows go from north to south: each `dec_low` is less than or equal to the one before it. |

- **Result:** Type `str` or `None`. The three-character label of the first row that holds the direction, or `None` when no row holds it. `None` is not an error. An empty list of rows gives `None`.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: a number is not finite, the declination is outside -pi/2 to pi/2, or a row is out of range or out of order. Correct it: give inputs inside the limits of the table.
  - `ValueError`. Cause: a label is not three bytes. Correct it: pass three ASCII characters, or three bytes.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str` where a number is required. Correct it: pass a number, and pass rows as a sequence of four-item rows.

- **Example:**

```python
import math

import pyrmathsky as sky

rows = [(0.0, math.tau, -math.pi / 2, "Aaa")]
print(sky.constellation_at_b1875(1.0, 0.5, rows))
```

```text
Aaa
```

- **Method:** It takes the first row with `ra_low` less than or equal to the right ascension, the right ascension less than `ra_high`, and the declination greater than or equal to `dec_low`. No precession is applied. The example row is made up and covers the whole sky, so the label is the label of that row.

### `day_of_week`

- **In plain words:** Gives the day of the week for a Julian day. 0 is Sunday and 6 is Saturday.

- **Call:** `day_of_week(jd: float) -> int`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `jd` | `float` | days | Julian day. Finite. |

- **Result:** Type `int`. 0 to 6, with 0 for Sunday.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside its range. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import pyrmathsky as sky

print(sky.day_of_week(2460390.0))
```

```text
3
```

- **Method:** It calls the C library function `rm_sky_day_of_week` and gives its result.

### `jd_from_unix`

- **In plain words:** Turns Unix time (seconds since 1970-01-01 00:00:00 UTC) into a Julian day.

- **Call:** `jd_from_unix(seconds: float) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `seconds` | `float` | seconds | Seconds since the Unix epoch. Finite. |

- **Result:** Type `float`. The Julian day, in days.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside its range. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import pyrmathsky as sky

print(sky.jd_from_unix(0.0))
```

```text
2440587.5
```

- **Method:** It calls the C library function `rm_sky_jd_from_unix` and gives its result.

### `unix_from_jd`

- **In plain words:** Turns a Julian day into Unix time (seconds since 1970-01-01 00:00:00 UTC).

- **Call:** `unix_from_jd(jd: float) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `jd` | `float` | days | Julian day. Finite. |

- **Result:** Type `float`. Seconds since the Unix epoch.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside its range. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import pyrmathsky as sky

print(sky.unix_from_jd(2440587.5))
```

```text
0.0
```

- **Method:** It calls the C library function `rm_sky_unix_from_jd` and gives its result.

### `equinox_solstice`

- **In plain words:** Finds the time of an equinox or a solstice of a year.

- **Call:** `equinox_solstice(year: int, k: int) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `year` | `int` | calendar year | Whole year, from -9999 to 9999. |
  | `k` | `int` | none | 0 March equinox, 1 June solstice, 2 September equinox, 3 December solstice. |

- **Result:** Type `float`. The time as a TT Julian day, in days.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside its range. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import pyrmathsky as sky

print(sky.equinox_solstice(2024, 0))
```

```text
2460389.6279706988
```

- **Method:** It calls the C library function `rm_sky_equinox_solstice` and gives its result.

### `equation_of_time`

- **In plain words:** Gives the difference between apparent and mean solar time.

- **Call:** `equation_of_time(jd_tt: float) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `jd_tt` | `float` | days (TT) | TT Julian day. Finite. |

- **Result:** Type `float`. The equation of time, in radians.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside its range. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import pyrmathsky as sky

print(f"{sky.equation_of_time(2451545.0):.9f}")
```

```text
-0.014402289
```

- **Method:** It calls the C library function `rm_sky_equation_of_time` and gives its result.

### `sun_hour_angle`

- **In plain words:** Gives the hour angle of the Sun for an observer.

- **Call:** `sun_hour_angle(jd_ut1: float, delta_t: float, longitude: float) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `jd_ut1` | `float` | days (UT1) | UT1 Julian day. Finite. |
  | `delta_t` | `float` | seconds | TT minus UT1. At most 1000000 in size. |
  | `longitude` | `float` | radians | East is positive. At most 2 pi in size. |

- **Result:** Type `float`. The hour angle, in radians.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside its range. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import pyrmathsky as sky

print(f"{sky.sun_hour_angle(2451545.0, 64.0, 0.0):.9f}")
```

```text
6.268766591
```

- **Method:** It calls the C library function `rm_sky_sun_hour_angle` and gives its result.

### `sun_horizontal`

- **In plain words:** Gives the azimuth and the altitude of the Sun for an observer.

- **Call:** `sun_horizontal(jd_ut1: float, delta_t: float, latitude: float, longitude: float) -> Horizontal`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `jd_ut1` | `float` | days (UT1) | UT1 Julian day. Finite. |
  | `delta_t` | `float` | seconds | TT minus UT1. At most 1000000 in size. |
  | `latitude` | `float` | radians | From -pi/2 to pi/2. |
  | `longitude` | `float` | radians | East is positive. At most 2 pi in size. |

- **Result:** Type `Horizontal`. A `Horizontal` with `azimuth` and `altitude`, in radians.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside its range. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import pyrmathsky as sky

h = sky.sun_horizontal(2451545.0, 64.0, 0.9, 0.1)
print(f"{h.azimuth:.6f} {h.altitude:.6f}")
```

```text
3.223228 0.266633
```

- **Method:** It calls the C library function `rm_sky_sun_horizontal` and gives its result.

### `parallactic_angle`

- **In plain words:** Gives the angle at a body between the direction to the north pole of the sky and the direction to the zenith.

- **Call:** `parallactic_angle(hour_angle: float, declination: float, latitude: float) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `hour_angle` | `float` | radians | Hour angle. Finite. |
  | `declination` | `float` | radians | From -pi/2 to pi/2. |
  | `latitude` | `float` | radians | From -pi/2 to pi/2. |

- **Result:** Type `float`. The parallactic angle, in radians.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside its range. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import pyrmathsky as sky

print(f"{sky.parallactic_angle(1.0, 0.5, 0.9):.9f}")
```

```text
0.782207346
```

- **Method:** It calls the C library function `rm_sky_parallactic_angle` and gives its result.

### `equatorial_to_ecliptic`

- **In plain words:** Turns right ascension and declination into ecliptic longitude and latitude.

- **Call:** `equatorial_to_ecliptic(right_ascension: float, declination: float, obliquity: float) -> Ecliptic`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `right_ascension` | `float` | radians | Finite. |
  | `declination` | `float` | radians | From -pi/2 to pi/2. |
  | `obliquity` | `float` | radians | Obliquity of the ecliptic. Finite. |

- **Result:** Type `Ecliptic`. An `Ecliptic` with `longitude` and `latitude`, in radians.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside its range. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import pyrmathsky as sky

e = sky.equatorial_to_ecliptic(1.0, 0.5, 0.409)
print(f"{e.longitude:.6f} {e.latitude:.6f}")
```

```text
1.070928 0.146728
```

- **Method:** It calls the C library function `rm_sky_equatorial_to_ecliptic` and gives its result.

### `horizontal_to_equatorial`

- **In plain words:** Turns azimuth and altitude into hour angle and declination.

- **Call:** `horizontal_to_equatorial(azimuth: float, altitude: float, latitude: float) -> HourAngleDeclination`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `azimuth` | `float` | radians | Finite. |
  | `altitude` | `float` | radians | From -pi/2 to pi/2. |
  | `latitude` | `float` | radians | From -pi/2 to pi/2. |

- **Result:** Type `HourAngleDeclination`. A `HourAngleDeclination` with `hour_angle` and `declination`, in radians.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside its range. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import pyrmathsky as sky

h = sky.horizontal_to_equatorial(1.0, 0.5, 0.7)
print(f"{h.hour_angle:.6f} {h.declination:.6f}")
```

```text
4.795106 0.736247
```

- **Method:** It calls the C library function `rm_sky_horizontal_to_equatorial` and gives its result.

### `equatorial_to_galactic`

- **In plain words:** Turns right ascension and declination (J2000.0) into galactic longitude and latitude.

- **Call:** `equatorial_to_galactic(right_ascension: float, declination: float) -> Galactic`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `right_ascension` | `float` | radians | Finite. |
  | `declination` | `float` | radians | From -pi/2 to pi/2. |

- **Result:** Type `Galactic`. A `Galactic` with `longitude` and `latitude`, in radians.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside its range. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import pyrmathsky as sky

g = sky.equatorial_to_galactic(1.0, 0.5)
print(f"{g.longitude:.6f} {g.latitude:.6f}")
```

```text
2.857237 -0.345932
```

- **Method:** It calls the C library function `rm_sky_equatorial_to_galactic` and gives its result.

### `galactic_to_equatorial`

- **In plain words:** Turns galactic longitude and latitude into right ascension and declination (J2000.0).

- **Call:** `galactic_to_equatorial(longitude: float, latitude: float) -> Equatorial`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `longitude` | `float` | radians | Finite. |
  | `latitude` | `float` | radians | From -pi/2 to pi/2. |

- **Result:** Type `Equatorial`. An `Equatorial` with `right_ascension` and `declination`, in radians.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside its range. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import pyrmathsky as sky

e = sky.galactic_to_equatorial(1.0, 0.5)
print(f"{e.right_ascension:.6f} {e.declination:.6f}")
```

```text
4.620574 0.571402
```

- **Method:** It calls the C library function `rm_sky_galactic_to_equatorial` and gives its result.

### `precess_equatorial`

- **In plain words:** Moves equatorial coordinates from the equinox of one date to the equinox of another date.

- **Call:** `precess_equatorial(right_ascension: float, declination: float, jd_tt_from: float, jd_tt_to: float) -> Equatorial`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `right_ascension` | `float` | radians | Finite. |
  | `declination` | `float` | radians | From -pi/2 to pi/2. |
  | `jd_tt_from` | `float` | days (TT) | Start date, as a TT Julian day. |
  | `jd_tt_to` | `float` | days (TT) | End date, as a TT Julian day. |

- **Result:** Type `Equatorial`. An `Equatorial` with `right_ascension` and `declination`, in radians.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside its range. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import pyrmathsky as sky

e = sky.precess_equatorial(1.0, 0.5, 2451545.0, 2460000.5)
print(f"{e.right_ascension:.6f} {e.declination:.6f}")
```

```text
1.006215 0.501209
```

- **Method:** It calls the C library function `rm_sky_precess_equatorial` and gives its result.

### `lunar_shadow_radii`

- **In plain words:** Gives the radii of the umbra and the penumbra of the Earth shadow at the distance of the Moon.

- **Call:** `lunar_shadow_radii(jd_tt: float) -> ShadowRadii`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `jd_tt` | `float` | days (TT) | TT Julian day. Finite. |

- **Result:** Type `ShadowRadii`. A `ShadowRadii` with `umbra` and `penumbra`, in radians.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside its range. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import pyrmathsky as sky

r = sky.lunar_shadow_radii(2451545.0)
print(f"{r.umbra:.6f} {r.penumbra:.6f}")
```

```text
0.011384 0.021036
```

- **Method:** It calls the C library function `rm_sky_lunar_shadow_radii` and gives its result.

### `next_solar_longitude`

- **In plain words:** Finds the next time that the Sun has a given ecliptic longitude.

- **Call:** `next_solar_longitude(jd_tt: float, longitude: float) -> float`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `jd_tt` | `float` | days (TT) | Start of the search, as a TT Julian day. |
  | `longitude` | `float` | radians | Target longitude. Finite. |

- **Result:** Type `float`. The time as a TT Julian day, in days.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside its range. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import pyrmathsky as sky

print(f"{sky.next_solar_longitude(2460390.0, 0.0):.4f}")
```

```text
2460754.8687
```

- **Method:** It calls the C library function `rm_sky_next_solar_longitude` and gives its result.

### `next_moon_apsis`

- **In plain words:** Finds the next perigee or apogee of the Moon after a date.

- **Call:** `next_moon_apsis(jd_tt: float) -> MoonApsis`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `jd_tt` | `float` | days (TT) | Start of the search, as a TT Julian day. |

- **Result:** Type `MoonApsis`. A `MoonApsis` with `perigee` (True for perigee), `jd_tt` and `distance` (km).
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside its range. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import pyrmathsky as sky

a = sky.next_moon_apsis(2451545.0)
print(a.perigee, f"{a.jd_tt:.3f} {a.distance:.1f}")
```

```text
0 2451548.017 406414.1
```

- **Method:** It calls the C library function `rm_sky_next_moon_apsis` and gives its result.

### `next_moon_node`

- **In plain words:** Finds the next time that the Moon crosses the plane of the ecliptic.

- **Call:** `next_moon_node(jd_tt: float) -> MoonNode`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `jd_tt` | `float` | days (TT) | Start of the search, as a TT Julian day. |

- **Result:** Type `MoonNode`. A `MoonNode` with `ascending` (True for an ascending node) and `jd_tt`.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside its range. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import pyrmathsky as sky

n = sky.next_moon_node(2451545.0)
print(n.ascending, f"{n.jd_tt:.3f}")
```

```text
0 2451551.758
```

- **Method:** It calls the C library function `rm_sky_next_moon_node` and gives its result.

### `next_lunar_eclipse`

- **In plain words:** Finds the next lunar eclipse after a date.

- **Call:** `next_lunar_eclipse(jd_tt: float) -> LunarEclipse`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `jd_tt` | `float` | days (TT) | Start of the search, as a TT Julian day. |

- **Result:** Type `LunarEclipse`. A `LunarEclipse` with `kind` (0 penumbral, 1 partial, 2 total), `jd_tt`, `separation`, `umbral_magnitude` and `penumbral_magnitude`.
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside its range. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import pyrmathsky as sky

e = sky.next_lunar_eclipse(2451545.0)
print(e.kind, f"{e.jd_tt:.3f} {e.umbral_magnitude:.4f}")
```

```text
2 2451564.698 1.3352
```

- **Method:** It calls the C library function `rm_sky_next_lunar_eclipse` and gives its result.

### `next_solar_eclipse`

- **In plain words:** Finds the next solar eclipse after a date.

- **Call:** `next_solar_eclipse(jd_tt: float) -> SolarEclipse`
- **Inputs:**

  | Name | Type | Unit | Meaning and limits |
  |---|---|---|---|
  | `jd_tt` | `float` | days (TT) | Start of the search, as a TT Julian day. |

- **Result:** Type `SolarEclipse`. A `SolarEclipse` with `kind` (0 partial, 1 annular, 2 total), `jd_tt` and `axis_distance` (Earth radii).
- **Errors:**

  - `InvalidInputError` (also a `ValueError`). Cause: an input is not finite or is outside its range. Correct it: give inputs inside the limits of the table.
  - `TypeError`. Cause: an argument has the wrong type, for example a `str`. Correct it: pass a number.

- **Example:**

```python
import pyrmathsky as sky

e = sky.next_solar_eclipse(2451545.0)
print(e.kind, f"{e.jd_tt:.3f} {e.axis_distance:.4f}")
```

```text
0 2451580.035 1.2234
```

- **Method:** It calls the C library function `rm_sky_next_solar_eclipse` and gives its result.

### `mean_obliquity_batch`

- **In plain words:** Obliquity in radians for TT Julian days. Fill a whole output column in one call.
- **Call:** `mean_obliquity_batch(jd_tt, out) -> None`
- **Inputs:** One one-dimensional native double buffer per input and a writable double output buffer. All lengths must match. Units and valid input ranges follow [`mean_obliquity`](#mean_obliquity). Empty and strided buffers are supported.
- **Result:** `None`; each valid output has the same bits as the scalar call. The output buffer receives every result.
- **Errors:** A wrong buffer type raises `TypeError`. A length mismatch raises `ValueError` and leaves output unchanged. An invalid element receives NaN; after all rows are written, the first scalar exception is raised with its zero-based `index`.
- **Example:** Compare a table element with its scalar result.

```python
from array import array
import pyrmathsky as sky

column = array("d", [2451545.0])
out = array("d", [0.0])
sky.mean_obliquity_batch(column, out)
print(out[0] == sky.mean_obliquity(column[0]))
```

```text
True
```

- **Method:** Call the scalar function for each row, preserving its arithmetic and error checks. No SIMD kernel is used.

### `greenwich_mean_sidereal_time_batch`

- **In plain words:** Greenwich mean sidereal time in radians for UT1 Julian days. Fill a whole output column in one call.
- **Call:** `greenwich_mean_sidereal_time_batch(jd_ut1, out) -> None`
- **Inputs:** One one-dimensional native double buffer per input and a writable double output buffer. All lengths must match. Units and valid input ranges follow [`greenwich_mean_sidereal_time`](#greenwich_mean_sidereal_time). Empty and strided buffers are supported.
- **Result:** `None`; each valid output has the same bits as the scalar call. The output buffer receives every result.
- **Errors:** A wrong buffer type raises `TypeError`. A length mismatch raises `ValueError` and leaves output unchanged. An invalid element receives NaN; after all rows are written, the first scalar exception is raised with its zero-based `index`.
- **Example:** Compare a table element with its scalar result.

```python
from array import array
import pyrmathsky as sky

column = array("d", [2451545.0])
out = array("d", [0.0])
sky.greenwich_mean_sidereal_time_batch(column, out)
print(out[0] == sky.greenwich_mean_sidereal_time(column[0]))
```

```text
True
```

- **Method:** Call the scalar function for each row, preserving its arithmetic and error checks. No SIMD kernel is used.

### `illuminated_fraction_batch`

- **In plain words:** Illuminated fractions for phase angles in radians. Fill a whole output column in one call.
- **Call:** `illuminated_fraction_batch(phase_angle, out) -> None`
- **Inputs:** One one-dimensional native double buffer per input and a writable double output buffer. All lengths must match. Units and valid input ranges follow [`illuminated_fraction`](#illuminated_fraction). Empty and strided buffers are supported.
- **Result:** `None`; each valid output has the same bits as the scalar call. The output buffer receives every result.
- **Errors:** A wrong buffer type raises `TypeError`. A length mismatch raises `ValueError` and leaves output unchanged. An invalid element receives NaN; after all rows are written, the first scalar exception is raised with its zero-based `index`.
- **Example:** Compare a table element with its scalar result.

```python
from array import array
import pyrmathsky as sky

column = array("d", [1.0])
out = array("d", [0.0])
sky.illuminated_fraction_batch(column, out)
print(out[0] == sky.illuminated_fraction(column[0]))
```

```text
True
```

- **Method:** Call the scalar function for each row, preserving its arithmetic and error checks. No SIMD kernel is used.

### `tt_from_ut1_batch`

- **In plain words:** TT Julian days from UT1 Julian days and delta T in seconds. Fill a whole output column in one call.
- **Call:** `tt_from_ut1_batch(jd_ut1, delta_t, out) -> None`
- **Inputs:** One one-dimensional native double buffer per input and a writable double output buffer. All lengths must match. Units and valid input ranges follow [`tt_from_ut1`](#tt_from_ut1). Empty and strided buffers are supported.
- **Result:** `None`; each valid output has the same bits as the scalar call. The output buffer receives every result.
- **Errors:** A wrong buffer type raises `TypeError`. A length mismatch raises `ValueError` and leaves output unchanged. An invalid element receives NaN; after all rows are written, the first scalar exception is raised with its zero-based `index`.
- **Example:** Compare a table element with its scalar result.

```python
from array import array
import pyrmathsky as sky

column = array("d", [2451545.0])
delta_t = array("d", [64.0])
out = array("d", [0.0])
sky.tt_from_ut1_batch(column, delta_t, out)
print(out[0] == sky.tt_from_ut1(column[0], delta_t[0]))
```

```text
True
```

- **Method:** Call the scalar function for each row, preserving its arithmetic and error checks. No SIMD kernel is used.

### `ut1_from_tt_batch`

- **In plain words:** UT1 Julian days from TT Julian days and delta T in seconds. Fill a whole output column in one call.
- **Call:** `ut1_from_tt_batch(jd_tt, delta_t, out) -> None`
- **Inputs:** One one-dimensional native double buffer per input and a writable double output buffer. All lengths must match. Units and valid input ranges follow [`ut1_from_tt`](#ut1_from_tt). Empty and strided buffers are supported.
- **Result:** `None`; each valid output has the same bits as the scalar call. The output buffer receives every result.
- **Errors:** A wrong buffer type raises `TypeError`. A length mismatch raises `ValueError` and leaves output unchanged. An invalid element receives NaN; after all rows are written, the first scalar exception is raised with its zero-based `index`.
- **Example:** Compare a table element with its scalar result.

```python
from array import array
import pyrmathsky as sky

column = array("d", [2451545.0])
delta_t = array("d", [64.0])
out = array("d", [0.0])
sky.ut1_from_tt_batch(column, delta_t, out)
print(out[0] == sky.ut1_from_tt(column[0], delta_t[0]))
```

```text
True
```

- **Method:** Call the scalar function for each row, preserving its arithmetic and error checks. No SIMD kernel is used.

## Errors

A calculation that fails raises a subclass of `SkyError`:

- `InvalidInputError`: an input is not valid. It is also a `ValueError`.
- `NoValueError`: there is no result. It is also an `ArithmeticError`.
- `NoConvergenceError`: a search does not converge. It is also an `ArithmeticError`.

Each of these errors has these attributes:

- `code`: the number of the error.
- `kind`: the number of the kind of error.
- `kind_name`: the name of the kind of error.
- `position`: the place of the bad input in the argument list.
- `field`: the name of the bad input.
- `reason`: a sentence that tells why the call failed.

You can catch an error by its class, by `SkyError` or by a built-in base class:

```python
import math

import pyrmathsky as sky

try:
    sky.sun_rise_set(2460389.5, 69.2, math.radians(95.0), 0.0)
except sky.SkyError as error:
    print(type(error).__name__, error.kind_name, error.field)
except ValueError:
    print("a bad value")
```

```text
InvalidInputError invalid_input latitude
```

`LibraryNotFoundError` is an `OSError`.
The package raises it when it cannot load its compiled library.
A wrong type, for example a `str`, raises `TypeError`.
The [Python guide](https://github.com/ricemath/ricemath-sky/blob/main/docs/python.md) explains the details of how the package loads its library.

## Number types

The calculations use 64-bit floating-point numbers.
A float argument accepts a `float`, an `int` or another real number, for example `fractions.Fraction`.
The `year` and `month` arguments of `julian_day` need an `int`.
The functions return `float`, `int`, an exact `Fraction`, a small result object or `None`.
An event that does not occur is `None`.

### Words to know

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

Use the same function name for each number type. Real arguments that are all Python
`float` use the usual double precision backend, with the same result bits:

```python
>>> import pyrmathsky as sky
>>> sky.tt_from_ut1(2451545.0, 86400.0)
2451546.0
>>> sky.tt_from_ut1(2451545, 86400)
Fraction(2451546, 1)
>>> from fractions import Fraction
>>> sky.tt_from_ut1(Fraction(2451545), Fraction(43200))
Fraction(4903091, 2)
>>> import numpy as np
>>> sky.tt_from_ut1(np.float32(2451545), np.float32(86400))
2451546.0
```

Integers and `fractions.Fraction` select the ratio form. The two time scale
conversions return an exact `Fraction`; other results are rounded as stated in the
number forms index. Ratio numerators and positive denominators must fit signed
64-bit integers. Rounded forms reject an integer such as `2**53 + 1` when converting
it to double precision would lose bits. With a `float` beside an integer or fraction,
the plain backend is used, and each integer must still be exactly representable.
A zero denominator is refused by `Fraction` before the function is called.
Booleans are refused.

Real arguments that are all `numpy.float32` select the single precision C form.
Numpy is optional: importing this package does not import numpy. Mixed single and
double precision real arguments are refused. Values outside single precision range
become nonfinite and the native input checks reject them. Results use the existing
Python scalar and record classes, with single precision values stored in their
floating fields. Single precision Julian days have much less time resolution.

The following forms have no Python dispatch:

- `constellation_at_f32`, `constellation_at_ratio`, `constellation_at_i64`,
  `constellation_at_b1875_f32`, `constellation_at_b1875_ratio`, and
  `constellation_at_b1875_i64`: the existing boundary list input requires an array,
  and the C binding has no corresponding number form export.
- `equinox_solstice_f32`: its inputs are calendar integers, so no real argument
  can select single precision. Use the plain form.

Callback searches (`rise_transit_set`, `next_apsis_search`, and
`planet_transit_search`) retain the forms in the shared index: there is no scalar
number form for the callback or its returned structure. Functions with `-` in the
index do not gain a form. The Kepler binding already takes its orbit as separate
scalar arguments, so it supports the generated forms without a library allocation.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-sky/blob/main/docs/validation-report.json) covers all 27 functions.
The tests compare 3484 rows of results.
Of these rows, 262 are inputs that must give an error, and 140 are days where an event must not occur.
The reference values come from a calculation with 40 digits (the `mpmath` package).
The largest error, divided by the error that each row allows, is 0.9229, and the limit is 1.
These checks show agreement with the stated models.
No one measured the accuracy against a real ephemeris.
An ephemeris is a table of true positions of the Sun and the Moon.
No one compared the results with an independent astronomy package.
The Sun is correct to about 0.01 degree.
The Moon is correct to about 10 arcseconds.

### Uncertainty

Plain calls do not change. A call with plain numbers returns the same type and the same bits as before, and the package does not read any uncertainty attribute of a plain number.

A number that has `nominal` and `std_dev` attributes (a measured number) can go in any real argument, mixed with plain numbers. The result then has a `nominal` and a `std_dev`. Plain and uncertain calls side by side:

| Plain call | Call with a measured year (`std_dev` 0.1) |
|---|---|
| `delta_t(2000.0)` gives `63.86` | `delta_t(year).nominal` is `63.86` and `delta_t(year).std_dev` is about `0.0334` |

Results of two calls that share one input keep their correlation, so their difference has the standard deviation of the combined derivative.

For warnings, corners, unavailable outputs and correlated inputs, see the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-sky/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Release notes

Newest first. The full list is in the [CHANGELOG.md](https://github.com/ricemath/ricemath-sky/blob/main/CHANGELOG.md) file.

### 0.1.2 (2026-12-14)

- This page explains each function in plain words, with its inputs, result, errors and an example.
- Constellation lookup from rows that you supply: `constellation_at` and `constellation_at_b1875`. The library still has no constellation table.

### 0.1.1 (2026-12-11)

- First release on PyPI.
- All 27 functions of the library, for Python 3.11 and later.
- Type hints for every function, and result classes with named fields.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-sky/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
