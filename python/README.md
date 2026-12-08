# pyrmathsky

`pyrmathsky` calculates Sun and Moon positions, rise, transit and set, twilight and Moon phases.
It also converts time scales and coordinate frames.
It is for Python users in engineering and science.
It uses short solar and truncated lunar series, IAU 1980 obliquity and IAU 1982 sidereal time.

## Install

```sh
pip install pyrmathsky
```

`pyrmathsky` needs CPython 3.11 or later.
The wheels are for these platforms:

- Linux x86_64 and aarch64
- macOS x86_64 and arm64
- Windows x86_64 (AMD64)

A wheel has no runtime dependency.
You do not need a Rust toolchain to use it.
For more, read the [install guide](https://github.com/ricemath/ricemath-sky/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-sky/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-sky/blob/main/docs/python-notes.md).

## Example

This example calculates sunrise, solar noon and sunset at Greenwich.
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

The example prints this text:

```text
sunrise 6.03 h UT1
noon 12.12 h UT1
sunset 18.23 h UT1
```

## What you can calculate

Angles are in radians, and times are Julian days in TT or UT1.
The [Python guide](https://github.com/ricemath/ricemath-sky/blob/main/docs/python.md) gives all units and result types.

Dates and time scales:

- `julian_day`: Gregorian date to Julian day
- `calendar_date`: Julian day to Gregorian date
- `delta_t`: estimate of TT minus UT1, in seconds
- `tt_from_ut1`: UT1 to TT
- `ut1_from_tt`: TT to UT1

Frames and sidereal time:

- `mean_obliquity`: mean obliquity of the ecliptic
- `nutation`: nutation in longitude and obliquity
- `ecliptic_to_equatorial`: ecliptic to equatorial coordinates
- `equatorial_to_horizontal`: azimuth and altitude
- `greenwich_mean_sidereal_time`: mean sidereal time
- `greenwich_apparent_sidereal_time`: apparent sidereal time
- `angular_separation`: angle between two directions

Positions and observer corrections:

- `sun_position`: Sun coordinates and distance in au
- `moon_position`: Moon coordinates and distance in km
- `geocentric_observer`: observer position on the Earth
- `topocentric_equatorial`: coordinates as the observer sees them
- `refraction_from_apparent`: refraction from apparent altitude
- `refraction_from_true`: refraction from true altitude

Moon light and phases:

- `phase_angle`: Moon phase angle
- `illuminated_fraction`: lit part of the disc
- `bright_limb_angle`: direction of the bright limb
- `moon_illumination`: elongation, phase angle and lit fraction
- `next_moon_quarter`: next principal phase

Rise, transit, set and twilight:

- `sun_rise_set`: sunrise, solar noon and sunset
- `moon_rise_set`: moonrise, transit and moonset
- `twilight`: civil, nautical or astronomical twilight
- `rise_transit_set`: events for a body that you supply

An event that does not occur is `None`.
The event functions sample each hour, so they can miss two crossings within one hour.

## Errors and number types

A calculation that fails raises a subclass of `SkyError`:

- `InvalidInputError`: an input is not valid. It is also a `ValueError`.
- `NoValueError`: there is no result. It is also an `ArithmeticError`.
- `NoConvergenceError`: a search does not converge. It is also an `ArithmeticError`.

Each of these errors has the fields `code`, `kind`, `kind_name`, `position`, `field` and `reason`.
`LibraryNotFoundError` is an `OSError`.
The package raises it when it cannot load its C library.

The calculations use 64-bit floating-point numbers.
A float argument accepts a `float`, an `int` or another real number, for example `fractions.Fraction`.
The `year` and `month` arguments of `julian_day` need an `int`.
A wrong type, for example a `str`, raises `TypeError`.
The `ctypes` fallback layer raises `ctypes.ArgumentError` for a wrong type.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-sky/blob/main/docs/validation-report.json) covers all 27 functions.
It has 3484 fixture rows, with 262 error rows and 140 absent-event rows.
The reference values come from mpmath at 40 digits.
The largest absolute error divided by its row tolerance is 0.9229, and the limit is 1.
These checks show agreement with the stated models.
No one measured the accuracy against a real ephemeris.
No one compared the results with an independent astronomy package.

## Rust core

The package calls the Rust crate [`ricemath-sky`](https://crates.io/crates/ricemath-sky).
A wheel holds a compiled `pyo3` module.
It also holds a `ctypes` fallback layer, with the C library in `pyrmathsky/_lib/`.
`pyrmathsky.BACKEND` is `"pyo3"` or `"ctypes"`.

## Licence

`MIT OR Apache-2.0`.
The [source code](https://github.com/ricemath/ricemath-sky) is on GitHub.
