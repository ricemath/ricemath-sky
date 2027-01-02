# Math::RiceMath::Sky, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-sky/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sky/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sky/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sky/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sky/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-sky/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-sky/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sky/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sky/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sky/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sky/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sky/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sky/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sky/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sky/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sky/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sky/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sky/blob/main/vb/README.md)

`ricemath-sky` is a library of astronomy math. A library is a set of ready-made functions that a program can call. You give it a date, a place on Earth, or the position of a star. It gives you back an answer that you can use in your own program.

The library answers everyday questions about the sky. When does the Sun rise at my house? When does it get dark? Is the Moon full tonight? How high is the Moon above the horizon right now?

Weather apps, garden planners, photo planners, boat and hiking tools, and school projects use questions like these. The library reads no data file and needs no network. It is small, and it gives the same answer on every computer.

Example: you want to know when the Sun sets in Denver on a given day. You call `sun_rise_set` with the day, the latitude and the longitude of Denver. It gives you the time of sunrise, solar noon and sunset.

The library is a model, not a perfect copy of the sky. The Sun is correct to about 0.01 degree. The Moon is correct to about 10 arcseconds. That is good enough for planning, for display and for teaching.

`Math::RiceMath::Sky` is the Perl module of the library. It has 51 functions: the 27 functions in the text above and 24 more.

## Install

Install the C library before you install the Perl module. Download a prebuilt library from the
[release page](https://github.com/ricemath/ricemath-sky/releases). Set `RICEMATH_SKY_LIB` to its
absolute path, or install the library in a system library path.

Install the Perl module from CPAN:

```sh
cpanm Math::RiceMath::Sky
```

See the [CPAN module page](https://metacpan.org/pod/Math::RiceMath::Sky) for release details.

You can also build the module from a checkout. You need:

- Perl 5.020 or later.
- The Perl module `FFI::Platypus` 2.00 or later. It lets Perl call a shared library. Install it with your package manager or with `cpanm FFI::Platypus`.
- A Rust toolchain, to build the shared library.
- Linux or macOS. There is no default Windows library.

From the root of the checkout, build the shared library. Then run a program:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-sky-capi
perl -Iperl/lib perl/examples/example.pl
```

The first call loads `target/release/libricemath_sky_capi.so` (Linux) or `target/release/libricemath_sky_capi.dylib` (macOS). To use another library file, set its absolute path:

```sh
RICEMATH_SKY_LIB=/absolute/path/libricemath_sky_capi.so perl -Iperl/lib perl/examples/example.pl
```

A wrong path throws `Math::RiceMath::Sky::Error::LibraryNotFound`. The option `-Iperl/lib` selects the module in the checkout.

The import line names the functions that you use. Nothing is imported without a name:

```perl
use Math::RiceMath::Sky qw(julian_day sun_position);
```

The version is in `$Math::RiceMath::Sky::VERSION`.

## Quick start

This program gets results from five functions. Then it makes an error on purpose and catches it. Its output is under the program (delta T is 69 seconds).

Run `perl -Iperl/lib perl/examples/example.pl` from the repository root (delta T: 69 seconds).
The source block matches the script byte for byte; output uses fixed decimal precision:

```perl
package main;

use strict;
use warnings;
use Carp                qw(croak);
use Math::RiceMath::Sky qw(julian_day mean_obliquity sun_position moon_illumination sun_rise_set);

my $jd = julian_day( 2024, 3, 20.0 );
printf "UT1 start: %.1f\n",                      $jd;
printf "Mean obliquity at TT start: %.6f rad\n", mean_obliquity( $jd + 69.0 / 86400 );
my $sun = sun_position( $jd + 69.0 / 86400 );
printf "Sun distance: %.6f au\n", $sun->{distance};
my $moon = moon_illumination( $jd + 69.0 / 86400 );
printf "Moon illuminated fraction: %.6f\n", $moon->{illuminated_fraction};
my $events = sun_rise_set( $jd, 69.0, 0.9, 0.0 );

if ( $events->{has_rise} ) {
    printf "Sunrise: %.6f UT1 JD\n", $events->{rise};
}
else {
    print "Sunrise: absent\n";
}

my $ok = eval { julian_day( 2024, 13, 1 ); 1 };
if ( !$ok ) {
    my $error = $@;
    if ( ref $error && $error->isa('Math::RiceMath::Sky::Error::InvalidInput') ) {
        printf "Caught %s: %s at argument %d\n", $error->kind_name, $error->field, $error->position;
    }
    else {
        croak $error;
    }
}

1;
```

<!-- expected output of perl/examples/example.pl -->

```text
UT1 start: 2460389.5
Mean obliquity at TT start: 0.409038 rad
Sun distance: 0.995848 au
Moon illuminated fraction: 0.767678
Sunrise: 2460389.751237 UT1 JD
Caught invalid_input: month at argument 1
```

This short program shows only the error. Month 13 does not exist, so `julian_day` throws:

```perl
use Math::RiceMath::Sky qw(julian_day);
my $ok = eval { julian_day( 2024, 13, 1 ); 1 };
my $error = $@;
print ref($error), "\n";
printf "%s: argument %d\n", $error->field, $error->position;
```

```text
Math::RiceMath::Sky::Error::InvalidInput
month: argument 1
```

## Functions

Arguments are positional. Each call needs the exact number of arguments. Results are numbers or hash references (a hash reference is a set of named values). The table is the index of all 50 functions. A name with a link has its own section below. The 23 other functions have a row in this table and in the result table.

Angles are in radians. Longitude is positive east. Right ascension, azimuth (from the north to the east) and sidereal time are in `[0, 2*pi)`. `jd_tt` and `jd_ut1` are TT and UT1 Julian days, not UTC. `delta_t` is TT minus UT1, in seconds. Dates are in the proleptic Gregorian calendar, with a year 0. Give only finite numbers inside the limits of each function.

| Function | Arguments in order | Result |
|---|---|---|
| [`julian_day`](#julian_day) | year, month, fractional day | Julian day |
| [`calendar_date`](#calendar_date) | jd | CalendarDate |
| [`delta_t`](#delta_t) | decimal year | seconds |
| [`tt_from_ut1`](#tt_from_ut1) | jd_ut1, delta_t | TT Julian day |
| [`ut1_from_tt`](#ut1_from_tt) | jd_tt, delta_t | UT1 Julian day |
| `day_of_week` | jd | integer, Sunday = 0 through Saturday = 6 |
| `day_of_year` | year, month, integer day | integer, 1 through 366 |
| `gregorian_easter` | year (1583–9999) | MonthDay |
| `jd_from_unix` | seconds (Unix, excluding leap seconds) | Julian day |
| `unix_from_jd` | jd | Unix seconds |
| [`mean_obliquity`](#mean_obliquity) | jd_tt | radians |
| [`nutation`](#nutation) | jd_tt | Nutation |
| [`ecliptic_to_equatorial`](#ecliptic_to_equatorial) | longitude, latitude, obliquity | Equatorial |
| `equatorial_to_ecliptic` | right_ascension, declination, obliquity | Ecliptic |
| [`equatorial_to_horizontal`](#equatorial_to_horizontal) | hour_angle, declination, latitude | Horizontal |
| `horizontal_to_equatorial` | azimuth, altitude, latitude | HourAngleDeclination |
| `parallactic_angle` | hour_angle, declination, latitude | radians |
| [`greenwich_mean_sidereal_time`](#greenwich_mean_sidereal_time) | jd_ut1 | radians |
| [`greenwich_apparent_sidereal_time`](#greenwich_apparent_sidereal_time) | jd_ut1, jd_tt | radians |
| [`angular_separation`](#angular_separation) | ra1, dec1, ra2, dec2 | radians |
| `precess_equatorial` | right_ascension, declination, jd_tt_from, jd_tt_to | Equatorial |
| `equatorial_to_galactic` | right_ascension, declination | Galactic |
| `galactic_to_equatorial` | longitude, latitude | Equatorial |
| [`sun_position`](#sun_position) | jd_tt | SunPosition |
| `equation_of_time` | jd_tt | radians, apparent minus mean solar time |
| `sun_hour_angle` | jd_ut1, delta_t, longitude | radians, westward in [0, 2*pi) |
| `sun_horizontal` | jd_ut1, delta_t, latitude, longitude | Horizontal, no refraction |
| [`moon_position`](#moon_position) | jd_tt | MoonPosition |
| `moon_topocentric` | jd_ut1, delta_t, latitude, longitude, height_m | Equatorial |
| `moon_horizontal` | jd_ut1, delta_t, latitude, longitude, height_m | Horizontal, no refraction |
| [`geocentric_observer`](#geocentric_observer) | latitude, height_m | Observer |
| [`topocentric_equatorial`](#topocentric_equatorial) | right_ascension, declination, distance_km, latitude, height_m, local_sidereal_time | Equatorial |
| [`refraction_from_apparent`](#refraction_from_apparent) | altitude, pressure_hpa, temperature_c | radians, subtract from apparent altitude |
| [`refraction_from_true`](#refraction_from_true) | altitude, pressure_hpa, temperature_c | radians, add to true altitude |
| [`phase_angle`](#phase_angle) | elongation, sun_distance_km, moon_distance_km | radians |
| [`illuminated_fraction`](#illuminated_fraction) | phase_angle | fraction, 0 through 1 |
| [`bright_limb_angle`](#bright_limb_angle) | sun_right_ascension, sun_declination, moon_right_ascension, moon_declination | radians |
| [`rise_transit_set`](#rise_transit_set) | jd_ut1_start, delta_t, latitude, longitude, body | DayEvents |
| [`sun_rise_set`](#sun_rise_set) | jd_ut1_start, delta_t, latitude, longitude | DayEvents |
| [`moon_rise_set`](#moon_rise_set) | jd_ut1_start, delta_t, latitude, longitude | DayEvents |
| [`twilight`](#twilight) | jd_ut1_start, delta_t, latitude, longitude, kind | DayEvents |
| [`moon_illumination`](#moon_illumination) | jd_tt | MoonIllumination |
| [`next_moon_quarter`](#next_moon_quarter) | jd_tt | MoonQuarter |
| `next_moon_apsis` | jd_tt | MoonApsis |
| `next_moon_node` | jd_tt | MoonNode |
| `lunar_shadow_radii` | jd_tt | ShadowRadii |
| `next_lunar_eclipse` | jd_tt | LunarEclipse |
| `next_solar_eclipse` | jd_tt | SolarEclipse |
| `next_solar_longitude` | jd_tt, longitude | TT Julian day |
| `equinox_solstice` | year, k (0 March, 1 June, 2 September, 3 December) | TT Julian day |

The result names in the table are hashes. They are not Perl classes:

| Result | Hash keys and units |
|---|---|
| CalendarDate | `year`, `month`, `day` (fractional day of month) |
| MonthDay | `month`, `day` (integers) |
| Nutation | `longitude`, `obliquity` (rad) |
| Equatorial | `right_ascension`, `declination` (rad) |
| Ecliptic, Galactic | `longitude`, `latitude` (rad) |
| Horizontal | `azimuth`, `altitude` (rad) |
| HourAngleDeclination | `hour_angle`, `declination` (rad) |
| Observer | `rho_sin`, `rho_cos` (Earth equatorial radii) |
| SunPosition | `true_longitude`, `apparent_longitude`, `right_ascension`, `declination` (rad), `distance` (au) |
| MoonPosition | `longitude`, `latitude`, `parallax`, `apparent_longitude`, `right_ascension`, `declination` (rad), `distance` (km) |
| DayEvents | `rise`, `transit`, `set` (UT1 days), `has_rise`, `has_transit`, `has_set` (0/1 flags) |
| MoonIllumination | `elongation`, `phase_angle` (rad), `illuminated_fraction` (dimensionless) |
| MoonQuarter | `quarter` (0 new, 1 first quarter, 2 full, 3 last quarter), `jd_tt` (TT days) |
| MoonApsis | `perigee` (0/1 flag), `jd_tt` (TT days), `distance` (km) |
| MoonNode | `ascending` (0/1 flag), `jd_tt` (TT days) |
| ShadowRadii | `umbra`, `penumbra` (rad) |
| LunarEclipse | `kind` (0 penumbral, 1 partial, 2 total), `jd_tt` (TT days), `separation` (rad), `umbral_magnitude`, `penumbral_magnitude` (lunar diameters) |
| SolarEclipse | `kind` (0 partial, 1 annular, 2 total), `jd_tt` (TT days), `axis_distance` (Earth equatorial radii) |

`height_m` is ellipsoid height in metres; distances named `*_km` are kilometres,
pressure is hPa and temperature is degrees Celsius. Twilight `kind` is an
integer: 0 civil (-6 degrees), 1 nautical (-12), 2 astronomical (-18).

Check DayEvents flags before using their times: absent events, including polar day/night,
succeed with flag 0 and NaN time. Searches sample hourly over one UT1 day and may miss two
crossings within one hour. Supply measured delta T when available; `delta_t` is a fixed estimate.

The `rise_transit_set` body callback receives a TT Julian day and returns
`(right_ascension, declination, standard_altitude)` in radians. Malformed lists fail the search;
callback exceptions are rethrown unchanged after C returns. No callback or error state is retained.

### `angular_separation`

- **In plain words:** Tells you how far apart two points on the sky are, as an angle. You need it to ask if two bodies are close.

- **Call:** `angular_separation( $ra1, $dec1, $ra2, $dec2 )`, after `use Math::RiceMath::Sky qw(angular_separation);`. Arguments are in this order: ra1, dec1, ra2, dec2.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra1` | number | rad | right ascensions of the two points, in radians. | Any finite number. |
| `ra2` | number | rad | right ascensions of the two points, in radians. | Any finite number. |
| `dec1` | number | rad | declinations of the two points, in radians. | From -pi/2 to pi/2. |
| `dec2` | number | rad | declinations of the two points, in radians. | From -pi/2 to pi/2. |

- **Result:** a number: the angle between the two points, in radians, from 0 to pi.
- **Errors:** `Math::RiceMath::Sky::Error::InvalidInput` when an input is not a number, or a declination is outside -pi/2 to pi/2. To correct it, give the input a value inside its limits. A wrong number of arguments throws an ordinary Perl exception.
- **Example:**

```perl
use Math::RiceMath::Sky qw(angular_separation);
printf "%.6f rad\n", angular_separation( 1.0, 0.2, 1.1, 0.3 );
```

```text
0.139205 rad
```

- **Method:** It uses a formula of spherical trigonometry that stays exact for very small angles.

### `ecliptic_to_equatorial`

- **In plain words:** Changes a place on the sky from ecliptic coordinates to right ascension and declination. You need it when a position comes as a longitude along the Sun's path.

- **Call:** `ecliptic_to_equatorial( $longitude, $latitude, $obliquity )`, after `use Math::RiceMath::Sky qw(ecliptic_to_equatorial);`. Arguments are in this order: longitude, latitude, obliquity.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `longitude` | number | rad | ecliptic longitude, in radians. | Any finite number. |
| `latitude` | number | rad | ecliptic latitude, in radians. | From -pi/2 to pi/2. |
| `obliquity` | number | rad | tilt of the axis, in radians. | From -pi/2 to pi/2. Use `mean_obliquity`. |

- **Result:** a hash reference with `right_ascension` (0 up to 2 pi) and `declination`, in radians.
- **Errors:** `Math::RiceMath::Sky::Error::InvalidInput` when an input is not a number, `latitude` is outside -pi/2 to pi/2, or `obliquity` is outside -pi/2 to pi/2. To correct it, give the input a value inside its limits. A wrong number of arguments throws an ordinary Perl exception.
- **Example:**

```perl
use Math::RiceMath::Sky qw(ecliptic_to_equatorial);
my $e = ecliptic_to_equatorial( 1.0, 0.1, 0.409 );
printf "%.6f %.6f rad\n", @{$e}{qw(right_ascension declination)};
```

```text
0.935050 0.438491 rad
```

- **Method:** It turns the coordinates about the axis by the angle of the tilt.

### `equatorial_to_horizontal`

- **In plain words:** Tells you where in your own sky a body is: its compass direction and its height above the horizon. You need it to point a telescope or to know if a body is up.

- **Call:** `equatorial_to_horizontal( $hour_angle, $declination, $latitude )`, after `use Math::RiceMath::Sky qw(equatorial_to_horizontal);`. Arguments are in this order: hour_angle, declination, latitude.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hour_angle` | number | rad | hour angle of the body, in radians. | Any finite number. |
| `declination` | number | rad | declination of the body, in radians. | From -pi/2 to pi/2. |
| `latitude` | number | rad | latitude of the observer, in radians. | From -pi/2 to pi/2. |

- **Result:** a hash reference with `azimuth` (0 up to 2 pi, from the north to the east) and `altitude`, in radians.
- **Errors:** `Math::RiceMath::Sky::Error::InvalidInput` when an input is not a number, or `declination` or `latitude` is outside -pi/2 to pi/2. To correct it, give the input a value inside its limits. A wrong number of arguments throws an ordinary Perl exception.
- **Example:**

```perl
use Math::RiceMath::Sky qw(equatorial_to_horizontal);
my $h = equatorial_to_horizontal( 0.5, 0.2, 0.9 );
printf "%.6f %.6f rad\n", @{$h}{qw(azimuth altitude)};
```

```text
3.848370 0.761853 rad
```

- **Method:** It turns the equatorial coordinates into the local frame of the observer with spherical trigonometry.

### `greenwich_apparent_sidereal_time`

- **In plain words:** Tells you the star time at Greenwich with the wobble of the axis included. Use it when you need the most exact answer.

- **Call:** `greenwich_apparent_sidereal_time( $jd_ut1, $jd_tt )`, after `use Math::RiceMath::Sky qw(greenwich_apparent_sidereal_time);`. Arguments are in this order: jd_ut1, jd_tt.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_ut1` | number | days | Julian day in UT1, in days. | Within 365250 days of J2000.0. |
| `jd_tt` | number | days | the same instant in TT, in days. | Within 365250 days of J2000.0. |

- **Result:** a number: the apparent sidereal time at Greenwich, in radians, from 0 up to 2 pi.
- **Errors:** `Math::RiceMath::Sky::Error::InvalidInput` when `jd_ut1` or `jd_tt` is not a number, or is more than 365250 days from J2000.0. To correct it, give the input a value inside its limits. A wrong number of arguments throws an ordinary Perl exception.
- **Example:**

```perl
use Math::RiceMath::Sky qw(greenwich_apparent_sidereal_time);
printf "%.6f rad\n", greenwich_apparent_sidereal_time( 2460389.5, 2460389.5 + 69.0 / 86400 );
```

```text
3.106993 rad
```

- **Method:** It adds the effect of the nutation to the mean sidereal time.

### `greenwich_mean_sidereal_time`

- **In plain words:** Tells you which part of the sky is on the meridian at Greenwich, in star time. You need it to find the hour angle of a body.

- **Call:** `greenwich_mean_sidereal_time( $jd_ut1 )`, after `use Math::RiceMath::Sky qw(greenwich_mean_sidereal_time);`. Arguments are in this order: jd_ut1.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_ut1` | number | days | Julian day in UT1, in days. | Within 365250 days of J2000.0. |

- **Result:** a number: the mean sidereal time at Greenwich, in radians, from 0 up to 2 pi.
- **Errors:** `Math::RiceMath::Sky::Error::InvalidInput` when `jd_ut1` is not a number, or it is more than 365250 days from J2000.0. To correct it, give the input a value inside its limits. A wrong number of arguments throws an ordinary Perl exception.
- **Example:**

```perl
use Math::RiceMath::Sky qw(greenwich_mean_sidereal_time);
printf "%.6f rad\n", greenwich_mean_sidereal_time(2460389.5);
```

```text
3.107014 rad
```

- **Method:** It evaluates a polynomial in time that gives the angle of the Earth.

### `mean_obliquity`

- **In plain words:** Tells you the tilt of the Earth's axis at a given time. You need it to change between ecliptic and equatorial coordinates.

- **Call:** `mean_obliquity( $jd_tt )`, after `use Math::RiceMath::Sky qw(mean_obliquity);`. Arguments are in this order: jd_tt.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | number | days | Julian day in TT, in days. | Within 365250 days of J2000.0. |

- **Result:** a number: the mean tilt of the axis, in radians. It is about 0.409 radians.
- **Errors:** `Math::RiceMath::Sky::Error::InvalidInput` when `jd_tt` is not a number, or it is more than 365250 days from J2000.0. To correct it, give the input a value inside its limits. A wrong number of arguments throws an ordinary Perl exception.
- **Example:**

```perl
use Math::RiceMath::Sky qw(mean_obliquity);
printf "%.6f rad\n", mean_obliquity(2460389.5);
```

```text
0.409038 rad
```

- **Method:** It evaluates a polynomial in time that gives the slow change of the tilt.

### `nutation`

- **In plain words:** Tells you how much the Earth's axis wobbles at a given time. You need it when you want sky positions that are exact to a few arcseconds.

- **Call:** `nutation( $jd_tt )`, after `use Math::RiceMath::Sky qw(nutation);`. Arguments are in this order: jd_tt.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | number | days | Julian day in TT, in days. | Within 365250 days of J2000.0. |

- **Result:** a hash reference with `longitude` and `obliquity`, both small angles in radians.
- **Errors:** `Math::RiceMath::Sky::Error::InvalidInput` when `jd_tt` is not a number, or it is more than 365250 days from J2000.0. To correct it, give the input a value inside its limits. A wrong number of arguments throws an ordinary Perl exception.
- **Example:**

```perl
use Math::RiceMath::Sky qw(nutation);
my $n = nutation(2460389.5);
printf "%.8f %.8f rad\n", @{$n}{qw(longitude obliquity)};
```

```text
-0.00002205 0.00004483 rad
```

- **Method:** It adds the terms of a short series of the wobble.

### `bright_limb_angle`

- **In plain words:** Tells you which way the lit edge of the Moon points in the sky. You need it to draw the Moon with the right tilt.

- **Call:** `bright_limb_angle( $sun_right_ascension, $sun_declination, $moon_right_ascension, $moon_declination )`, after `use Math::RiceMath::Sky qw(bright_limb_angle);`. Arguments are in this order: sun_right_ascension, sun_declination, moon_right_ascension, moon_declination.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sun_right_ascension` | number | rad | right ascension of the Sun, in radians. | none |
| `sun_declination` | number | rad | declination of the Sun, in radians. | From -pi/2 to pi/2. |
| `moon_right_ascension` | number | rad | right ascension of the Moon, in radians. | none |
| `moon_declination` | number | rad | declination of the Moon, in radians. | From -pi/2 to pi/2. |

- **Result:** a number: the angle of the lit edge, in radians. It is measured from the north point of the Moon to the east.
- **Errors:** `Math::RiceMath::Sky::Error::InvalidInput` when an input is not a number, or a declination is outside -pi/2 to pi/2. To correct it, give the input a value inside its limits. A wrong number of arguments throws an ordinary Perl exception.
- **Example:**

```perl
use Math::RiceMath::Sky qw(bright_limb_angle);
printf "%.6f rad\n", bright_limb_angle( 1.0, 0.2, 1.5, 0.1 );
```

```text
4.946006 rad
```

- **Method:** It uses a formula of spherical trigonometry on the positions of the Sun and the Moon.

### `illuminated_fraction`

- **In plain words:** Tells you how much of the Moon's face is lit, from 0 (dark) to 1 (fully lit). You need it to draw the Moon or to say how bright the night is.

- **Call:** `illuminated_fraction( $phase_angle )`, after `use Math::RiceMath::Sky qw(illuminated_fraction);`. Arguments are in this order: phase_angle.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `phase_angle` | number | rad | phase angle, in radians. | From 0 to pi. |

- **Result:** a number: the lit fraction, from 0 to 1.
- **Errors:** `Math::RiceMath::Sky::Error::InvalidInput` when `phase_angle` is not a number, or it is outside 0 to pi. To correct it, give the input a value inside its limits. A wrong number of arguments throws an ordinary Perl exception.
- **Example:**

```perl
use Math::RiceMath::Sky qw(illuminated_fraction);
printf "%.6f\n", illuminated_fraction(1.0);
```

```text
0.770151
```

- **Method:** It evaluates (1 + cos of the phase angle) divided by 2.

### `phase_angle`

- **In plain words:** Tells you the angle Sun-Moon-Earth, seen from the Moon. It is small when the Moon looks full and large when it looks new.

- **Call:** `phase_angle( $elongation, $sun_distance_km, $moon_distance_km )`, after `use Math::RiceMath::Sky qw(phase_angle);`. Arguments are in this order: elongation, sun_distance_km, moon_distance_km.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elongation` | number | rad | angle between the Sun and the Moon in the sky, in radians. | From 0 to pi. |
| `sun_distance_km` | number | km | distance from the Earth to the Sun, in kilometres. | Above 0. |
| `moon_distance_km` | number | km | distance from the Earth to the Moon, in kilometres. | Above 0. |

- **Result:** a number: the phase angle, in radians, from 0 to pi.
- **Errors:** `Math::RiceMath::Sky::Error::InvalidInput` when an input is not a number, `elongation` is outside 0 to pi, or a distance is not above 0. To correct it, give the input a value inside its limits. A wrong number of arguments throws an ordinary Perl exception.
- **Example:**

```perl
use Math::RiceMath::Sky qw(phase_angle);
printf "%.6f rad\n", phase_angle( 1.0, 149597870.7, 384400.0 );
```

```text
2.139427 rad
```

- **Method:** It solves the triangle Earth-Moon-Sun.

### `moon_position`

- **In plain words:** Tells you where the Moon is on the sky at a given time, and how far away it is. You need it for moonrise, eclipses and tides.

- **Call:** `moon_position( $jd_tt )`, after `use Math::RiceMath::Sky qw(moon_position);`. Arguments are in this order: jd_tt.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | number | days | Julian day in TT, in days. | Within 365250 days of J2000.0. |

- **Result:** a hash reference with ecliptic `longitude`, `latitude` and `apparent_longitude`, `right_ascension`, `declination`, `parallax` (all in radians) and `distance` (in kilometres). The error is about 10 arcseconds.
- **Errors:** `Math::RiceMath::Sky::Error::InvalidInput` when `jd_tt` is not a number, or it is more than 365250 days from J2000.0. To correct it, give the input a value inside its limits. A wrong number of arguments throws an ordinary Perl exception.
- **Example:**

```perl
use Math::RiceMath::Sky qw(moon_position);
my $m = moon_position(2460389.5);
printf "%.1f km\n", $m->{distance};
```

```text
400815.5 km
```

- **Method:** It sums the terms of a shortened lunar series.

### `moon_rise_set`

- **In plain words:** Tells you when the Moon rises, when it is highest and when it sets on a given day at a given place. The Moon can rise late, so a day can have no moonrise.

- **Call:** `moon_rise_set( $jd_ut1_start, $delta_t, $latitude, $longitude )`, after `use Math::RiceMath::Sky qw(moon_rise_set);`. Arguments are in this order: jd_ut1_start, delta_t, latitude, longitude.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_ut1_start` | number | days | start of the day, as a UT1 Julian day. | Within 365250 days of J2000.0. |
| `delta_t` | number | s | TT minus UT1, in seconds. | At most 1000000 in size. |
| `latitude` | number | rad | geodetic latitude, in radians. | From -pi/2 to pi/2. |
| `longitude` | number | rad | longitude, in radians. | East is positive. At most 2 pi in size. |

- **Result:** a hash reference with `rise`, `transit` and `set` (UT1 Julian days, in days) and the flags `has_rise`, `has_transit` and `has_set` (1 or 0). A missing event has flag 0 and the time NaN.
- **Errors:** `Math::RiceMath::Sky::Error::InvalidInput` when an input is not a number or is outside its range, or the Moon state is not finite. The class is `NoValue` when the body state has no value. To correct it, give the input a value inside its limits. A wrong number of arguments throws an ordinary Perl exception.
- **Example:**

```perl
use Math::RiceMath::Sky qw(moon_rise_set);
my $e = moon_rise_set( 2460389.5, 69.0, 0.9, 0.0 );
printf "%d %d %d\n", @{$e}{qw(has_rise has_transit has_set)};
```

```text
1 1 1
```

- **Method:** It calls `rise_transit_set` with the position of the Moon.

### `geocentric_observer`

- **In plain words:** Tells you where an observer stands, as seen from the centre of the Earth. The Earth is a little flat, so this takes more than the latitude. You need it before `topocentric_equatorial`.

- **Call:** `geocentric_observer( $latitude, $height_m )`, after `use Math::RiceMath::Sky qw(geocentric_observer);`. Arguments are in this order: latitude, height_m.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `latitude` | number | rad | geodetic latitude, in radians. | From -pi/2 to pi/2. |
| `height_m` | number | m | height above sea level, in metres. | From -10000 to 100000. |

- **Result:** a hash reference with `rho_sin` and `rho_cos`. They are lengths in units of the equatorial radius of the Earth.
- **Errors:** `Math::RiceMath::Sky::Error::InvalidInput` when an input is not a number, `latitude` is outside -pi/2 to pi/2, or `height_m` is outside -10000 to 100000. To correct it, give the input a value inside its limits. A wrong number of arguments throws an ordinary Perl exception.
- **Example:**

```perl
use Math::RiceMath::Sky qw(geocentric_observer);
my $o = geocentric_observer( 0.9, 100.0 );
printf "%.6f %.6f\n", @{$o}{qw(rho_sin rho_cos)};
```

```text
0.779698 0.622900
```

- **Method:** It uses the flattened shape of the Earth to find the distances from the equator plane and from the polar axis.

### `topocentric_equatorial`

- **In plain words:** Tells you where a near body, such as the Moon, appears from your place, and not from the centre of the Earth. You need it when a body is close enough that your position matters.

- **Call:** `topocentric_equatorial( $right_ascension, $declination, $distance_km, $latitude, $height_m, $local_sidereal_time )`, after `use Math::RiceMath::Sky qw(topocentric_equatorial);`. Arguments are in this order: right_ascension, declination, distance_km, latitude, height_m, local_sidereal_time.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `right_ascension` | number | rad | right ascension seen from the centre of the Earth, in radians. | none |
| `declination` | number | rad | declination seen from the centre of the Earth, in radians. | From -pi/2 to pi/2. |
| `distance_km` | number | km | distance of the body, in kilometres. | It must be above 0. |
| `latitude` | number | rad | geodetic latitude of the observer, in radians. | From -pi/2 to pi/2. |
| `height_m` | number | m | height of the observer, in metres. | From -10000 to 100000. |
| `local_sidereal_time` | number | rad | sidereal time at the observer, in radians. | none |

- **Result:** a hash reference with the new `right_ascension` and `declination`, in radians.
- **Errors:** `Math::RiceMath::Sky::Error::InvalidInput` when an input is not a number or is outside its range. The error names the first input that fails. To correct it, give the input a value inside its limits. A wrong number of arguments throws an ordinary Perl exception.
- **Example:**

```perl
use Math::RiceMath::Sky qw(topocentric_equatorial);
my $t = topocentric_equatorial( 1.0, 0.2, 384400.0, 0.9, 100.0, 0.5 );
printf "%.6f %.6f rad\n", @{$t}{qw(right_ascension declination)};
```

```text
1.005103 0.188995 rad
```

- **Method:** It subtracts the parallax shift that the position of the observer causes.

### `moon_illumination`

- **In plain words:** Tells you how lit the Moon is at a given time. It gives the elongation, the phase angle and the lit fraction in one call.

- **Call:** `moon_illumination( $jd_tt )`, after `use Math::RiceMath::Sky qw(moon_illumination);`. Arguments are in this order: jd_tt.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | number | days | Julian day in TT, in days. | Within 365250 days of J2000.0. |

- **Result:** a hash reference with `elongation`, `phase_angle` (both in radians) and `illuminated_fraction` (from 0 to 1).
- **Errors:** `Math::RiceMath::Sky::Error::InvalidInput` when `jd_tt` is not a number, or it is more than 365250 days from J2000.0. To correct it, give the input a value inside its limits. A wrong number of arguments throws an ordinary Perl exception.
- **Example:**

```perl
use Math::RiceMath::Sky qw(moon_illumination);
my $m = moon_illumination(2460389.5);
printf "%.6f\n", $m->{illuminated_fraction};
```

```text
0.767613
```

- **Method:** It finds the Sun and the Moon with `sun_position` and `moon_position`, then it finds the phase from the angle between them.

### `next_moon_quarter`

- **In plain words:** Tells you the next new Moon, first quarter, full Moon or last quarter after a given time, and when it happens.

- **Call:** `next_moon_quarter( $jd_tt )`, after `use Math::RiceMath::Sky qw(next_moon_quarter);`. Arguments are in this order: jd_tt.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | number | days | Julian day in TT, in days. | Within 365250 days of J2000.0. The search needs up to ten more days inside that range. |

- **Result:** a hash reference with `quarter` (integer: 0 new, 1 first quarter, 2 full, 3 last quarter) and `jd_tt` (TT Julian day, in days).
- **Errors:** `Math::RiceMath::Sky::Error::InvalidInput` when `jd_tt` is not a number, the search leaves the range, or the search finds no quarter in ten days. To correct it, give the input a value inside its limits. A wrong number of arguments throws an ordinary Perl exception.
- **Example:**

```perl
use Math::RiceMath::Sky qw(next_moon_quarter);
my $q = next_moon_quarter(2460389.5);
printf "%d %.4f\n", @{$q}{qw(quarter jd_tt)};
```

```text
2 2460394.7931
```

- **Method:** It steps forward in time and then bisects, which means it halves the search window, until the Moon and Sun longitudes have the angle of the quarter.

### `refraction_from_apparent`

- **In plain words:** Tells you how much the air lifts a body that you see at a given height. Use it to find the true height from the height that you see.

- **Call:** `refraction_from_apparent( $altitude, $pressure_hpa, $temperature_c )`, after `use Math::RiceMath::Sky qw(refraction_from_apparent);`. Arguments are in this order: altitude, pressure_hpa, temperature_c.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | number | rad | the height that you see above the horizon, in radians. | From -2 degrees to pi/2. |
| `pressure_hpa` | number | hPa | air pressure, in hectopascals. | Zero or more. |
| `temperature_c` | number | deg C | air temperature, in degrees Celsius. | Above -273. |

- **Result:** a number: the lift by the air, in radians.
- **Errors:** `Math::RiceMath::Sky::Error::InvalidInput` when an input is not a number, `altitude` is outside its range, `pressure_hpa` is below 0, or `temperature_c` is not above -273. To correct it, give the input a value inside its limits. A wrong number of arguments throws an ordinary Perl exception.
- **Example:**

```perl
use Math::RiceMath::Sky qw(refraction_from_apparent);
printf "%.6f rad\n", refraction_from_apparent( 0.1, 1010.0, 10.0 );
```

```text
0.002573 rad
```

- **Method:** It uses an empirical formula for the bending of light, scaled for pressure and temperature.

### `refraction_from_true`

- **In plain words:** Tells you how much the air lifts a body at a given true height. Use it to find the height that you will see from the true height.

- **Call:** `refraction_from_true( $altitude, $pressure_hpa, $temperature_c )`, after `use Math::RiceMath::Sky qw(refraction_from_true);`. Arguments are in this order: altitude, pressure_hpa, temperature_c.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | number | rad | the true height above the horizon, in radians. | From -2 degrees to pi/2. |
| `pressure_hpa` | number | hPa | air pressure, in hectopascals. | Zero or more. |
| `temperature_c` | number | deg C | air temperature, in degrees Celsius. | Above -273. |

- **Result:** a number: the lift by the air, in radians.
- **Errors:** `Math::RiceMath::Sky::Error::InvalidInput` when an input is not a number, `altitude` is outside its range, `pressure_hpa` is below 0, or `temperature_c` is not above -273. To correct it, give the input a value inside its limits. A wrong number of arguments throws an ordinary Perl exception.
- **Example:**

```perl
use Math::RiceMath::Sky qw(refraction_from_true);
printf "%.6f rad\n", refraction_from_true( 0.1, 1010.0, 10.0 );
```

```text
0.002533 rad
```

- **Method:** It uses an empirical formula for the bending of light, scaled for pressure and temperature.

### `rise_transit_set`

- **In plain words:** Finds when any body rises, crosses the meridian and sets in one day at one place. You need it for a body that the library has no ready function for. You give the body as a small function.

- **Call:** `rise_transit_set( $jd_ut1_start, $delta_t, $latitude, $longitude, $body )`, after `use Math::RiceMath::Sky qw(rise_transit_set);`. Arguments are in this order: jd_ut1_start, delta_t, latitude, longitude, body.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_ut1_start` | number | days | start of the day, as a UT1 Julian day. | Within 365250 days of J2000.0. |
| `delta_t` | number | s | TT minus UT1, in seconds. | At most 1000000 in size. |
| `latitude` | number | rad | geodetic latitude, in radians. | From -pi/2 to pi/2. |
| `longitude` | number | rad | longitude, in radians. | East is positive. At most 2 pi in size. |
| `body` | code reference | none | Function that gets a TT Julian day and returns the list `(right_ascension, declination, standard_altitude)` in radians. | It must return three finite numbers, with a declination of at most pi/2 in size. |

- **Result:** a hash reference with `rise`, `transit` and `set` (UT1 Julian days, in days) and the flags `has_rise`, `has_transit` and `has_set` (1 or 0). An event that does not happen that day has flag 0 and the time NaN. This is not an error.
- **Errors:** `Math::RiceMath::Sky::Error::InvalidInput` when an input is not a number or is outside its range. It also fails when `body` gives a value that is not finite or a declination above pi/2 in size, or when `body` itself fails. To correct it, give the input a value inside its limits. If `body` throws, the same exception comes back unchanged. A wrong number of arguments throws an ordinary Perl exception.
- **Example:**

```perl
use Math::RiceMath::Sky qw(rise_transit_set);
my $body = sub { return ( 0.5, 0.2, -0.0145 ) };
my $e = rise_transit_set( 2460389.5, 69.0, 0.9, 0.0, $body );
printf "%d %d %d\n", @{$e}{qw(has_rise has_transit has_set)};
```

```text
1 1 1
```

- **Method:** It samples the height of the body through the day and refines each crossing of the standard altitude.

### `sun_position`

- **In plain words:** Tells you where the Sun is on the sky at a given time. You need it for sunrise, shadows and solar panels.

- **Call:** `sun_position( $jd_tt )`, after `use Math::RiceMath::Sky qw(sun_position);`. Arguments are in this order: jd_tt.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | number | days | Julian day in TT, in days. | Within 365250 days of J2000.0. |

- **Result:** a hash reference with `true_longitude`, `apparent_longitude`, `distance` (in astronomical units), `right_ascension` and `declination`. Angles are in radians. The error is about 0.01 degree.
- **Errors:** `Math::RiceMath::Sky::Error::InvalidInput` when `jd_tt` is not a number, or it is more than 365250 days from J2000.0. To correct it, give the input a value inside its limits. A wrong number of arguments throws an ordinary Perl exception.
- **Example:**

```perl
use Math::RiceMath::Sky qw(sun_position);
my $s = sun_position(2460389.5);
printf "%.6f au\n", $s->{distance};
```

```text
0.995848 au
```

- **Method:** It sums a short series for the orbit of the Earth and corrects the result for the wobble and for the speed of light.

### `sun_rise_set`

- **In plain words:** Tells you when the Sun rises, when it is highest and when it sets on a given day at a given place.

- **Call:** `sun_rise_set( $jd_ut1_start, $delta_t, $latitude, $longitude )`, after `use Math::RiceMath::Sky qw(sun_rise_set);`. Arguments are in this order: jd_ut1_start, delta_t, latitude, longitude.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_ut1_start` | number | days | start of the day, as a UT1 Julian day. | Within 365250 days of J2000.0. |
| `delta_t` | number | s | TT minus UT1, in seconds. | At most 1000000 in size. |
| `latitude` | number | rad | geodetic latitude, in radians. | From -pi/2 to pi/2. |
| `longitude` | number | rad | longitude, in radians. | East is positive. At most 2 pi in size. |

- **Result:** a hash reference with `rise`, `transit` and `set` (UT1 Julian days, in days) and the flags `has_rise`, `has_transit` and `has_set` (1 or 0). Near the poles, in polar day or night, `rise` and `set` can have flag 0 and the time NaN.
- **Errors:** `Math::RiceMath::Sky::Error::InvalidInput` when an input is not a number or is outside its range, or the Sun position has no value. The class is `NoValue` when the body state has no value. To correct it, give the input a value inside its limits. A wrong number of arguments throws an ordinary Perl exception.
- **Example:**

```perl
use Math::RiceMath::Sky qw(sun_rise_set);
my $e = sun_rise_set( 2460389.5, 69.0, 0.9, 0.0 );
printf "%.6f\n", $e->{rise};
```

```text
2460389.751237
```

- **Method:** It calls `rise_transit_set` with the Sun and the standard altitude of -50 arcminutes.

### `twilight`

- **In plain words:** Tells you when the sky becomes light in the morning and dark in the evening. You choose how dark: civil, nautical or astronomical.

- **Call:** `twilight( $jd_ut1_start, $delta_t, $latitude, $longitude, $kind )`, after `use Math::RiceMath::Sky qw(twilight);`. Arguments are in this order: jd_ut1_start, delta_t, latitude, longitude, kind.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_ut1_start` | number | days | start of the day, as a UT1 Julian day. | Within 365250 days of J2000.0. |
| `delta_t` | number | s | TT minus UT1, in seconds. | At most 1000000 in size. |
| `latitude` | number | rad | geodetic latitude, in radians. | From -pi/2 to pi/2. |
| `longitude` | number | rad | longitude, in radians. | East is positive. At most 2 pi in size. |
| `kind` | integer | none | Kind of twilight. | 0 civil (Sun 6 degrees below the horizon), 1 nautical (12 degrees) or 2 astronomical (18 degrees). |

- **Result:** a hash reference with the same keys as `sun_rise_set`. `rise` is dawn, `transit` is solar noon and `set` is dusk. A missing event has flag 0 and the time NaN.
- **Errors:** `Math::RiceMath::Sky::Error::InvalidInput` when an input is not a number or is outside its range, or the Sun position has no value. The class is `NoValue` when the body state has no value. To correct it, give the input a value inside its limits. A wrong number of arguments throws an ordinary Perl exception.
- **Example:**

```perl
use Math::RiceMath::Sky qw(twilight);
my $e = twilight( 2460389.5, 69.0, 0.9, 0.0, 0 );
printf "%.6f %.6f\n", @{$e}{qw(rise set)};
```

```text
2460389.728105 2460390.282835
```

- **Method:** It calls `rise_transit_set` with the Sun, at the depression that you chose.

### `calendar_date`

- **In plain words:** Turns a Julian day number back into a calendar date. You need it to show a result to a person.

- **Call:** `calendar_date( $jd )`, after `use Math::RiceMath::Sky qw(calendar_date);`. Arguments are in this order: jd.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd` | number | days | Julian day, in days. | It must give a year from -9999 to 9999. |

- **Result:** a hash reference with `year`, `month` and `day`. The day has the fraction of the day.
- **Errors:** `Math::RiceMath::Sky::Error::InvalidInput` when `jd` is not a number, or it is outside the years -9999 to 9999. To correct it, give the input a value inside its limits. A wrong number of arguments throws an ordinary Perl exception.
- **Example:**

```perl
use Math::RiceMath::Sky qw(calendar_date);
my $d = calendar_date(2460389.5);
printf "%d-%02d-%.1f\n", @{$d}{qw(year month day)};
```

```text
2024-03-20.0
```

- **Method:** It reverses the day count of `julian_day`.

### `delta_t`

- **In plain words:** Tells you how much the Earth's turning differs from a perfect clock in a given year. You need it for the time functions and for sunrise and moonrise.

- **Call:** `delta_t( $decimal )`, after `use Math::RiceMath::Sky qw(delta_t);`. Arguments are in this order: decimal year.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `year` | number | years | year with a fraction (2026.5 is the middle of 2026). | From -9999 to 9999. |

- **Result:** a number: Delta T, in seconds (TT minus UT1).
- **Errors:** `Math::RiceMath::Sky::Error::InvalidInput` when `year` is not a number, or it is outside -9999 to 9999. To correct it, give the input a value inside its limits. A wrong number of arguments throws an ordinary Perl exception.
- **Example:**

```perl
use Math::RiceMath::Sky qw(delta_t);
printf "%.2f s\n", delta_t(2024.0);
```

```text
73.87 s
```

- **Method:** It uses a fixed rule that is stated in the crate documentation. It is an estimate, and it is less sure for years far from today.

### `julian_day`

- **In plain words:** Turns a calendar date into a Julian day number. You need it when you want to do math with dates. Use it first, before most other functions.

- **Call:** `julian_day( $year, $month, $fractional )`, after `use Math::RiceMath::Sky qw(julian_day);`. Arguments are in this order: year, month, fractional day.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `year` | integer | none | whole number, from -9999 to 9999. | Year 0 is 1 BC. |
| `month` | integer | none | whole number, from 1 to 12. | none |
| `day` | number | none | day of the month, with the fraction of the day after the decimal point (0.5 is noon). | From 1 up to, but not including, the number of days in the month plus 1. |

- **Result:** a number: the Julian day, as a number of days. It has the same time scale as the date that you gave.
- **Errors:** `Math::RiceMath::Sky::Error::InvalidInput` when the year is outside -9999 to 9999, the month is outside 1 to 12, or the day is not a number or is outside the days of that month. To correct it, give the input a value inside its limits. A wrong number of arguments throws an ordinary Perl exception.
- **Example:**

```perl
use Math::RiceMath::Sky qw(julian_day);
printf "%.1f\n", julian_day( 2024, 3, 20.0 );
```

```text
2460389.5
```

- **Method:** It counts the days with the rules of the Gregorian calendar, which the library also uses for years before 1582.

### `tt_from_ut1`

- **In plain words:** Changes a time on the Earth-turning scale (UT1) to the smooth scale (TT). You need it when you have a clock time and a function asks for TT.

- **Call:** `tt_from_ut1( $jd_ut1, $delta_t )`, after `use Math::RiceMath::Sky qw(tt_from_ut1);`. Arguments are in this order: jd_ut1, delta_t.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_ut1` | number | days | Julian day in UT1, in days. | none |
| `delta_t` | number | s | TT minus UT1, in seconds. | At most 1000000 in size. |

- **Result:** a number: the Julian day in TT, in days.
- **Errors:** `Math::RiceMath::Sky::Error::InvalidInput` when `jd_ut1` is not a number, or `delta_t` is not a number or is larger than 1000000 seconds in size. To correct it, give the input a value inside its limits. A wrong number of arguments throws an ordinary Perl exception.
- **Example:**

```perl
use Math::RiceMath::Sky qw(tt_from_ut1);
printf "%.8f\n", tt_from_ut1( 2460389.5, 69.0 );
```

```text
2460389.50079861
```

- **Method:** It adds `delta_t`, changed to days, to the Julian day.

### `ut1_from_tt`

- **In plain words:** Changes a time on the smooth scale (TT) to the Earth-turning scale (UT1). You need it to go back from an astronomy time to a clock time.

- **Call:** `ut1_from_tt( $jd_tt, $delta_t )`, after `use Math::RiceMath::Sky qw(ut1_from_tt);`. Arguments are in this order: jd_tt, delta_t.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd_tt` | number | days | Julian day in TT, in days. | none |
| `delta_t` | number | s | TT minus UT1, in seconds. | At most 1000000 in size. |

- **Result:** a number: the Julian day in UT1, in days.
- **Errors:** `Math::RiceMath::Sky::Error::InvalidInput` when `jd_tt` is not a number, or `delta_t` is not a number or is larger than 1000000 seconds in size. To correct it, give the input a value inside its limits. A wrong number of arguments throws an ordinary Perl exception.
- **Example:**

```perl
use Math::RiceMath::Sky qw(ut1_from_tt);
printf "%.8f\n", ut1_from_tt( 2460389.5, 69.0 );
```

```text
2460389.49920139
```

- **Method:** It subtracts `delta_t`, changed to days, from the Julian day.

## Measured inputs

Plain calls do not change. A call with numbers gives the same result, the same errors and the same speed as before.

You can also pass a measured value in place of a number. A measured value is a hash reference `{ value => ..., std_dev => ... }`. Mix numbers and measured values in the original argument order. A plain number counts as exact (`std_dev` is 0). The functions with a calculated slope take measured values: the sidereal time, frame, Sun, Moon, parallax, refraction and time functions, `angular_separation`, `phase_angle` and the `next_*` event functions. `julian_day` takes a measured `day` only.

Side by side:

```perl
use Math::RiceMath::Sky qw(equatorial_to_horizontal);
my $plain = equatorial_to_horizontal( 0.7, 0.2, 0.8 );
my $measured = equatorial_to_horizontal(
    { value => 0.7, std_dev => 0.001 },
    0.2,
    { value => 0.8, std_dev => 0.002 },
);
printf "%.6f %.6f\n", $plain->{altitude}, $measured->{altitude}{value};
printf "std_dev %.6f\n", $measured->{altitude}{std_dev};
```

The measured call returns the same nominal bits as the plain call. A function with one result gives `value`, `std_dev` and `gradient` at the top. A function with a hash result gives a hash of such records, one per field. `gradient` is an array reference: the slope of the result with respect to each input, in argument order (an exact input is included).

The inputs are independent: `std_dev` is calculated with an identity correlation matrix. For correlated inputs, use the gradient `g` yourself. The variance is the sum over i and j of `g[i] * g[j] * u[i] * u[j] * r[i][j]`, with `u` the standard deviations and `r` your correlation matrix.

A measured input that is near a limit, or whose range of two standard deviations leaves its limits, makes a `near_limit` warning (`carp`) that names the input. The full result is kept. At a seam with no single slope, the affected output is `undef`, the reason is in `unavailable`, and the other outputs stay normal. If every output is lost, the call throws an error. A negative or non-finite `std_dev` throws `InvalidInput` that names `std_dev`. A RiceMath `Uncertain` object is refused: its correlations with the other inputs would be lost, so pass `{ value, std_dev }` records and use the gradient.

## Errors

Failed C calls throw `Math::RiceMath::Sky::Error` subclasses: `InvalidInput`, `NoValue`,
`NoConvergence`, `NullPointer`, `Panic`, `UnknownError` and `LibraryNotFound`.
Catch with `eval`, save `$@` immediately, then check `ref` and `->isa` as in the example.
Wrong argument counts and a non-code `body` throw ordinary Perl exceptions.

Error methods: `status` (C code), `kind`, `kind_name`, `position` (zero-based C argument or undef),
`field` (core input), `reason` and `message`; objects stringify to the message.
`expected`, `found`, `index`, `expected_value` and `found_value` are undef unless their presence
bit is set; current core errors supply no optional numeric values. Loader errors have
`kind_name` and `reason`, without C status/position. Details are per call, with no global error state.

A failed call throws an object. This program catches it and prints its fields:

```perl
use Math::RiceMath::Sky qw(delta_t);
my $ok = eval { delta_t(1.0e9); 1 };
my $error = $@;
if ( !$ok && ref $error && $error->isa('Math::RiceMath::Sky::Error::InvalidInput') ) {
    printf "%s | %s | %d\n", $error->kind_name, $error->field, $error->position;
}
```

```text
invalid_input | year | 0
```

## Number types

- Every number is a Perl floating-point number (a C double, 64 bits). The Perl module has no single-precision (32-bit) functions.
- `year`, `month`, `kind` and `quarter` are whole numbers. `day_of_year` takes a whole `day`.
- Flags such as `has_rise` are 0 or 1.
- A missing time is NaN, and its flag is 0. Check the flag before you use the time.
- Give finite values only.

## Accuracy

The library was compared with reference values from mpmath, a Python library that calculates with 40 digits. The comparison covers the 27 functions of the Rust crate in 3484 cases, with 262 error cases and 140 cases without an event. The largest error, divided by its allowed tolerance, is 0.9229. The limit is 1.

The Sun is correct to about 0.01 degree. The Moon is correct to about 10 arcseconds. The Perl module gives the same numbers as the Rust core, bit for bit.

No one measured the accuracy against a real ephemeris. No one compared the results with an independent astronomy package. An ephemeris is a table of measured positions of the planets and the Moon.

## Release notes

Newest first. The [full list](https://github.com/ricemath/ricemath-sky/blob/main/CHANGELOG.md) is in CHANGELOG.md.

- **Published on CPAN:** install the module with `cpanm Math::RiceMath::Sky` (version 0.1.2). The module `Math::RiceMath::Sky` has 50 functions. To build it from a checkout of the repository instead, see the build steps below.
- **Rust crate 0.1.1 (2026-12-08):** the same 27 functions as 0.1.0.
- **Rust crate 0.1.0 (2026-12-08):** first release of the 27 functions that the Perl module uses as its core.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-sky/issues).

## Technical notes

This part is for people who work on the binding.

`Math::RiceMath::Sky` in `perl/` binds all 50 current C calculation functions. FFI::Platypus 2.00 or later calls the shared C library. The Rust core supplies all numerical results with identical bits.

To prepare the Perl distribution locally:

```sh
cd perl
perl Makefile.PL
make distcheck
make dist
```

The tarball has the binding, tests and example. It has no C library, no repository documentation and no oracle data. Full validation needs a checkout.

The `rise_transit_set` body callback gets a TT Julian day and returns `(right_ascension, declination, standard_altitude)` in radians. A malformed list fails the search. A callback exception is thrown again unchanged after C returns. No callback or error state is kept.

Searches sample hourly over one UT1 day. They can miss two crossings within one hour. Give a measured delta T when you have one; `delta_t` is a fixed estimate.

### Lint and tests

Run `nice -n 10 tools/gate.sh` from the checkout. It must exit zero with final
line `GATE GREEN`. The Perl steps are:

- `perl -Iperl/lib -c` for every `.pm`, `.t`, `.pl` and `Makefile.PL`;
  `podchecker -warnings -warnings` for module POD.
- `perlcritic --profile perl/.perlcriticrc --severity 3` over those Perl files.
  Any justified exception uses `## no critic (Policy::Name) -- reason` on
  the smallest applicable item.
- `perltidy --profile=perl/.perltidyrc -st` for each Perl file; its output
  must equal the file.
- Build the release C library and generate native replay results with
  `cargo run --offline --locked -j 2 --quiet -p ricemath-sky-wasm --example fixture_results`.
- With `RICEMATH_SKY_LIB` and `RICEMATH_SKY_RESULTS` set to those absolute
  paths, run `prove -I perl/lib -r perl/t`.

`perl/t/20-docs.t` checks all exports, the example source and output, with numbered line assertions.
`perl/t/21-dist.t` copies MANIFEST entries outside the checkout and runs `perl Makefile.PL`,
`make distcheck` and `make dist`, checking required entries and a nonempty tarball.
It skips with a reason when make is absent; temporary packaging files are cleaned automatically.

`perl/t/20-docs.t` checks all exports, the example source and output, and the output of each example block of this page. Each Perl block that has a text block after it is run, and its output is compared with the text block.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Calendar-day Sun times

| Function | Inputs | Result |
| --- | --- | --- |
| `sun_times` | `year, month, day, utc_offset_hours, latitude_deg, longitude_deg` | Nine local clock-hour event times with `has_` flags, `day_length` in hours, `kind` (0 normal, 1 polar day, 2 polar night), `delta_t` in seconds. |

The UTC offset includes summer time (-14 to 14 hours); latitude and longitude
are degrees north (-90 to 90) and east (-180 to 180). Missing events have flag
0 and value NaN. Invalid dates or inputs throw `InvalidInput`.

`local_solar_eclipse_u`: not exported; this Rust uncertainty form requires a separate perl binding task.

## Batch calls

Each call takes array references and makes one call of the C batch function. It returns a list of two values: a reference to the array of results and an error. The error is `undef` when every element is valid. An element with an invalid input gives NaN, the other elements are still computed, and the error is the error of the first invalid element: its `index` method gives the position. Arrays of the time conversions must have equal lengths.

| Function | Inputs | Result |
| --- | --- | --- |
| `mean_obliquity_batch` | `\@jd_tt` | Radians |
| `greenwich_mean_sidereal_time_batch` | `\@jd_ut1` | Radians |
| `illuminated_fraction_batch` | `\@phase_angle` | Fractions |
| `tt_from_ut1_batch` | `\@jd_ut1, \@delta_t` | TT Julian days |
| `ut1_from_tt_batch` | `\@jd_tt, \@delta_t` | UT1 Julian days |

    my ( $out, $error ) = mean_obliquity_batch( [ 2451545.0, 2460389.5 ] );
