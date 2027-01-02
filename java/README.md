# ricemath-sky, for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-sky/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sky/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sky/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sky/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sky/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-sky/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-sky/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sky/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sky/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sky/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sky/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sky/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sky/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sky/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sky/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sky/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sky/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sky/blob/main/vb/README.md)

`ricemath-sky` is a library of astronomy math. It finds Sun and Moon positions,
rise and set times, twilight, Moon phases, eclipses, and calendar dates.
It needs no network or ephemeris file. The Sun model is accurate to about
0.01 degree; the Moon model to about 10 arcseconds.

The package is `com.ricemath.sky`. It uses the Java Foreign Function and Memory
API to call the C library. It needs Java 22 or newer and no third-party package.

## Number types

Java currently uses `double` for real inputs and results. The C functions ending
in `_f32`, `_ratio` and `_i64` are not in this package: the forms of this language
come with its own task. The plain functions remain available below.

## Install

Until then, build it from the source. Run the commands from the root of the repository:

```sh
cargo build --release -p ricemath-sky-capi
mkdir -p classes
javac --release 22 -Xlint:all -Werror -d classes java/src/main/java/com/ricemath/sky/*.java
jar --create --file ricemath-sky.jar -C classes .
```

Compile your program with `ricemath-sky.jar` on the class path. Run it with the system property
`ricemath.sky.lib` set to the absolute path of the C library that `cargo` built, in `target/release`:

```sh
javac --release 22 -cp ricemath-sky.jar -d classes Example.java
java --enable-native-access=ALL-UNNAMED -Dricemath.sky.lib=/absolute/path/libricemath_sky_capi.so -cp ricemath-sky.jar:classes Example
```

When the package is on Maven Central, this command installs it:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-sky</artifactId>
  <version>0.1.2</version>
</dependency>
```

Or with Gradle:

```groovy
implementation("com.ricemath:ricemath-sky:0.1.2")
```

Run Java 22 or newer with `--enable-native-access=ALL-UNNAMED`. The released jar includes
Linux (x86_64, aarch64), macOS (x86_64, aarch64), and Windows (x86_64) libraries.
The native architecture must match your JVM. Windows aarch64 is not bundled.
No separate C library installation is required on these platforms.

The loader tries, in order, the file named by `ricemath.sky.lib`, the file named
by `RICEMATH_SKY_LIB`, the jar resource `native/<os>-<arch>/<file>`, and the system
library path (`java.library.path`). The native file is `libricemath_sky_capi.so`
on Linux, `libricemath_sky_capi.dylib` on macOS, or `ricemath_sky_capi.dll` on Windows.
A packed library is extracted into a private temporary directory and removed
when the process exits. A failed attempt allows the next source to run.
If the jar does not hold your platform, the error names the platform and
`ricemath.sky.lib`; use that property with an absolute path to your own C build.

## Example

Save this complete program as `Example.java`:

```java
import com.ricemath.sky.Sky;
import java.util.Locale;

public class Example {
    public static void main(String[] args) {
        double jd = Sky.julianDay(2024, 6, 21.0);
        double dt = Sky.deltaT(2024.5);
        System.out.printf(Locale.ROOT, "JD UT1: %.9f%nDelta T: %.9f s%nJD TT: %.9f%n",
            jd, dt, Sky.ttFromUt1(jd, dt));
    }
}
```

Output:

```text
JD UT1: 2460482.500000000
Delta T: 74.167962250 s
JD TT: 2460482.500858426
```

## Batch calls

`Sky.meanObliquityBatch`, `Sky.greenwichMeanSiderealTimeBatch`,
`Sky.illuminatedFractionBatch`, `Sky.ttFromUt1Batch` and `Sky.ut1FromTtBatch`
take `double[]` inputs and call the C batch function once. The two time conversions
take two arrays of equal length. `BatchResult.values()` contains all outputs,
including NaN at invalid rows; `error()` is null on success. Otherwise the returned
`SkyException` preserves the native field, reason, and first invalid `index()`
when bit 4 of `set()` is present. Length errors have no index. Empty arrays work.

### `meanObliquityBatch`

`Sky.meanObliquityBatch(jdTt)` evaluates TT Julian days and returns obliquities in radians.

### `greenwichMeanSiderealTimeBatch`

`Sky.greenwichMeanSiderealTimeBatch(jdUt1)` evaluates UT1 Julian days and returns radians.

### `illuminatedFractionBatch`

`Sky.illuminatedFractionBatch(phaseAngle)` takes phase angles in radians and returns fractions.

### `ttFromUt1Batch`

`Sky.ttFromUt1Batch(jdUt1, deltaT)` converts UT1 Julian days with delta T in seconds.

### `ut1FromTtBatch`

`Sky.ut1FromTtBatch(jdTt, deltaT)` converts TT Julian days with delta T in seconds.

## Errors

All failed C calls throw `SkyException`, an unchecked exception. No method
returns a numeric status. The exception copies all detail fields before the
call's memory is freed. `kind()` is an enum. `field()` identifies the input,
and `reason()` explains the failure. `code()` holds the diagnostic C encoding.
`set()` indicates which extra fields are present: 1 for `expected()`, 2 for
`found()`, 4 for `index()`, 8 for `expectedValue()`, 16 for `foundValue()`.
The three count fields hold unsigned 64-bit bit patterns; use
`Long.toUnsignedString` to display values above the signed range.

```java
try {
    Sky.julianDay(2024, 13, 1.0);
} catch (com.ricemath.sky.SkyException error) {
    System.out.println(error.kind() + ": " + error.field() + ": " + error.reason());
}
```

Output:

```text
INVALID_INPUT: month: must be in 1 ..= 12
```

Each call uses a confined arena. No input or output native memory survives the
call. Methods can run on multiple threads. Callbacks run synchronously on the
calling thread. A callback exception stops the search and is rethrown as the
same Java exception after C returns. Callbacks may call another Sky method.

## Uncertainty

Plain calls do not change. A call with `double` or `float` arguments compiles without a cast and gives the same bits as before. The package does not read any uncertainty for a plain number.

Each in-scope method also has an overload of the same name that takes `Measured` arguments. A `Measured` holds a `value` and a `stdDev`; `Measured.exact(x)` has a `stdDev` of 0. The overload returns a `MeasuredResult` with the value, the standard deviation and the gradient of each output. Plain and uncertain calls side by side:

| Plain call | Call with a measured year (`stdDev` 0.1) |
|---|---|
| `Sky.deltaT(2000.0)` returns a `double` | `Sky.deltaT(new Measured(2000.0, 0.1))` returns a `MeasuredResult`; its `value(output)` is the plain result, bit for bit, and `stdDev(output)` and `gradient(output)` give the uncertainty |

Near a corner or an input limit, the result holds a `near_limit` warning that names the input. Where the C function gives an error, the method throws `SkyException` with the reason and the input or output. An output that has no single slope is unavailable, with a reason.

For warnings, corners, unavailable outputs and correlated inputs, see the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-sky/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Functions

Use static methods on `Sky`. All floating-point inputs and outputs are `double`.
The C library has no `float` forms. Angles are radians. Julian days use the
scale in the parameter name; delta T is seconds. Moon and observer distances
are km, Sun distances are au, height is metres, pressure is hPa, and temperature
is degrees Celsius. Right ascension and azimuth run from 0 to 2 pi. Latitude
and declination run from -pi/2 to pi/2. Longitude is positive east.

C integer inputs use Java `int`. Unsigned inputs hold C unsigned 32-bit bit
patterns; the library validates their domain. Results that have several fields
are immutable nested records, with lowerCamelCase accessors matching C fields.
Flags such as `hasRise()` are integers, 0 or 1. An absent event has a zero flag
and a NaN time. `quarter`: 0 new, 1 first, 2 full, 3 last; twilight `kind`: 0 civil,
1 nautical, 2 astronomical. Eclipse kinds follow the C header.

No C functions are excluded. Native context pointers are managed internally.
`ConstellationBoundary[]` holds rows with `raLow`, `raHigh`, `decLow` in radians
and an `abbreviation` of three bytes. The `double[]` overload takes four values
per row: raLow, raHigh, decLow, and a label packed as `65536*a + 256*b + c`.
An empty array is allowed. Supply your own boundary table.

`Body` returns a `BodyState` (right ascension, declination, standard altitude,
all radians); `Distance` returns au; `Position` returns `SkyPosition` (right
ascension, declination in radians, distance in au). Each takes one TT Julian day.

### `julianDay`

`double julianDay(int year, int month, double day)`

**In plain words:** Turns a calendar date into a Julian day number. You need it when you want to do math with dates. Use it first, before most other functions.

**Inputs:**
- `year`: whole number, from -9999 to 9999. Year 0 is 1 BC.
- `month`: whole number, from 1 to 12.
- `day`: day of the month, with the fraction of the day after the decimal point (0.5 is noon). From 1 up to, but not including, the number of days in the month plus 1.

**Result:** the Julian day, as a number of days. It has the same time scale as the date that you gave.

**It fails when:** the year is outside -9999 to 9999, the month is outside 1 to 12, or the day is not a number or is outside the days of that month.

**Method:** It counts the days with the rules of the Gregorian calendar, which the library also uses for years before 1582.

### `calendarDate`

`CalendarDate calendarDate(double jd)`

**In plain words:** Turns a Julian day number back into a calendar date. You need it to show a result to a person.

**Inputs:**
- `jd`: Julian day, in days. It must give a year from -9999 to 9999.

**Result:** a `CalendarDate` with `year`, `month` and `day`. The day has the fraction of the day.

**It fails when:** `jd` is not a number, or it is outside the years -9999 to 9999.

**Method:** It reverses the day count of `julian_day`.

### `deltaT`

`double deltaT(double year)`

**In plain words:** Tells you how much the Earth's turning differs from a perfect clock in a given year. You need it for the time functions and for sunrise and moonrise.

**Inputs:**
- `year`: year with a fraction (2026.5 is the middle of 2026). From -9999 to 9999.

**Result:** Delta T, in seconds (TT minus UT1).

**It fails when:** `year` is not a number, or it is outside -9999 to 9999.

**Method:** It uses a fixed rule that is stated in the crate documentation. It is an estimate, and it is less sure for years far from today.

### `ttFromUt1`

`double ttFromUt1(double jdUt1, double deltaT)`

**In plain words:** Changes a time on the Earth-turning scale (UT1) to the smooth scale (TT). You need it when you have a clock time and a function asks for TT.

**Inputs:**
- `jd_ut1`: Julian day in UT1, in days.
- `delta_t`: TT minus UT1, in seconds. At most 1000000 in size.

**Result:** the Julian day in TT, in days.

**It fails when:** `jd_ut1` is not a number, or `delta_t` is not a number or is larger than 1000000 seconds in size.

**Method:** It adds `delta_t`, changed to days, to the Julian day.

### `ut1FromTt`

`double ut1FromTt(double jdTt, double deltaT)`

**In plain words:** Changes a time on the smooth scale (TT) to the Earth-turning scale (UT1). You need it to go back from an astronomy time to a clock time.

**Inputs:**
- `jd_tt`: Julian day in TT, in days.
- `delta_t`: TT minus UT1, in seconds. At most 1000000 in size.

**Result:** the Julian day in UT1, in days.

**It fails when:** `jd_tt` is not a number, or `delta_t` is not a number or is larger than 1000000 seconds in size.

**Method:** It subtracts `delta_t`, changed to days, from the Julian day.

### `meanObliquity`

`double meanObliquity(double jdTt)`

**In plain words:** Tells you the tilt of the Earth's axis at a given time. You need it to change between ecliptic and equatorial coordinates.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0.

**Result:** the mean tilt of the axis, in radians. It is about 0.409 radians.

**It fails when:** `jd_tt` is not a number, or it is more than 365250 days from J2000.0.

**Method:** It evaluates a polynomial in time that gives the slow change of the tilt.

### `nutation`

`Nutation nutation(double jdTt)`

**In plain words:** Tells you how much the Earth's axis wobbles at a given time. You need it when you want sky positions that are exact to a few arcseconds.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0.

**Result:** a `Nutation` with `longitude` and `obliquity`, both small angles in radians.

**It fails when:** `jd_tt` is not a number, or it is more than 365250 days from J2000.0.

**Method:** It adds the terms of a short series of the wobble.

### `eclipticToEquatorial`

`Equatorial eclipticToEquatorial(double longitude, double latitude, double obliquity)`

**In plain words:** Changes a place on the sky from ecliptic coordinates to right ascension and declination. You need it when a position comes as a longitude along the Sun's path.

**Inputs:**
- `longitude`: ecliptic longitude, in radians. Any finite number.
- `latitude`: ecliptic latitude, in radians. From -pi/2 to pi/2.
- `obliquity`: tilt of the axis, in radians. From -pi/2 to pi/2. Use `mean_obliquity`.

**Result:** an `Equatorial` with `right_ascension` (0 up to 2 pi) and `declination`, in radians.

**It fails when:** an input is not a number, `latitude` is outside -pi/2 to pi/2, or `obliquity` is outside -pi/2 to pi/2.

**Method:** It turns the coordinates about the axis by the angle of the tilt.

### `equatorialToHorizontal`

`Horizontal equatorialToHorizontal(double hourAngle, double declination, double latitude)`

**In plain words:** Tells you where in your own sky a body is: its compass direction and its height above the horizon. You need it to point a telescope or to know if a body is up.

**Inputs:**
- `hour_angle`: hour angle of the body, in radians. Any finite number.
- `declination`: declination of the body, in radians. From -pi/2 to pi/2.
- `latitude`: latitude of the observer, in radians. From -pi/2 to pi/2.

**Result:** a `Horizontal` with `azimuth` (0 up to 2 pi, from the north to the east) and `altitude`, in radians.

**It fails when:** an input is not a number, or `declination` or `latitude` is outside -pi/2 to pi/2.

**Method:** It turns the equatorial coordinates into the local frame of the observer with spherical trigonometry.

### `greenwichMeanSiderealTime`

`double greenwichMeanSiderealTime(double jdUt1)`

**In plain words:** Tells you which part of the sky is on the meridian at Greenwich, in star time. You need it to find the hour angle of a body.

**Inputs:**
- `jd_ut1`: Julian day in UT1, in days. Within 365250 days of J2000.0.

**Result:** the mean sidereal time at Greenwich, in radians, from 0 up to 2 pi.

**It fails when:** `jd_ut1` is not a number, or it is more than 365250 days from J2000.0.

**Method:** It evaluates a polynomial in time that gives the angle of the Earth.

### `greenwichApparentSiderealTime`

`double greenwichApparentSiderealTime(double jdUt1, double jdTt)`

**In plain words:** Tells you the star time at Greenwich with the wobble of the axis included. Use it when you need the most exact answer.

**Inputs:**
- `jd_ut1`: Julian day in UT1, in days. Within 365250 days of J2000.0.
- `jd_tt`: the same instant in TT, in days. Within 365250 days of J2000.0.

**Result:** the apparent sidereal time at Greenwich, in radians, from 0 up to 2 pi.

**It fails when:** `jd_ut1` or `jd_tt` is not a number, or is more than 365250 days from J2000.0.

**Method:** It adds the effect of the nutation to the mean sidereal time.

### `angularSeparation`

`double angularSeparation(double ra1, double dec1, double ra2, double dec2)`

**In plain words:** Tells you how far apart two points on the sky are, as an angle. You need it to ask if two bodies are close.

**Inputs:**
- `ra1`, `ra2`: right ascensions of the two points, in radians. Any finite number.
- `dec1`, `dec2`: declinations of the two points, in radians. From -pi/2 to pi/2.

**Result:** the angle between the two points, in radians, from 0 to pi.

**It fails when:** an input is not a number, or a declination is outside -pi/2 to pi/2.

**Method:** It uses a formula of spherical trigonometry that stays exact for very small angles.

### `sunPosition`

`SunPosition sunPosition(double jdTt)`

**In plain words:** Tells you where the Sun is on the sky at a given time. You need it for sunrise, shadows and solar panels.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0.

**Result:** a `SunPosition` with `true_longitude`, `apparent_longitude`, `distance` (in astronomical units), `right_ascension` and `declination`. Angles are in radians. The error is about 0.01 degree.

**It fails when:** `jd_tt` is not a number, or it is more than 365250 days from J2000.0.

**Method:** It sums a short series for the orbit of the Earth and corrects the result for the wobble and for the speed of light.

### `moonPosition`

`MoonPosition moonPosition(double jdTt)`

**In plain words:** Tells you where the Moon is on the sky at a given time, and how far away it is. You need it for moonrise, eclipses and tides.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0.

**Result:** a `MoonPosition` with ecliptic `longitude`, `latitude` and `apparent_longitude`, `right_ascension`, `declination`, `parallax` (all in radians) and `distance` (in kilometres). The error is about 10 arcseconds.

**It fails when:** `jd_tt` is not a number, or it is more than 365250 days from J2000.0.

**Method:** It sums the terms of a shortened lunar series.

### `geocentricObserver`

`ObserverPosition geocentricObserver(double latitude, double heightM)`

**In plain words:** Tells you where an observer stands, as seen from the centre of the Earth. The Earth is a little flat, so this takes more than the latitude. You need it before `topocentric_equatorial`.

**Inputs:**
- `latitude`: geodetic latitude, in radians. From -pi/2 to pi/2.
- `height_m`: height above sea level, in metres. From -10000 to 100000.

**Result:** an `ObserverPosition` with `rho_sin` and `rho_cos`. They are lengths in units of the equatorial radius of the Earth.

**It fails when:** an input is not a number, `latitude` is outside -pi/2 to pi/2, or `height_m` is outside -10000 to 100000.

**Method:** It uses the flattened shape of the Earth to find the distances from the equator plane and from the polar axis.

### `topocentricEquatorial`

`Equatorial topocentricEquatorial(double rightAscension, double declination, double distanceKm, double latitude, double heightM, double localSiderealTime)`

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

**Method:** It subtracts the parallax shift that the position of the observer causes.

### `refractionFromApparent`

`double refractionFromApparent(double altitude, double pressureHpa, double temperatureC)`

**In plain words:** Tells you how much the air lifts a body that you see at a given height. Use it to find the true height from the height that you see.

**Inputs:**
- `altitude`: the height that you see above the horizon, in radians. From -2 degrees to pi/2.
- `pressure_hpa`: air pressure, in hectopascals. Zero or more.
- `temperature_c`: air temperature, in degrees Celsius. Above -273.

**Result:** the lift by the air, in radians.

**It fails when:** an input is not a number, `altitude` is outside its range, `pressure_hpa` is below 0, or `temperature_c` is not above -273.

**Method:** It uses an empirical formula for the bending of light, scaled for pressure and temperature.

### `refractionFromTrue`

`double refractionFromTrue(double altitude, double pressureHpa, double temperatureC)`

**In plain words:** Tells you how much the air lifts a body at a given true height. Use it to find the height that you will see from the true height.

**Inputs:**
- `altitude`: the true height above the horizon, in radians. From -2 degrees to pi/2.
- `pressure_hpa`: air pressure, in hectopascals. Zero or more.
- `temperature_c`: air temperature, in degrees Celsius. Above -273.

**Result:** the lift by the air, in radians.

**It fails when:** an input is not a number, `altitude` is outside its range, `pressure_hpa` is below 0, or `temperature_c` is not above -273.

**Method:** It uses an empirical formula for the bending of light, scaled for pressure and temperature.

### `riseTransitSet`

`DayEvents riseTransitSet(double jdUt1Start, double deltaT, double latitude, double longitude, Body body)`

**In plain words:** Finds when any body rises, crosses the meridian and sets in one day at one place. You need it for a body that the library has no ready function for. You give the body as a small function.

**Inputs:**
- `jd_ut1_start`: start of the day, as a UT1 Julian day. Within 365250 days of J2000.0.
- `delta_t`: TT minus UT1, in seconds. At most 1000000 in size.
- `latitude`: geodetic latitude, in radians. From -pi/2 to pi/2.
- `longitude`: longitude, in radians. East is positive. At most 2 pi in size.
- `body`: a function that gives a `BodyState` (right ascension, declination and the standard altitude of the event) for a TT time.

**Result:** a `DayEvents` with `rise`, `transit` and `set`. Each is a time or `None` when the event does not happen that day. `None` is not an error.

**It fails when:** an input is not a number or is outside its range. It also fails when `body` gives a value that is not finite or a declination above pi/2 in size, or when `body` itself fails.

**Method:** It samples the height of the body through the day and refines each crossing of the standard altitude.

### `sunRiseSet`

`DayEvents sunRiseSet(double jdUt1Start, double deltaT, double latitude, double longitude)`

**In plain words:** Tells you when the Sun rises, when it is highest and when it sets on a given day at a given place.

**Inputs:**
- `jd_ut1_start`: start of the day, as a UT1 Julian day. Within 365250 days of J2000.0.
- `delta_t`: TT minus UT1, in seconds. At most 1000000 in size.
- `latitude`: geodetic latitude, in radians. From -pi/2 to pi/2.
- `longitude`: longitude, in radians. East is positive. At most 2 pi in size.

**Result:** a `DayEvents` with `rise`, `transit` and `set` as UT1 Julian days. Near the poles, in polar day or night, `rise` and `set` can be `None`.

**It fails when:** an input is not a number or is outside its range, or the Sun position has no value.

**Method:** It calls `rise_transit_set` with the Sun and the standard altitude of -50 arcminutes.

### `sunTimes`

`SunTimes sunTimes(int year, int month, int day, double utcOffsetHours, double latitudeDeg, double longitudeDeg)`

**In plain words:** Gives sunrise, solar noon, sunset, all three twilights and day length for one local calendar day in one record.

**Inputs:**

- `year`, `month`, `day`: a real Gregorian date; the calendar accepts years -9999 to 9999, and the Sun model must also accept the date.
- `utcOffsetHours`: local time minus UTC, in hours, from -14 to 14.
- `latitudeDeg`: geodetic latitude in degrees, from -90 to 90; north is positive.
- `longitudeDeg`: longitude in degrees, from -180 to 180; east is positive.

**Result:** a `SunTimes` record with `sunrise()`, `noon()`, `sunset()`, `civilDawn()`, `civilDusk()`, `nauticalDawn()`, `nauticalDusk()`, `astronomicalDawn()` and `astronomicalDusk()` in local clock hours from 0 to 24. Each time has a matching integer flag, such as `hasSunrise()`: 1 means present, 0 means absent with a NaN time. `dayLength()` is hours with the Sun up during that clock day. `kind()` is 0 for normal, 1 for polar day or 2 for polar night. `deltaT()` is the TT minus UT1 estimate used, in seconds.

For example, `Sky.sunTimes(2026, 6, 21, 1.0, 51.5, -0.1)` gives sunrise near 4.717027 local hours and day length near 16.640268 hours. A missing event, such as astronomical dawn on that date, has a zero flag.

**It fails when:** the date does not exist, a floating-point input is NaN, infinite or outside its range, or the date is outside the Sun model. It throws `SkyException`; `field()` names the rejected C argument, such as `latitude_deg`.

**Method:** It calls the Rust whole-day function through C. That function joins the existing Sun rise/set and civil, nautical and astronomical twilight searches, converts their UT1 Julian days to local hours, and finds the time with the Sun up within the clock day.

### `twilight`

`DayEvents twilight(double jdUt1Start, double deltaT, double latitude, double longitude, int kind)`

**In plain words:** Tells you when the sky becomes light in the morning and dark in the evening. You choose how dark: civil, nautical or astronomical.

**Inputs:**
- `jd_ut1_start`: start of the day, as a UT1 Julian day. Within 365250 days of J2000.0.
- `delta_t`: TT minus UT1, in seconds. At most 1000000 in size.
- `latitude`: geodetic latitude, in radians. From -pi/2 to pi/2.
- `longitude`: longitude, in radians. East is positive. At most 2 pi in size.
- `kind`: `Civil` (Sun 6 degrees below the horizon), `Nautical` (12 degrees) or `Astronomical` (18 degrees).

**Result:** a `DayEvents`. `rise` is dawn, `transit` is solar noon and `set` is dusk. A missing event is `None`.

**It fails when:** an input is not a number or is outside its range, or the Sun position has no value.

**Method:** It calls `rise_transit_set` with the Sun, at the depression that you chose.

### `moonRiseSet`

`DayEvents moonRiseSet(double jdUt1Start, double deltaT, double latitude, double longitude)`

**In plain words:** Tells you when the Moon rises, when it is highest and when it sets on a given day at a given place. The Moon can rise late, so a day can have no moonrise.

**Inputs:**
- `jd_ut1_start`: start of the day, as a UT1 Julian day. Within 365250 days of J2000.0.
- `delta_t`: TT minus UT1, in seconds. At most 1000000 in size.
- `latitude`: geodetic latitude, in radians. From -pi/2 to pi/2.
- `longitude`: longitude, in radians. East is positive. At most 2 pi in size.

**Result:** a `DayEvents` with `rise`, `transit` and `set`. A missing event is `None`.

**It fails when:** an input is not a number or is outside its range, or the Moon state is not finite.

**Method:** It calls `rise_transit_set` with the position of the Moon.

### `phaseAngle`

`double phaseAngle(double elongation, double sunDistanceKm, double moonDistanceKm)`

**In plain words:** Tells you the angle Sun-Moon-Earth, seen from the Moon. It is small when the Moon looks full and large when it looks new.

**Inputs:**
- `elongation`: angle between the Sun and the Moon in the sky, in radians. From 0 to pi.
- `sun_distance_km`: distance from the Earth to the Sun, in kilometres. Above 0.
- `moon_distance_km`: distance from the Earth to the Moon, in kilometres. Above 0.

**Result:** the phase angle, in radians, from 0 to pi.

**It fails when:** an input is not a number, `elongation` is outside 0 to pi, or a distance is not above 0.

**Method:** It solves the triangle Earth-Moon-Sun.

### `illuminatedFraction`

`double illuminatedFraction(double phaseAngle)`

**In plain words:** Tells you how much of the Moon's face is lit, from 0 (dark) to 1 (fully lit). You need it to draw the Moon or to say how bright the night is.

**Inputs:**
- `phase_angle`: phase angle, in radians. From 0 to pi.

**Result:** the lit fraction, from 0 to 1.

**It fails when:** `phase_angle` is not a number, or it is outside 0 to pi.

**Method:** It evaluates (1 + cos of the phase angle) divided by 2.

### `brightLimbAngle`

`double brightLimbAngle(double sunRightAscension, double sunDeclination, double moonRightAscension, double moonDeclination)`

**In plain words:** Tells you which way the lit edge of the Moon points in the sky. You need it to draw the Moon with the right tilt.

**Inputs:**
- `sun_right_ascension`: right ascension of the Sun, in radians.
- `sun_declination`: declination of the Sun, in radians. From -pi/2 to pi/2.
- `moon_right_ascension`: right ascension of the Moon, in radians.
- `moon_declination`: declination of the Moon, in radians. From -pi/2 to pi/2.

**Result:** the angle of the lit edge, in radians. It is measured from the north point of the Moon to the east.

**It fails when:** an input is not a number, or a declination is outside -pi/2 to pi/2.

**Method:** It uses a formula of spherical trigonometry on the positions of the Sun and the Moon.

### `moonIllumination`

`MoonIllumination moonIllumination(double jdTt)`

**In plain words:** Tells you how lit the Moon is at a given time. It gives the elongation, the phase angle and the lit fraction in one call.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0.

**Result:** a `MoonIllumination` with `elongation`, `phase_angle` (both in radians) and `illuminated_fraction` (from 0 to 1).

**It fails when:** `jd_tt` is not a number, or it is more than 365250 days from J2000.0.

**Method:** It finds the Sun and the Moon with `sun_position` and `moon_position`, then it finds the phase from the angle between them.

### `nextMoonQuarter`

`MoonQuarter nextMoonQuarter(double jdTt)`

**In plain words:** Tells you the next new Moon, first quarter, full Moon or last quarter after a given time, and when it happens.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0. The search needs up to ten more days inside that range.

**Result:** a `MoonQuarter` with `quarter` (`New`, `FirstQuarter`, `Full` or `LastQuarter`) and `jd_tt`, the time of the event in TT.

**It fails when:** `jd_tt` is not a number, the search leaves the range, or the search finds no quarter in ten days.

**Method:** It steps forward in time and then bisects, which means it halves the search window, until the Moon and Sun longitudes have the angle of the quarter.

### `errorKind`

`SkyException.Kind errorKind(int code)` decodes a diagnostic C code to an enum.

### `errorKindName`

`String errorKindName(int code)` returns the C category name, such as `invalid_input`.

### `version`

`String version()` returns the native library version. It takes no input.

### `constellationAt`

`Constellation constellationAt(double rightAscension, double declination, double jdTt, double[] boundaries)`

Find the constellation label of a mean equatorial direction at jdTt (TT Julian days). Right ascension and declination are radians. Supply B1875 boundary rows as records or a flat double array. The direction is precessed to B1875. Return hasMatch and abbreviation; hasMatch is 0 when no row matches.

Result fields: `int hasMatch, String abbreviation`.

### `constellationAtB1875`

`Constellation constellationAtB1875(double rightAscension, double declination, double[] boundaries)`

Find the first matching boundary row for a B1875 direction. Right ascension and declination are radians. Supply boundary rows ordered north to south, with 0 <= raLow < raHigh <= 2 pi and decLow from -pi/2 to pi/2. Return hasMatch and abbreviation; an empty table gives no match.

Result fields: `int hasMatch, String abbreviation`.

### `localSolarEclipse`

`LocalEclipse localSolarEclipse(double jdTt, double deltaT, double latitude, double longitude, double heightM)`

Compute local solar eclipse circumstances from jdTt (TT Julian days). Supply delta T in seconds, observer latitude and longitude in radians, and heightM in metres. Return visibility flags, kind (0 partial, 1 annular, 2 total), maximum and contact times in TT days, Sun altitudes in radians, magnitude, and moonSunRatio. hasEclipse is 0 when there is no local eclipse; missing contacts are NaN.

Result fields: `int hasEclipse, int hasSecondContact, int hasThirdContact, int kind, double maximumJdTt, double maximumSunAltitude, double magnitude, double moonSunRatio, double firstContactJdTt, double firstContactSunAltitude, double secondContactJdTt, double secondContactSunAltitude, double thirdContactJdTt, double thirdContactSunAltitude, double fourthContactJdTt, double fourthContactSunAltitude`.

### `nextApsisKepler`

`ApsisEvent nextApsisKepler(double jdTt, int apsis, double epochJdTt, double meanAnomaly, double meanMotion, double semiMajorAxis, double eccentricity)`

Find a two-body orbit apsis after jdTt (TT Julian days). apsis is 0 for perihelion, 1 for aphelion. Supply epochJdTt in TT days, meanAnomaly in radians at that epoch, meanMotion in radians per day, semiMajorAxis in au, and dimensionless eccentricity in [0, 1). Return jdTt in TT days and distance in au.

Result fields: `double jdTt, double distance`.

### `nextApsisSearch`

`ApsisEvent nextApsisSearch(double jdTt, int apsis, double stepDays, Distance distance)`

Find a distance minimum or maximum after jdTt (TT Julian days). apsis is 0 for perihelion, 1 for aphelion. stepDays is positive days. The Distance callback returns au for a TT Julian day. Return jdTt in TT days and distance in au.

Result fields: `double jdTt, double distance`.

### `planetTransitSearch`

`Transit planetTransitSearch(double jdTtStart, double jdTtEnd, double sunRadiusKm, double planetRadiusKm, Position sun, Position planet)`

Find a planet crossing the Sun during [jdTtStart, jdTtEnd], TT Julian days. Supply Sun and planet radii in km and Position callbacks returning right ascension and declination in radians and distance in au. Return hasTransit, hasInterior, five contact times in TT days, and minSeparation in radians. Missing contacts are NaN.

Result fields: `int hasTransit, int hasInterior, double exteriorIngress, double interiorIngress, double greatest, double interiorEgress, double exteriorEgress, double minSeparation`.

### `dayOfYear`

`int dayOfYear(int year, int month, int day)`

**Inputs:** `year` (integer), `month`, `day` (integer).

**Result:** int, ordinal day 1 through 366.

### `gregorianEaster`

`Easter gregorianEaster(int year)`

**Inputs:** `year` (integer, 1583 through 9999).

**Result:** an `Easter` record with integer `month` and `day`.

Result fields: `int month, int day`.

### `dayOfWeek`

`int dayOfWeek(double jd)`

**Inputs:** `jd` (Julian days).

**Result:** int, Sunday = 0 through Saturday = 6.

### `jdFromUnix`

`double jdFromUnix(double seconds)`

**Inputs:** `seconds` (Unix, excluding leap seconds).

**Result:** double, Julian days.

### `moonTopocentric`

`Equatorial moonTopocentric(double jdUt1, double deltaT, double latitude, double longitude, double heightM)`

**Inputs:** `jd_ut1`, `delta_t`, `latitude`, `longitude`, `height_m` (m).

**Result:** `Equatorial`, rad.

Result fields: `double rightAscension, double declination`.

### `equationOfTime`

`double equationOfTime(double jdTt)`

**Inputs:** `jdTt`.

**Result:** double, rad, apparent minus mean solar time.

### `sunHourAngle`

`double sunHourAngle(double jdUt1, double deltaT, double longitude)`

**Inputs:** `jd_ut1`, `delta_t`, `longitude`.

**Result:** double, rad westward in [0, 2 pi).

### `sunHorizontal`

`Horizontal sunHorizontal(double jdUt1, double deltaT, double latitude, double longitude)`

**Inputs:** `jd_ut1`, `delta_t`, `latitude`, `longitude`.

**Result:** `Horizontal`, rad, no refraction.

Result fields: `double azimuth, double altitude`.

### `nextMoonApsis`

`MoonApsis nextMoonApsis(double jdTt)`

**Inputs:** `jdTt`.

**Result:** `MoonApsis`: int32 `perigee` flag (0/1), TT `jdTt`, `distance` in km.

Result fields: `int perigee, double jdTt, double distance`.

### `nextMoonNode`

`MoonNode nextMoonNode(double jdTt)`

**Inputs:** `jdTt`.

**Result:** `MoonNode`: int32 `ascending` flag (0/1), TT `jdTt`.

Result fields: `int ascending, double jdTt`.

### `nextLunarEclipse`

`LunarEclipse nextLunarEclipse(double jdTt)`

**Inputs:** `jdTt`.

**Result:** `LunarEclipse`: int32 `kind` (0 penumbral, 1 partial, 2 total), TT `jdTt`, `separation` in rad, `umbralMagnitude`, `penumbralMagnitude` in lunar diameters.

Result fields: `int kind, double jdTt, double separation, double umbralMagnitude, double penumbralMagnitude`.

### `nextSolarEclipse`

`SolarEclipse nextSolarEclipse(double jdTt)`

**Inputs:** `jdTt`.

**Result:** `SolarEclipse`: int32 `kind` (0 partial, 1 annular, 2 total), TT `jdTt`, `axisDistance` in Earth equatorial radii.

Result fields: `int kind, double jdTt, double axisDistance`.

### `nextSolarLongitude`

`double nextSolarLongitude(double jdTt, double longitude)`

**Inputs:** `jdTt`, `longitude`.

**Result:** double, TT days.

### `equinoxSolstice`

`double equinoxSolstice(int year, int k)`

**Inputs:** `year` (integer), `k` (uint32: 0 March, 1 June, 2 September, 3 December).

**Result:** double, TT days.

### `lunarShadowRadii`

`ShadowRadii lunarShadowRadii(double jdTt)`

**Inputs:** `jdTt`.

**Result:** a `ShadowRadii` record with `umbra` and `penumbra` in radians.

Result fields: `double umbra, double penumbra`.

### `parallacticAngle`

`double parallacticAngle(double hourAngle, double declination, double latitude)`

Find the angle of the vertical circle relative to the declination circle. Inputs are hour angle, declination and observer latitude in radians. Return radians.

### `unixFromJd`

`double unixFromJd(double jd)`

**Inputs:** `jd` (Unix calendar scale).

**Result:** double, Unix seconds.

### `moonHorizontal`

`Horizontal moonHorizontal(double jdUt1, double deltaT, double latitude, double longitude, double heightM)`

**Inputs:** `jd_ut1`, `delta_t`, `latitude`, `longitude`, `height_m` (m).

**Result:** `Horizontal`, rad, no refraction.

Result fields: `double azimuth, double altitude`.

### `equatorialToEcliptic`

`Ecliptic equatorialToEcliptic(double rightAscension, double declination, double obliquity)`

Convert right ascension and declination to ecliptic longitude and latitude. All inputs, including obliquity, and results are radians.

Result fields: `double longitude, double latitude`.

### `horizontalToEquatorial`

`HourAngleDeclination horizontalToEquatorial(double azimuth, double altitude, double latitude)`

Convert azimuth and altitude for an observer latitude to hour angle and declination. Inputs and results are radians.

Result fields: `double hourAngle, double declination`.

### `precessEquatorial`

`Equatorial precessEquatorial(double rightAscension, double declination, double jdTtFrom, double jdTtTo)`

Move right ascension and declination between mean equatorial epochs. Coordinates are radians; jdTtFrom and jdTtTo are TT Julian days. Return right ascension and declination in radians.

Result fields: `double rightAscension, double declination`.

### `equatorialToGalactic`

`Galactic equatorialToGalactic(double rightAscension, double declination)`

Convert J2000 mean equatorial right ascension and declination in radians to galactic longitude and latitude in radians.

Result fields: `double longitude, double latitude`.

### `galacticToEquatorial`

`Equatorial galacticToEquatorial(double longitude, double latitude)`

Convert galactic longitude and latitude in radians to J2000 mean equatorial right ascension and declination in radians.

Result fields: `double rightAscension, double declination`.

## Release notes

Version 0.1.2 adds the Java 22 FFM binding, typed results, error details,
callbacks, concurrent calls, and the full C function surface.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
