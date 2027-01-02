# ricemath sky, for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-sky/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sky/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sky/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sky/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sky/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-sky/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-sky/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sky/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sky/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sky/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sky/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sky/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sky/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sky/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sky/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sky/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sky/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sky/blob/main/vb/README.md)

`ricemath-sky` is a library of astronomy math. You give it a date, a place on Earth, or the position of a star. It gives you back an answer that you can use in your own R code. It can tell you when the Sun rises, how full the Moon is, and where the Sun and Moon are.

The library reads no data file and needs no network. It is a model of the sky, not a perfect copy. The Sun is correct to about 0.01 degree. The Moon is correct to about 10 arcseconds.

The R package is called `ricemathsky`. It calls the C library of `ricemath-sky`. Each R function has the name of the Rust function, with the same units.

## Install

1. Get the source folder of the library.
2. Build the C library. You need Rust for this step:

```sh
cargo build --release -p ricemath-sky-capi
```

3. Install the package. R needs a C compiler for this step:

```sh
R CMD INSTALL r
```

The package looks for the C library in `target/release`. To use another folder, set
`RICEMATH_SKY_LIB_DIR` to that folder before you install.

## Example

```r
library(ricemathsky)

# The Julian day of noon on 1 January 2000.
jd <- julian_day(2000, 1, 1.5)
print(jd)

# The calendar date of that Julian day.
d <- calendar_date(jd)
cat(d$year, d$month, d$day, "\n")

# A month that does not exist gives an error. The session goes on.
e <- tryCatch(julian_day(2024, 13, 1), error = function(e) e)
cat(class(e)[1], e$kind, "\n")
```

The output is:

```text
[1] 2451545
2000 1 1.5
ricemath_sky_error invalid_input
```

## How to read an error

A function that gets input it cannot use stops with an error of class `ricemath_sky_error`.
Use `tryCatch` to catch it. The error has these parts:

- `status`: the number of the C library.
- `kind`: `invalid_input`, `no_value`, `no_convergence`, `null_pointer`, `panic` or `unknown_error`.
- `field`: the name of the input that was rejected, or an empty text.
- `reason`: a short text.

`sky_try("julian_day", 2024, 13, 1)` makes the same call and returns a list with `status`, `values`,
`field` and `reason` in place of an error.

## Units

Angles are in radians. Times are Julian days; the name of an input says the scale (`jd_tt` is
Terrestrial Time, `jd_ut1` is UT1). Delta T is in seconds. Heights are in metres, and distances of
the Moon and the observer are in kilometres. The Sun is in astronomical units. A day with no rise,
transit or set has the matching `has_` value 0 and the time NaN.

## Functions

Each function takes plain numbers and gives a number or a named list.

### `angular_separation`

**In plain words:** Tells you how far apart two points on the sky are, as an angle. You need it to ask if two bodies are close.

**Inputs:**
- `ra1`, `ra2`: right ascensions of the two points, in radians. Any finite number.
- `dec1`, `dec2`: declinations of the two points, in radians. From -pi/2 to pi/2.

**Result:** the angle between the two points, in radians, from 0 to pi.

**It fails when:** an input is not a number, or a declination is outside -pi/2 to pi/2.

### `ecliptic_to_equatorial`

**In plain words:** Changes a place on the sky from ecliptic coordinates to right ascension and declination. You need it when a position comes as a longitude along the Sun's path.

**Inputs:**
- `longitude`: ecliptic longitude, in radians. Any finite number.
- `latitude`: ecliptic latitude, in radians. From -pi/2 to pi/2.
- `obliquity`: tilt of the axis, in radians. From -pi/2 to pi/2. Use `mean_obliquity`.

**Result:** an `Equatorial` with `right_ascension` (0 up to 2 pi) and `declination`, in radians.

**It fails when:** an input is not a number, `latitude` is outside -pi/2 to pi/2, or `obliquity` is outside -pi/2 to pi/2.

### `equatorial_to_horizontal`

**In plain words:** Tells you where in your own sky a body is: its compass direction and its height above the horizon. You need it to point a telescope or to know if a body is up.

**Inputs:**
- `hour_angle`: hour angle of the body, in radians. Any finite number.
- `declination`: declination of the body, in radians. From -pi/2 to pi/2.
- `latitude`: latitude of the observer, in radians. From -pi/2 to pi/2.

**Result:** a `Horizontal` with `azimuth` (0 up to 2 pi, from the north to the east) and `altitude`, in radians.

**It fails when:** an input is not a number, or `declination` or `latitude` is outside -pi/2 to pi/2.

### `greenwich_apparent_sidereal_time`

**In plain words:** Tells you the star time at Greenwich with the wobble of the axis included. Use it when you need the most exact answer.

**Inputs:**
- `jd_ut1`: Julian day in UT1, in days. Within 365250 days of J2000.0.
- `jd_tt`: the same instant in TT, in days. Within 365250 days of J2000.0.

**Result:** the apparent sidereal time at Greenwich, in radians, from 0 up to 2 pi.

**It fails when:** `jd_ut1` or `jd_tt` is not a number, or is more than 365250 days from J2000.0.

### `greenwich_mean_sidereal_time`

**In plain words:** Tells you which part of the sky is on the meridian at Greenwich, in star time. You need it to find the hour angle of a body.

**Inputs:**
- `jd_ut1`: Julian day in UT1, in days. Within 365250 days of J2000.0.

**Result:** the mean sidereal time at Greenwich, in radians, from 0 up to 2 pi.

**It fails when:** `jd_ut1` is not a number, or it is more than 365250 days from J2000.0.

### `mean_obliquity`

**In plain words:** Tells you the tilt of the Earth's axis at a given time. You need it to change between ecliptic and equatorial coordinates.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0.

**Result:** the mean tilt of the axis, in radians. It is about 0.409 radians.

**It fails when:** `jd_tt` is not a number, or it is more than 365250 days from J2000.0.

### `nutation`

**In plain words:** Tells you how much the Earth's axis wobbles at a given time. You need it when you want sky positions that are exact to a few arcseconds.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0.

**Result:** a `Nutation` with `longitude` and `obliquity`, both small angles in radians.

**It fails when:** `jd_tt` is not a number, or it is more than 365250 days from J2000.0.

### `bright_limb_angle`

**In plain words:** Tells you which way the lit edge of the Moon points in the sky. You need it to draw the Moon with the right tilt.

**Inputs:**
- `sun_right_ascension`: right ascension of the Sun, in radians.
- `sun_declination`: declination of the Sun, in radians. From -pi/2 to pi/2.
- `moon_right_ascension`: right ascension of the Moon, in radians.
- `moon_declination`: declination of the Moon, in radians. From -pi/2 to pi/2.

**Result:** the angle of the lit edge, in radians. It is measured from the north point of the Moon to the east.

**It fails when:** an input is not a number, or a declination is outside -pi/2 to pi/2.

### `illuminated_fraction`

**In plain words:** Tells you how much of the Moon's face is lit, from 0 (dark) to 1 (fully lit). You need it to draw the Moon or to say how bright the night is.

**Inputs:**
- `phase_angle`: phase angle, in radians. From 0 to pi.

**Result:** the lit fraction, from 0 to 1.

**It fails when:** `phase_angle` is not a number, or it is outside 0 to pi.

### `phase_angle`

**In plain words:** Tells you the angle Sun-Moon-Earth, seen from the Moon. It is small when the Moon looks full and large when it looks new.

**Inputs:**
- `elongation`: angle between the Sun and the Moon in the sky, in radians. From 0 to pi.
- `sun_distance_km`: distance from the Earth to the Sun, in kilometres. Above 0.
- `moon_distance_km`: distance from the Earth to the Moon, in kilometres. Above 0.

**Result:** the phase angle, in radians, from 0 to pi.

**It fails when:** an input is not a number, `elongation` is outside 0 to pi, or a distance is not above 0.

### `moon_position`

**In plain words:** Tells you where the Moon is on the sky at a given time, and how far away it is. You need it for moonrise, eclipses and tides.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0.

**Result:** a `MoonPosition` with ecliptic `longitude`, `latitude` and `apparent_longitude`, `right_ascension`, `declination`, `parallax` (all in radians) and `distance` (in kilometres). The error is about 10 arcseconds.

**It fails when:** `jd_tt` is not a number, or it is more than 365250 days from J2000.0.

### `moon_rise_set`

**In plain words:** Tells you when the Moon rises, when it is highest and when it sets on a given day at a given place. The Moon can rise late, so a day can have no moonrise.

**Inputs:**
- `jd_ut1_start`: start of the day, as a UT1 Julian day. Within 365250 days of J2000.0.
- `delta_t`: TT minus UT1, in seconds. At most 1000000 in size.
- `latitude`: geodetic latitude, in radians. From -pi/2 to pi/2.
- `longitude`: longitude, in radians. East is positive. At most 2 pi in size.

**Result:** a `DayEvents` with `rise`, `transit` and `set`. A missing event is `None`.

**It fails when:** an input is not a number or is outside its range, or the Moon state is not finite.

### `geocentric_observer`

**In plain words:** Tells you where an observer stands, as seen from the centre of the Earth. The Earth is a little flat, so this takes more than the latitude. You need it before `topocentric_equatorial`.

**Inputs:**
- `latitude`: geodetic latitude, in radians. From -pi/2 to pi/2.
- `height_m`: height above sea level, in metres. From -10000 to 100000.

**Result:** an `ObserverPosition` with `rho_sin` and `rho_cos`. They are lengths in units of the equatorial radius of the Earth.

**It fails when:** an input is not a number, `latitude` is outside -pi/2 to pi/2, or `height_m` is outside -10000 to 100000.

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

### `moon_illumination`

**In plain words:** Tells you how lit the Moon is at a given time. It gives the elongation, the phase angle and the lit fraction in one call.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0.

**Result:** a `MoonIllumination` with `elongation`, `phase_angle` (both in radians) and `illuminated_fraction` (from 0 to 1).

**It fails when:** `jd_tt` is not a number, or it is more than 365250 days from J2000.0.

### `next_moon_quarter`

**In plain words:** Tells you the next new Moon, first quarter, full Moon or last quarter after a given time, and when it happens.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0. The search needs up to ten more days inside that range.

**Result:** a `MoonQuarter` with `quarter` (`New`, `FirstQuarter`, `Full` or `LastQuarter`) and `jd_tt`, the time of the event in TT.

**It fails when:** `jd_tt` is not a number, the search leaves the range, or the search finds no quarter in ten days.

### `refraction_from_apparent`

**In plain words:** Tells you how much the air lifts a body that you see at a given height. Use it to find the true height from the height that you see.

**Inputs:**
- `altitude`: the height that you see above the horizon, in radians. From -2 degrees to pi/2.
- `pressure_hpa`: air pressure, in hectopascals. Zero or more.
- `temperature_c`: air temperature, in degrees Celsius. Above -273.

**Result:** the lift by the air, in radians.

**It fails when:** an input is not a number, `altitude` is outside its range, `pressure_hpa` is below 0, or `temperature_c` is not above -273.

### `refraction_from_true`

**In plain words:** Tells you how much the air lifts a body at a given true height. Use it to find the height that you will see from the true height.

**Inputs:**
- `altitude`: the true height above the horizon, in radians. From -2 degrees to pi/2.
- `pressure_hpa`: air pressure, in hectopascals. Zero or more.
- `temperature_c`: air temperature, in degrees Celsius. Above -273.

**Result:** the lift by the air, in radians.

**It fails when:** an input is not a number, `altitude` is outside its range, `pressure_hpa` is below 0, or `temperature_c` is not above -273.

### `sun_position`

**In plain words:** Tells you where the Sun is on the sky at a given time. You need it for sunrise, shadows and solar panels.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0.

**Result:** a `SunPosition` with `true_longitude`, `apparent_longitude`, `distance` (in astronomical units), `right_ascension` and `declination`. Angles are in radians. The error is about 0.01 degree.

**It fails when:** `jd_tt` is not a number, or it is more than 365250 days from J2000.0.

### `sun_rise_set`

**In plain words:** Tells you when the Sun rises, when it is highest and when it sets on a given day at a given place.

**Inputs:**
- `jd_ut1_start`: start of the day, as a UT1 Julian day. Within 365250 days of J2000.0.
- `delta_t`: TT minus UT1, in seconds. At most 1000000 in size.
- `latitude`: geodetic latitude, in radians. From -pi/2 to pi/2.
- `longitude`: longitude, in radians. East is positive. At most 2 pi in size.

**Result:** a `DayEvents` with `rise`, `transit` and `set` as UT1 Julian days. Near the poles, in polar day or night, `rise` and `set` can be `None`.

**It fails when:** an input is not a number or is outside its range, or the Sun position has no value.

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

### `calendar_date`

**In plain words:** Turns a Julian day number back into a calendar date. You need it to show a result to a person.

**Inputs:**
- `jd`: Julian day, in days. It must give a year from -9999 to 9999.

**Result:** a `CalendarDate` with `year`, `month` and `day`. The day has the fraction of the day.

**It fails when:** `jd` is not a number, or it is outside the years -9999 to 9999.

### `delta_t`

**In plain words:** Tells you how much the Earth's turning differs from a perfect clock in a given year. You need it for the time functions and for sunrise and moonrise.

**Inputs:**
- `year`: year with a fraction (2026.5 is the middle of 2026). From -9999 to 9999.

**Result:** Delta T, in seconds (TT minus UT1).

**It fails when:** `year` is not a number, or it is outside -9999 to 9999.

### `julian_day`

**In plain words:** Turns a calendar date into a Julian day number. You need it when you want to do math with dates. Use it first, before most other functions.

**Inputs:**
- `year`: whole number, from -9999 to 9999. Year 0 is 1 BC.
- `month`: whole number, from 1 to 12.
- `day`: day of the month, with the fraction of the day after the decimal point (0.5 is noon). From 1 up to, but not including, the number of days in the month plus 1.

**Result:** the Julian day, as a number of days. It has the same time scale as the date that you gave.

**It fails when:** the year is outside -9999 to 9999, the month is outside 1 to 12, or the day is not a number or is outside the days of that month.

### `tt_from_ut1`

**In plain words:** Changes a time on the Earth-turning scale (UT1) to the smooth scale (TT). You need it when you have a clock time and a function asks for TT.

**Inputs:**
- `jd_ut1`: Julian day in UT1, in days.
- `delta_t`: TT minus UT1, in seconds. At most 1000000 in size.

**Result:** the Julian day in TT, in days.

**It fails when:** `jd_ut1` is not a number, or `delta_t` is not a number or is larger than 1000000 seconds in size.

### `ut1_from_tt`

**In plain words:** Changes a time on the smooth scale (TT) to the Earth-turning scale (UT1). You need it to go back from an astronomy time to a clock time.

**Inputs:**
- `jd_tt`: Julian day in TT, in days.
- `delta_t`: TT minus UT1, in seconds. At most 1000000 in size.

**Result:** the Julian day in UT1, in days.

**It fails when:** `jd_tt` is not a number, or `delta_t` is not a number or is larger than 1000000 seconds in size.

### `local_solar_eclipse`

**In plain words:** Gives the local circumstances of a solar eclipse at a place: the four contacts, the maximum, the magnitude and the size ratio of Moon to Sun.

**Inputs:**
- `jd_tt`: a TT Julian day near the new Moon.
- `delta_t`: TT minus UT1, in seconds.
- `latitude`: geodetic latitude, in radians.
- `longitude`: longitude, in radians. East is positive.
- `height_m`: height above the ellipsoid, in meters.

**Result:** a named list. `has_eclipse`, `has_second_contact` and `has_third_contact` are 1 or 0. `kind` is 0 partial, 1 annular, 2 total. Times (`maximum_jd_tt`, `first_contact_jd_tt`, ...) are TT Julian days. Altitudes are in radians. `magnitude` and `moon_sun_ratio` have no unit. A field that does not exist for the place is NaN or 0.

**It fails when:** an input is not a number or is outside its range (class `ricemath_sky_error`).

**Example:** `local_solar_eclipse(2460409.26, 69, 0.5721189288037413, -1.6894787159305111, 150)` gives `has_eclipse` 1, `kind` 2 (total), `maximum_jd_tt` 2460409.280858662 and `magnitude` 1.0184148872598855.

### `next_apsis_kepler`

**In plain words:** Finds the next perihelion or aphelion of a body on a two-body orbit.

**Inputs:**
- `jd_tt`: the TT Julian day to search from.
- `apsis`: 0 for perihelion, 1 for aphelion.
- `epoch_jd_tt`: the TT Julian day of the orbit elements.
- `mean_anomaly`: mean anomaly at the epoch, in radians.
- `mean_motion`: radians per day.
- `semi_major_axis`: in AU.
- `eccentricity`: from 0 up to, not including, 1.

**Result:** a list with `jd_tt` (TT Julian day) and `distance` (same unit as `semi_major_axis`).

**It fails when:** an input is not a number or is outside its range (class `ricemath_sky_error`).

**Example:** `next_apsis_kepler(2451601.25, 0, 2451600.25, 0, 2*pi/87.969, 0.387, 0.2056)` gives `jd_tt` 2451688.219 (epoch plus one period) and `distance` 0.3074328.

### `constellation_at` and `constellation_at_b1875`

**In plain words:** Tell which constellation holds a direction, in boundary rows that you give. The package has no boundary table.

**Inputs:** `right_ascension` and `declination` in radians; for `constellation_at` also `jd_tt` (the TT Julian day of the direction, which is precessed to B1875.0); `boundaries`, a data frame or list with the columns `ra_low`, `ra_high`, `dec_low` (radians, B1875.0) and `abbreviation` (three ASCII characters).

**Result:** the abbreviation of the first row that holds the direction, or `NULL` when no row does.

**It fails when:** an input is not a number, a row is not valid, or a label is not three characters (class `ricemath_sky_error`).

**Example:** with one row `list(ra_low = 0, ra_high = 2*pi, dec_low = 0.5, abbreviation = "Aaa")`, `constellation_at_b1875(1, 0.7, rows)` gives `"Aaa"` and `constellation_at_b1875(1, 0.2, rows)` gives `NULL`.

### `rise_transit_set`

**In plain words:** Finds when any body rises, crosses the meridian and sets in one day at one place. You need it for a body that the library has no ready function for. You give the body as a small function.

**Inputs:**
- `jd_ut1_start`, `delta_t`, `latitude`, `longitude`: the UT1 Julian day at the start of the day, TT minus UT1 in seconds, and the place in radians (east is positive).
- `body`: an R function. `body(jd_tt)` gives `c(right_ascension, declination, standard_altitude)` in radians.

**Result:** a named list: `rise`, `transit`, `set` (UT1 Julian days) and `has_rise`, `has_transit`, `has_set` (1 or 0). An event that does not happen has flag 0 and time NaN.

**It fails when:** an input is not a number or is outside its range, or `body` raises an R error or gives a result that is not three numbers (class `ricemath_sky_error`; R does not crash).

**Example:** `rise_transit_set(2460000.5, 69, 0.5, 0, function(jd) c(1, 0.2, -0.0145))` gives all three flags 1.

### `next_apsis_search`

**In plain words:** Finds the next perihelion or aphelion from a distance function that you give.

**Inputs:** `jd_tt` (TT Julian day to search from), `apsis` (0 perihelion, 1 aphelion), `step_days` (search step, days), `distance` (an R function: `distance(jd_tt)` gives one number).

**Result:** a list with `jd_tt` and `distance` (unit of your function).

**It fails when:** an input is not a number or is outside its range, or `distance` fails or gives more than one number (class `ricemath_sky_error`).

**Example:** for a two-body orbit with `a` 1.5, `e` 0.3 and mean motion 0.01, `next_apsis_search` agrees with `next_apsis_kepler` to 1e-3 day (test `r/tests/testthat/test-search.R`).

### `planet_transit_search`

**In plain words:** Finds a transit of Mercury or Venus over the Sun from two position functions that you give.

**Inputs:** `jd_tt_start`, `jd_tt_end` (a window of at most 30 days), `sun_radius_km`, `planet_radius_km`, `sun` and `planet` (R functions: `f(jd_tt)` gives `c(right_ascension, declination, distance_au)`).

**Result:** a list: `has_transit`, `has_interior` (1 or 0), `exterior_ingress`, `interior_ingress`, `greatest`, `interior_egress`, `exterior_egress` (TT Julian days) and `min_separation` (radians).

**It fails when:** an input is not a number or is outside its range, or a callback fails (class `ricemath_sky_error`).

**Example:** `planet_transit_search(2451545, 2451546, 700000, 6000, function(jd) c(1, 0, 1), function(jd) c(1 + 0.02*(jd - 2451545.5), 0, 0.3))` gives `has_transit` 1 and `greatest` within 1e-4 day of 2451545.5.

## Batch calls

`mean_obliquity_batch(jd_tt)`, `greenwich_mean_sidereal_time_batch(jd_ut1)`,
`illuminated_fraction_batch(phase_angle)`, `tt_from_ut1_batch(jd_ut1, delta_t)` and
`ut1_from_tt_batch(jd_tt, delta_t)` take numeric vectors and make one call of the C batch
function. Each returns `list(values, error)`. `values` has the length of the input. An element
with an invalid input is `NaN` and the other elements are still computed. `error` is `NULL`
when all elements are valid, else the `ricemath_sky_error` of the first invalid element; its
`index` field is the position of that element, counted from 1. The two time conversions need
vectors of equal length. An empty vector gives an empty result.

## Uncertainty

Plain calls do not change. A call with plain numbers returns the same numbers, with the same bits, as before, and `Imports` has no new entry.

A value of S3 class `uncertain` can go in any real argument, mixed with plain numbers. The package uses only the class name, the `nominal()` and `std_dev()` accessors you define, an optional `covariance()` accessor, and your operators. A result field is `NA` when it is not available, and the `unavailable` element of the result names the reason. A `near_limit` warning (class `near_limit`, with the input name) tells you that an input is near a limit. Plain and uncertain calls side by side:

| Plain call | Call with an uncertain year (`std_dev` 0.1) |
|---|---|
| `delta_t(2000)` gives `63.86` | `nominal(delta_t(year))` is `63.86` and `std_dev(delta_t(year))` is about `0.0334` |

## Release notes

- First R release: the package `ricemathsky` with the functions of this page.

## Source

The source folder is [r/](https://github.com/ricemath/ricemath-sky/tree/main/r).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Calendar-day Sun times

`sun_times(year, month, day, utc_offset_hours, latitude_deg, longitude_deg)`
returns sunrise, solar noon, sunset and civil, nautical and astronomical dawn
and dusk for one local calendar day. The UTC offset includes summer time and
must be in [-14, 14] hours. Latitude is in [-90, 90] degrees north; longitude
is in [-180, 180] degrees east. The date must exist and be within the model
range (years 1000 to 3000). UTC approximates UT1; the horizon is flat with
normal refraction.

Event fields are local clock hours from 0 to 24. Each has a matching `has_`
flag; an absent event has flag 0 and value NaN. `day_length` is in hours,
`delta_t` in seconds, and `kind` is 0 for a normal day, 1 for polar day or 2
for polar night. Invalid dates and non-finite or out-of-range inputs report
an input error. Other model errors propagate.
