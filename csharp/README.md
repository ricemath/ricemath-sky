# ricemath-sky, for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-sky/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sky/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sky/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sky/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sky/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-sky/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-sky/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sky/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sky/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sky/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sky/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sky/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sky/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sky/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sky/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sky/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sky/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sky/blob/main/vb/README.md)

`ricemath-sky` is a library of astronomy math. It finds Sun and Moon positions,
rise and set times, twilight, Moon phases, eclipses, and calendar dates.
It needs no network or ephemeris file. The Sun model is accurate to about
0.01 degree; the Moon model to about 10 arcseconds.

The assembly is `RiceMath.Sky` (namespace `RiceMath.Sky`, target `net10.0`). It calls the
C library of ricemath-sky with source-generated P/Invoke. It needs no third-party package.

## Install

Build the library from the source. These steps work today:

```text
cargo build --release -p ricemath-sky-capi
dotnet build csharp/src/RiceMath.Sky.csproj -c Release
dotnet add reference csharp/src/RiceMath.Sky.csproj
```

Run the commands from the root of the repository. `dotnet add reference` runs in the folder of
your own project; give it the path of `RiceMath.Sky.csproj`. Then set the environment variable
`RICEMATH_SKY_LIB` to the full path of the C library that `cargo` built, in `target/release`.

When the package is on NuGet, this command installs it:

```text
dotnet add package RiceMath.Sky
```

The NuGet package holds the C library for these platforms, in `runtimes/<rid>/native`: linux-x64,
linux-arm64, osx-x64, osx-arm64 and win-x64. A platform that is not in this list needs a build of the C library from the repository. You install no
C library yourself.

The assembly needs the file `libricemath_sky_capi.so` (Linux), `libricemath_sky_capi.dylib`
(macOS) or `ricemath_sky_capi.dll` (Windows). It looks for the file in this order:

1. The file named by the environment variable `RICEMATH_SKY_LIB`.
2. The `runtimes/<os>-<arch>/native` folder of the package, or the folder of the assembly.
3. The system library search path.

When none works, the error message names `RICEMATH_SKY_LIB` and the expected file name.

## Example

Save this complete program as `Program.cs`:

```csharp
using System;
using System.Globalization;
using RiceMath.Sky;

double jd = Sky.JulianDay(2024, 6, 21.0);
double dt = Sky.DeltaT(2024.5);
double tt = Sky.TtFromUt1(jd, dt);
Console.WriteLine(string.Create(CultureInfo.InvariantCulture, $"JD UT1: {jd:F9}"));
Console.WriteLine(string.Create(CultureInfo.InvariantCulture, $"Delta T: {dt:F9} s"));
Console.WriteLine(string.Create(CultureInfo.InvariantCulture, $"JD TT: {tt:F9}"));
```

Output:

```text
JD UT1: 2460482.500000000
Delta T: 74.167962250 s
JD TT: 2460482.500858426
```

The same call in F#:

```fsharp
open RiceMath.Sky

let jd = Sky.JulianDay(2024, 6u, 21.0)
printfn "JD UT1: %.9f" jd
```

The same call in Visual Basic:

```vb
Imports RiceMath.Sky

Module Example
    Sub Main()
        Dim jd As Double = Sky.JulianDay(2024, 6UI, 21.0)
        Console.WriteLine("JD UT1: " & jd.ToString("F9", Globalization.CultureInfo.InvariantCulture))
    End Sub
End Module
```

## Batch calls

`Sky.MeanObliquityBatch`, `Sky.GreenwichMeanSiderealTimeBatch`,
`Sky.IlluminatedFractionBatch`, `Sky.TtFromUt1Batch` and `Sky.Ut1FromTtBatch`
take `ReadOnlySpan<double>` inputs, including arrays, and invoke the C batch
function once. The time conversions take two spans of equal length.
`BatchResult.Values` holds the entire output array, with NaN for invalid rows;
`Error` is null on success. Otherwise `Error` carries the native error and its
first invalid `Index` when bit 4 of `Set` is present. Length errors have no index.
Empty inputs return an empty array.

### `MeanObliquityBatch`

`Sky.MeanObliquityBatch(jdTt)` evaluates TT Julian days and returns obliquities in radians.

### `GreenwichMeanSiderealTimeBatch`

`Sky.GreenwichMeanSiderealTimeBatch(jdUt1)` evaluates UT1 Julian days and returns radians.

### `IlluminatedFractionBatch`

`Sky.IlluminatedFractionBatch(phaseAngle)` takes phase angles in radians and returns fractions.

### `TtFromUt1Batch`

`Sky.TtFromUt1Batch(jdUt1, deltaT)` converts UT1 Julian days with delta T in seconds.

### `Ut1FromTtBatch`

`Sky.Ut1FromTtBatch(jdTt, deltaT)` converts TT Julian days with delta T in seconds.

## Errors

A failed scalar call throws `SkyException`. No method returns a status number. The exception has
`Kind` (the enum `SkyErrorKind`), `Field` (the input that failed), `Reason`, `Code`, `Set`,
`Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue`. `Set` tells which of the last
five fields hold a value: 1 for `Expected`, 2 for `Found`, 4 for `Index`, 8 for
`ExpectedValue`, 16 for `FoundValue`.

```csharp
try
{
    Sky.JulianDay(2024, 13, 1.0);
}
catch (SkyException error)
{
    Console.WriteLine($"{error.Kind}: {error.Field}: {error.Reason}");
}
```

Output:

```text
InvalidInput: month: must be in 1 ..= 12
```

## Numbers with an uncertainty

Plain calls do not change: the same signature, the same result and the same error messages, and
no new package. This section is for readers who have a measured number and want the error of the
result. The plain call and the uncertain call, side by side:

| Plain | With an uncertainty |
|---|---|
| `Sky.DeltaT(2024.5)` | `Sky.DeltaT(new Measured(2024.5, 0.1))` |
| `Sky.JulianDay(2024, 6, 21.0)` | `Sky.JulianDay(2024, 6, new Measured(21.0, 0.01))` |

Replace each real input by one `Measured(value, stdDev)`, in the order of the plain call. The
integer inputs stay integers. `Measured.Exact(x)` is an exact input (standard deviation 0). The
method with the same name returns a `MeasuredResult`. Read `Value(output)`, `StdDev(output)` and
`Gradient(output)`; the value has the same bits as the plain call. A `stdDev` that is negative,
infinite or NaN throws `SkyException` that names `std_dev`.

```csharp
using System;
using System.Globalization;
using RiceMath.Sky;

double plain = Sky.DeltaT(2024.5);
MeasuredResult result = Sky.DeltaT(new Measured(2024.5, 0.1));
Console.WriteLine(string.Create(CultureInfo.InvariantCulture, $"Delta T: {plain:F6} s"));
Console.WriteLine(string.Create(CultureInfo.InvariantCulture,
    $"Delta T: {result.Value("value"):F6} s +/- {result.StdDev("value"):F6} s"));
```

Output:

```text
Delta T: 74.167962 s
Delta T: 74.167962 s +/- 0.059603 s
```

When an input is within 2 standard deviations of the edge of its range, the result is complete
and `Warnings` names the input. `ToString()` shows the warnings. A warning looks like this:

```csharp
MeasuredResult r = Sky.GeocentricObserver(new Measured(1.5707, 0.001), new Measured(100.0, 1.0));
Console.WriteLine(r.Warnings[0]);
```

Output:

```text
near_limit: latitude is within 2 standard deviations of a limit
```

An output that a jump of the formula leaves without a value has `IsAvailable(output)` false, and
reading it throws `SkyException` (kind `Unavailable`) with the reason. A call with no output left
throws the same exception. The method with the ending `Propagate` takes `ReadOnlySpan<double>`
values, standard deviations and an optional row-major correlation matrix (empty means independent
inputs). The code calls the `_propagate` functions of the C library. The plain calls above do not
change when you add this.

## Functions

Every function is a static method of `Sky`. Floating-point values are `double`. The C library
has no `float` form, so no method has a `float` overload. Angles are radians. A Julian day has
the time scale of the argument name. Delta T is in seconds. Moon and observer distances are in
km, Sun distances in au, heights in metres, pressure in hPa and temperature in degrees Celsius.
Longitude is positive east.

A result with several values is a `readonly record struct`, for example `Equatorial`. A flag
such as `HasRise` is a `bool`; an absent event has `false` and a NaN time. A boundary table is a
`ReadOnlySpan<ConstellationBoundary>`. A callback is a delegate (`BodyFunc`, `DistanceFunc`,
`PositionFunc`) that runs on the calling thread. When the delegate throws, the search stops and
the same exception is thrown again after the C call returns. The methods keep no state, so they
can run on many threads at once.

Functions that cannot be called from C#: none. Each function of the C library has a method.

### `CalendarDate`

`CalendarDate CalendarDate(double jd)`

**In plain words:** Turns a Julian day number back into a calendar date. You need it to show a result to a person.

**Inputs:**
- `jd`: Julian day, in days. It must give a year from -9999 to 9999.

**Result:** a `CalendarDate` with `year`, `month` and `day`. The day has the fraction of the day.

**It fails when:** `jd` is not a number, or it is outside the years -9999 to 9999.

**Method:** It reverses the day count of `julian_day`.

### `DeltaT`

`double DeltaT(double year)`

**In plain words:** Tells you how much the Earth's turning differs from a perfect clock in a given year. You need it for the time functions and for sunrise and moonrise.

**Inputs:**
- `year`: year with a fraction (2026.5 is the middle of 2026). From -9999 to 9999.

**Result:** Delta T, in seconds (TT minus UT1).

**It fails when:** `year` is not a number, or it is outside -9999 to 9999.

**Method:** It uses a fixed rule that is stated in the crate documentation. It is an estimate, and it is less sure for years far from today.

### `TtFromUt1`

`double TtFromUt1(double jdUt1, double deltaT)`

**In plain words:** Changes a time on the Earth-turning scale (UT1) to the smooth scale (TT). You need it when you have a clock time and a function asks for TT.

**Inputs:**
- `jd_ut1`: Julian day in UT1, in days.
- `delta_t`: TT minus UT1, in seconds. At most 1000000 in size.

**Result:** the Julian day in TT, in days.

**It fails when:** `jd_ut1` is not a number, or `delta_t` is not a number or is larger than 1000000 seconds in size.

**Method:** It adds `delta_t`, changed to days, to the Julian day.

### `Ut1FromTt`

`double Ut1FromTt(double jdTt, double deltaT)`

**In plain words:** Changes a time on the smooth scale (TT) to the Earth-turning scale (UT1). You need it to go back from an astronomy time to a clock time.

**Inputs:**
- `jd_tt`: Julian day in TT, in days.
- `delta_t`: TT minus UT1, in seconds. At most 1000000 in size.

**Result:** the Julian day in UT1, in days.

**It fails when:** `jd_tt` is not a number, or `delta_t` is not a number or is larger than 1000000 seconds in size.

**Method:** It subtracts `delta_t`, changed to days, from the Julian day.

### `MeanObliquity`

`double MeanObliquity(double jdTt)`

**In plain words:** Tells you the tilt of the Earth's axis at a given time. You need it to change between ecliptic and equatorial coordinates.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0.

**Result:** the mean tilt of the axis, in radians. It is about 0.409 radians.

**It fails when:** `jd_tt` is not a number, or it is more than 365250 days from J2000.0.

**Method:** It evaluates a polynomial in time that gives the slow change of the tilt.

### `Nutation`

`Nutation Nutation(double jdTt)`

**In plain words:** Tells you how much the Earth's axis wobbles at a given time. You need it when you want sky positions that are exact to a few arcseconds.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0.

**Result:** a `Nutation` with `longitude` and `obliquity`, both small angles in radians.

**It fails when:** `jd_tt` is not a number, or it is more than 365250 days from J2000.0.

**Method:** It adds the terms of a short series of the wobble.

### `EclipticToEquatorial`

`Equatorial EclipticToEquatorial(double longitude, double latitude, double obliquity)`

**In plain words:** Changes a place on the sky from ecliptic coordinates to right ascension and declination. You need it when a position comes as a longitude along the Sun's path.

**Inputs:**
- `longitude`: ecliptic longitude, in radians. Any finite number.
- `latitude`: ecliptic latitude, in radians. From -pi/2 to pi/2.
- `obliquity`: tilt of the axis, in radians. From -pi/2 to pi/2. Use `mean_obliquity`.

**Result:** an `Equatorial` with `right_ascension` (0 up to 2 pi) and `declination`, in radians.

**It fails when:** an input is not a number, `latitude` is outside -pi/2 to pi/2, or `obliquity` is outside -pi/2 to pi/2.

**Method:** It turns the coordinates about the axis by the angle of the tilt.

### `EquatorialToHorizontal`

`Horizontal EquatorialToHorizontal(double hourAngle, double declination, double latitude)`

**In plain words:** Tells you where in your own sky a body is: its compass direction and its height above the horizon. You need it to point a telescope or to know if a body is up.

**Inputs:**
- `hour_angle`: hour angle of the body, in radians. Any finite number.
- `declination`: declination of the body, in radians. From -pi/2 to pi/2.
- `latitude`: latitude of the observer, in radians. From -pi/2 to pi/2.

**Result:** a `Horizontal` with `azimuth` (0 up to 2 pi, from the north to the east) and `altitude`, in radians.

**It fails when:** an input is not a number, or `declination` or `latitude` is outside -pi/2 to pi/2.

**Method:** It turns the equatorial coordinates into the local frame of the observer with spherical trigonometry.

### `GreenwichMeanSiderealTime`

`double GreenwichMeanSiderealTime(double jdUt1)`

**In plain words:** Tells you which part of the sky is on the meridian at Greenwich, in star time. You need it to find the hour angle of a body.

**Inputs:**
- `jd_ut1`: Julian day in UT1, in days. Within 365250 days of J2000.0.

**Result:** the mean sidereal time at Greenwich, in radians, from 0 up to 2 pi.

**It fails when:** `jd_ut1` is not a number, or it is more than 365250 days from J2000.0.

**Method:** It evaluates a polynomial in time that gives the angle of the Earth.

### `GreenwichApparentSiderealTime`

`double GreenwichApparentSiderealTime(double jdUt1, double jdTt)`

**In plain words:** Tells you the star time at Greenwich with the wobble of the axis included. Use it when you need the most exact answer.

**Inputs:**
- `jd_ut1`: Julian day in UT1, in days. Within 365250 days of J2000.0.
- `jd_tt`: the same instant in TT, in days. Within 365250 days of J2000.0.

**Result:** the apparent sidereal time at Greenwich, in radians, from 0 up to 2 pi.

**It fails when:** `jd_ut1` or `jd_tt` is not a number, or is more than 365250 days from J2000.0.

**Method:** It adds the effect of the nutation to the mean sidereal time.

### `AngularSeparation`

`double AngularSeparation(double ra1, double dec1, double ra2, double dec2)`

**In plain words:** Tells you how far apart two points on the sky are, as an angle. You need it to ask if two bodies are close.

**Inputs:**
- `ra1`, `ra2`: right ascensions of the two points, in radians. Any finite number.
- `dec1`, `dec2`: declinations of the two points, in radians. From -pi/2 to pi/2.

**Result:** the angle between the two points, in radians, from 0 to pi.

**It fails when:** an input is not a number, or a declination is outside -pi/2 to pi/2.

**Method:** It uses a formula of spherical trigonometry that stays exact for very small angles.

### `SunPosition`

`SunPosition SunPosition(double jdTt)`

**In plain words:** Tells you where the Sun is on the sky at a given time. You need it for sunrise, shadows and solar panels.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0.

**Result:** a `SunPosition` with `true_longitude`, `apparent_longitude`, `distance` (in astronomical units), `right_ascension` and `declination`. Angles are in radians. The error is about 0.01 degree.

**It fails when:** `jd_tt` is not a number, or it is more than 365250 days from J2000.0.

**Method:** It sums a short series for the orbit of the Earth and corrects the result for the wobble and for the speed of light.

### `MoonPosition`

`MoonPosition MoonPosition(double jdTt)`

**In plain words:** Tells you where the Moon is on the sky at a given time, and how far away it is. You need it for moonrise, eclipses and tides.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0.

**Result:** a `MoonPosition` with ecliptic `longitude`, `latitude` and `apparent_longitude`, `right_ascension`, `declination`, `parallax` (all in radians) and `distance` (in kilometres). The error is about 10 arcseconds.

**It fails when:** `jd_tt` is not a number, or it is more than 365250 days from J2000.0.

**Method:** It sums the terms of a shortened lunar series.

### `GeocentricObserver`

`ObserverPosition GeocentricObserver(double latitude, double heightM)`

**In plain words:** Tells you where an observer stands, as seen from the centre of the Earth. The Earth is a little flat, so this takes more than the latitude. You need it before `topocentric_equatorial`.

**Inputs:**
- `latitude`: geodetic latitude, in radians. From -pi/2 to pi/2.
- `height_m`: height above sea level, in metres. From -10000 to 100000.

**Result:** an `ObserverPosition` with `rho_sin` and `rho_cos`. They are lengths in units of the equatorial radius of the Earth.

**It fails when:** an input is not a number, `latitude` is outside -pi/2 to pi/2, or `height_m` is outside -10000 to 100000.

**Method:** It uses the flattened shape of the Earth to find the distances from the equator plane and from the polar axis.

### `TopocentricEquatorial`

`Equatorial TopocentricEquatorial(double rightAscension, double declination, double distanceKm, double latitude, double heightM, double localSiderealTime)`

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

### `RefractionFromApparent`

`double RefractionFromApparent(double altitude, double pressureHpa, double temperatureC)`

**In plain words:** Tells you how much the air lifts a body that you see at a given height. Use it to find the true height from the height that you see.

**Inputs:**
- `altitude`: the height that you see above the horizon, in radians. From -2 degrees to pi/2.
- `pressure_hpa`: air pressure, in hectopascals. Zero or more.
- `temperature_c`: air temperature, in degrees Celsius. Above -273.

**Result:** the lift by the air, in radians.

**It fails when:** an input is not a number, `altitude` is outside its range, `pressure_hpa` is below 0, or `temperature_c` is not above -273.

**Method:** It uses an empirical formula for the bending of light, scaled for pressure and temperature.

### `PhaseAngle`

`double PhaseAngle(double elongation, double sunDistanceKm, double moonDistanceKm)`

**In plain words:** Tells you the angle Sun-Moon-Earth, seen from the Moon. It is small when the Moon looks full and large when it looks new.

**Inputs:**
- `elongation`: angle between the Sun and the Moon in the sky, in radians. From 0 to pi.
- `sun_distance_km`: distance from the Earth to the Sun, in kilometres. Above 0.
- `moon_distance_km`: distance from the Earth to the Moon, in kilometres. Above 0.

**Result:** the phase angle, in radians, from 0 to pi.

**It fails when:** an input is not a number, `elongation` is outside 0 to pi, or a distance is not above 0.

**Method:** It solves the triangle Earth-Moon-Sun.

### `IlluminatedFraction`

`double IlluminatedFraction(double phaseAngle)`

**In plain words:** Tells you how much of the Moon's face is lit, from 0 (dark) to 1 (fully lit). You need it to draw the Moon or to say how bright the night is.

**Inputs:**
- `phase_angle`: phase angle, in radians. From 0 to pi.

**Result:** the lit fraction, from 0 to 1.

**It fails when:** `phase_angle` is not a number, or it is outside 0 to pi.

**Method:** It evaluates (1 + cos of the phase angle) divided by 2.

### `BrightLimbAngle`

`double BrightLimbAngle(double sunRightAscension, double sunDeclination, double moonRightAscension, double moonDeclination)`

**In plain words:** Tells you which way the lit edge of the Moon points in the sky. You need it to draw the Moon with the right tilt.

**Inputs:**
- `sun_right_ascension`: right ascension of the Sun, in radians.
- `sun_declination`: declination of the Sun, in radians. From -pi/2 to pi/2.
- `moon_right_ascension`: right ascension of the Moon, in radians.
- `moon_declination`: declination of the Moon, in radians. From -pi/2 to pi/2.

**Result:** the angle of the lit edge, in radians. It is measured from the north point of the Moon to the east.

**It fails when:** an input is not a number, or a declination is outside -pi/2 to pi/2.

**Method:** It uses a formula of spherical trigonometry on the positions of the Sun and the Moon.

### `MoonIllumination`

`MoonIllumination MoonIllumination(double jdTt)`

**In plain words:** Tells you how lit the Moon is at a given time. It gives the elongation, the phase angle and the lit fraction in one call.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0.

**Result:** a `MoonIllumination` with `elongation`, `phase_angle` (both in radians) and `illuminated_fraction` (from 0 to 1).

**It fails when:** `jd_tt` is not a number, or it is more than 365250 days from J2000.0.

**Method:** It finds the Sun and the Moon with `sun_position` and `moon_position`, then it finds the phase from the angle between them.

### `NextMoonQuarter`

`MoonQuarter NextMoonQuarter(double jdTt)`

**In plain words:** Tells you the next new Moon, first quarter, full Moon or last quarter after a given time, and when it happens.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0. The search needs up to ten more days inside that range.

**Result:** a `MoonQuarter` with `quarter` (`New`, `FirstQuarter`, `Full` or `LastQuarter`) and `jd_tt`, the time of the event in TT.

**It fails when:** `jd_tt` is not a number, the search leaves the range, or the search finds no quarter in ten days.

**Method:** It steps forward in time and then bisects, which means it halves the search window, until the Moon and Sun longitudes have the angle of the quarter.

### `SunRiseSet`

`DayEvents SunRiseSet(double jdUt1Start, double deltaT, double latitude, double longitude)`

**In plain words:** Tells you when the Sun rises, when it is highest and when it sets on a given day at a given place.

**Inputs:**
- `jd_ut1_start`: start of the day, as a UT1 Julian day. Within 365250 days of J2000.0.
- `delta_t`: TT minus UT1, in seconds. At most 1000000 in size.
- `latitude`: geodetic latitude, in radians. From -pi/2 to pi/2.
- `longitude`: longitude, in radians. East is positive. At most 2 pi in size.

**Result:** a `DayEvents` with `rise`, `transit` and `set` as UT1 Julian days. Near the poles, in polar day or night, `rise` and `set` can be `None`.

**It fails when:** an input is not a number or is outside its range, or the Sun position has no value.

**Method:** It calls `rise_transit_set` with the Sun and the standard altitude of -50 arcminutes.

### `MoonRiseSet`

`DayEvents MoonRiseSet(double jdUt1Start, double deltaT, double latitude, double longitude)`

**In plain words:** Tells you when the Moon rises, when it is highest and when it sets on a given day at a given place. The Moon can rise late, so a day can have no moonrise.

**Inputs:**
- `jd_ut1_start`: start of the day, as a UT1 Julian day. Within 365250 days of J2000.0.
- `delta_t`: TT minus UT1, in seconds. At most 1000000 in size.
- `latitude`: geodetic latitude, in radians. From -pi/2 to pi/2.
- `longitude`: longitude, in radians. East is positive. At most 2 pi in size.

**Result:** a `DayEvents` with `rise`, `transit` and `set`. A missing event is `None`.

**It fails when:** an input is not a number or is outside its range, or the Moon state is not finite.

**Method:** It calls `rise_transit_set` with the position of the Moon.

### `Twilight`

`DayEvents Twilight(double jdUt1Start, double deltaT, double latitude, double longitude, int kind)`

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

### `SunTimes`

`SunTimes SunTimes(int year, int month, int day, double utcOffsetHours, double latitudeDeg, double longitudeDeg)`

**In plain words:** Gives sunrise, solar noon, sunset, the three kinds of dawn and dusk, and the length of the day for one date and place, in one record. In Rust it is `ricemath_sky::whole_task::sun_times`, not at the crate root. C, WebAssembly, Python, Go (`sky.SunTimes`), Perl (`sun_times`), R (`sun_times`) and MATLAB/Octave (`ricemath.sky.sun_times`) have it too. C, WebAssembly and Python take plain numbers: a caller with measured inputs uses `sun_rise_set_u` and `twilight_u`.

**Inputs:**
- `year`, `month`, `day`: a real calendar date.
- `utc_offset_hours`: the clock offset from UTC, with summer time in it (London in June: 1). From -14 to 14.
- `latitude_deg`: latitude in degrees, north positive. From -90 to 90.
- `longitude_deg`: longitude in degrees, east positive. From -180 to 180.

**Result:** a `SunTimes` with `sunrise`, `noon`, `sunset`, `civil_dawn`, `civil_dusk`, `nautical_dawn`, `nautical_dusk`, `astronomical_dawn` and `astronomical_dusk` as local clock hours from 0 to 24 (`None` when the event does not happen), `day_length` in hours, `kind` (`Normal`, `PolarDay` or `PolarNight`) and `delta_t` in seconds. `sun_times_u` takes a `Measured` latitude and longitude.

**It fails when:** the date does not exist, or an input is NaN, infinite or outside its range. The error names the argument.

**Method:** It calls `sun_rise_set` and `twilight` and changes the Julian days to local hours. UTC is used as UT1; the difference is less than 1 second.

### `RiseTransitSet`

`DayEvents RiseTransitSet(double jdUt1Start, double deltaT, double latitude, double longitude, BodyFunc body)`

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

### `ConstellationAt`

`Constellation ConstellationAt(double rightAscension, double declination, double jdTt, ReadOnlySpan<ConstellationBoundary> boundaries)`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `ConstellationAtB1875`

`Constellation ConstellationAtB1875(double rightAscension, double declination, ReadOnlySpan<ConstellationBoundary> boundaries)`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `LocalSolarEclipse`

`LocalEclipse LocalSolarEclipse(double jdTt, double deltaT, double latitude, double longitude, double heightM)`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `NextApsisKepler`

`ApsisEvent NextApsisKepler(double jdTt, int apsis, double epochJdTt, double meanAnomaly, double meanMotion, double semiMajorAxis, double eccentricity)`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `NextApsisSearch`

`ApsisEvent NextApsisSearch(double jdTt, int apsis, double stepDays, DistanceFunc distance)`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `PlanetTransitSearch`

`Transit PlanetTransitSearch(double jdTtStart, double jdTtEnd, double sunRadiusKm, double planetRadiusKm, PositionFunc sun, PositionFunc planet)`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `JulianDay`

`double JulianDay(int year, uint month, double day)`

**In plain words:** Turns a calendar date into a Julian day number. You need it when you want to do math with dates. Use it first, before most other functions.

**Inputs:**
- `year`: whole number, from -9999 to 9999. Year 0 is 1 BC.
- `month`: whole number, from 1 to 12.
- `day`: day of the month, with the fraction of the day after the decimal point (0.5 is noon). From 1 up to, but not including, the number of days in the month plus 1.

**Result:** the Julian day, as a number of days. It has the same time scale as the date that you gave.

**It fails when:** the year is outside -9999 to 9999, the month is outside 1 to 12, or the day is not a number or is outside the days of that month.

**Method:** It counts the days with the rules of the Gregorian calendar, which the library also uses for years before 1582.

### `DayOfYear`

`uint DayOfYear(int year, uint month, uint day)`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `GregorianEaster`

`Easter GregorianEaster(int year)`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `DayOfWeek`

`uint DayOfWeek(double jd)`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `JdFromUnix`

`double JdFromUnix(double seconds)`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `MoonTopocentric`

`Equatorial MoonTopocentric(double jdUt1, double deltaT, double latitude, double longitude, double heightM)`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `EquationOfTime`

`double EquationOfTime(double jdTt)`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `SunHourAngle`

`double SunHourAngle(double jdUt1, double deltaT, double longitude)`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `SunHorizontal`

`Horizontal SunHorizontal(double jdUt1, double deltaT, double latitude, double longitude)`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `NextMoonApsis`

`MoonApsis NextMoonApsis(double jdTt)`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `NextMoonNode`

`MoonNode NextMoonNode(double jdTt)`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `NextLunarEclipse`

`LunarEclipse NextLunarEclipse(double jdTt)`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `NextSolarEclipse`

`SolarEclipse NextSolarEclipse(double jdTt)`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `NextSolarLongitude`

`double NextSolarLongitude(double jdTt, double longitude)`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `EquinoxSolstice`

`double EquinoxSolstice(int year, uint k)`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `LunarShadowRadii`

`ShadowRadii LunarShadowRadii(double jdTt)`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `ParallacticAngle`

`double ParallacticAngle(double hourAngle, double declination, double latitude)`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `UnixFromJd`

`double UnixFromJd(double jd)`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `MoonHorizontal`

`Horizontal MoonHorizontal(double jdUt1, double deltaT, double latitude, double longitude, double heightM)`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `RefractionFromTrue`

`double RefractionFromTrue(double altitude, double pressureHpa, double temperatureC)`

**In plain words:** Tells you how much the air lifts a body at a given true height. Use it to find the height that you will see from the true height.

**Inputs:**
- `altitude`: the true height above the horizon, in radians. From -2 degrees to pi/2.
- `pressure_hpa`: air pressure, in hectopascals. Zero or more.
- `temperature_c`: air temperature, in degrees Celsius. Above -273.

**Result:** the lift by the air, in radians.

**It fails when:** an input is not a number, `altitude` is outside its range, `pressure_hpa` is below 0, or `temperature_c` is not above -273.

**Method:** It uses an empirical formula for the bending of light, scaled for pressure and temperature.

### `EquatorialToEcliptic`

`Ecliptic EquatorialToEcliptic(double rightAscension, double declination, double obliquity)`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `HorizontalToEquatorial`

`HourAngleDeclination HorizontalToEquatorial(double azimuth, double altitude, double latitude)`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `PrecessEquatorial`

`Equatorial PrecessEquatorial(double rightAscension, double declination, double jdTtFrom, double jdTtTo)`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `EquatorialToGalactic`

`Galactic EquatorialToGalactic(double rightAscension, double declination)`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `GalacticToEquatorial`

`Equatorial GalacticToEquatorial(double longitude, double latitude)`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `JulianDayPropagate`

Calls `rm_sky_julian_day_propagate` with spans of values and standard deviations and an optional correlation matrix. `JulianDay` with `Measured` arguments calls it.

### `SunPositionPropagate`

Calls `rm_sky_sun_position_propagate` with spans of values and standard deviations and an optional correlation matrix. `SunPosition` with `Measured` arguments calls it.

### `MoonIlluminationPropagate`

Calls `rm_sky_moon_illumination_propagate` with spans of values and standard deviations and an optional correlation matrix. `MoonIllumination` with `Measured` arguments calls it.

### `IlluminatedFractionPropagate`

Calls `rm_sky_illuminated_fraction_propagate` with spans of values and standard deviations and an optional correlation matrix. `IlluminatedFraction` with `Measured` arguments calls it.

### `AngularSeparationPropagate`

Calls `rm_sky_angular_separation_propagate` with spans of values and standard deviations and an optional correlation matrix. `AngularSeparation` with `Measured` arguments calls it.

### `DeltaTPropagate`

Calls `rm_sky_delta_t_propagate` with spans of values and standard deviations and an optional correlation matrix. `DeltaT` with `Measured` arguments calls it.

### `MeanObliquityPropagate`

Calls `rm_sky_mean_obliquity_propagate` with spans of values and standard deviations and an optional correlation matrix. `MeanObliquity` with `Measured` arguments calls it.

### `NutationPropagate`

Calls `rm_sky_nutation_propagate` with spans of values and standard deviations and an optional correlation matrix. `Nutation` with `Measured` arguments calls it.

### `EclipticToEquatorialPropagate`

Calls `rm_sky_ecliptic_to_equatorial_propagate` with spans of values and standard deviations and an optional correlation matrix. `EclipticToEquatorial` with `Measured` arguments calls it.

### `EquatorialToEclipticPropagate`

Calls `rm_sky_equatorial_to_ecliptic_propagate` with spans of values and standard deviations and an optional correlation matrix. `EquatorialToEcliptic` with `Measured` arguments calls it.

### `EquatorialToHorizontalPropagate`

Calls `rm_sky_equatorial_to_horizontal_propagate` with spans of values and standard deviations and an optional correlation matrix. `EquatorialToHorizontal` with `Measured` arguments calls it.

### `HorizontalToEquatorialPropagate`

Calls `rm_sky_horizontal_to_equatorial_propagate` with spans of values and standard deviations and an optional correlation matrix. `HorizontalToEquatorial` with `Measured` arguments calls it.

### `ParallacticAnglePropagate`

Calls `rm_sky_parallactic_angle_propagate` with spans of values and standard deviations and an optional correlation matrix. `ParallacticAngle` with `Measured` arguments calls it.

### `GreenwichMeanSiderealTimePropagate`

Calls `rm_sky_greenwich_mean_sidereal_time_propagate` with spans of values and standard deviations and an optional correlation matrix. `GreenwichMeanSiderealTime` with `Measured` arguments calls it.

### `GreenwichApparentSiderealTimePropagate`

Calls `rm_sky_greenwich_apparent_sidereal_time_propagate` with spans of values and standard deviations and an optional correlation matrix. `GreenwichApparentSiderealTime` with `Measured` arguments calls it.

### `PrecessEquatorialPropagate`

Calls `rm_sky_precess_equatorial_propagate` with spans of values and standard deviations and an optional correlation matrix. `PrecessEquatorial` with `Measured` arguments calls it.

### `EquatorialToGalacticPropagate`

Calls `rm_sky_equatorial_to_galactic_propagate` with spans of values and standard deviations and an optional correlation matrix. `EquatorialToGalactic` with `Measured` arguments calls it.

### `GalacticToEquatorialPropagate`

Calls `rm_sky_galactic_to_equatorial_propagate` with spans of values and standard deviations and an optional correlation matrix. `GalacticToEquatorial` with `Measured` arguments calls it.

### `PhaseAnglePropagate`

Calls `rm_sky_phase_angle_propagate` with spans of values and standard deviations and an optional correlation matrix. `PhaseAngle` with `Measured` arguments calls it.

### `BrightLimbAnglePropagate`

Calls `rm_sky_bright_limb_angle_propagate` with spans of values and standard deviations and an optional correlation matrix. `BrightLimbAngle` with `Measured` arguments calls it.

### `MoonTopocentricPropagate`

Calls `rm_sky_moon_topocentric_propagate` with spans of values and standard deviations and an optional correlation matrix. `MoonTopocentric` with `Measured` arguments calls it.

### `MoonHorizontalPropagate`

Calls `rm_sky_moon_horizontal_propagate` with spans of values and standard deviations and an optional correlation matrix. `MoonHorizontal` with `Measured` arguments calls it.

### `GeocentricObserverPropagate`

Calls `rm_sky_geocentric_observer_propagate` with spans of values and standard deviations and an optional correlation matrix. `GeocentricObserver` with `Measured` arguments calls it.

### `TopocentricEquatorialPropagate`

Calls `rm_sky_topocentric_equatorial_propagate` with spans of values and standard deviations and an optional correlation matrix. `TopocentricEquatorial` with `Measured` arguments calls it.

### `RefractionFromApparentPropagate`

Calls `rm_sky_refraction_from_apparent_propagate` with spans of values and standard deviations and an optional correlation matrix. `RefractionFromApparent` with `Measured` arguments calls it.

### `RefractionFromTruePropagate`

Calls `rm_sky_refraction_from_true_propagate` with spans of values and standard deviations and an optional correlation matrix. `RefractionFromTrue` with `Measured` arguments calls it.

### `EquationOfTimePropagate`

Calls `rm_sky_equation_of_time_propagate` with spans of values and standard deviations and an optional correlation matrix. `EquationOfTime` with `Measured` arguments calls it.

### `SunHourAnglePropagate`

Calls `rm_sky_sun_hour_angle_propagate` with spans of values and standard deviations and an optional correlation matrix. `SunHourAngle` with `Measured` arguments calls it.

### `SunHorizontalPropagate`

Calls `rm_sky_sun_horizontal_propagate` with spans of values and standard deviations and an optional correlation matrix. `SunHorizontal` with `Measured` arguments calls it.

### `TtFromUt1Propagate`

Calls `rm_sky_tt_from_ut1_propagate` with spans of values and standard deviations and an optional correlation matrix. `TtFromUt1` with `Measured` arguments calls it.

### `Ut1FromTtPropagate`

Calls `rm_sky_ut1_from_tt_propagate` with spans of values and standard deviations and an optional correlation matrix. `Ut1FromTt` with `Measured` arguments calls it.

### `JdFromUnixPropagate`

Calls `rm_sky_jd_from_unix_propagate` with spans of values and standard deviations and an optional correlation matrix. `JdFromUnix` with `Measured` arguments calls it.

### `UnixFromJdPropagate`

Calls `rm_sky_unix_from_jd_propagate` with spans of values and standard deviations and an optional correlation matrix. `UnixFromJd` with `Measured` arguments calls it.

### `MoonPositionPropagate`

Calls `rm_sky_moon_position_propagate` with spans of values and standard deviations and an optional correlation matrix. `MoonPosition` with `Measured` arguments calls it.

### `LunarShadowRadiiPropagate`

Calls `rm_sky_lunar_shadow_radii_propagate` with spans of values and standard deviations and an optional correlation matrix. `LunarShadowRadii` with `Measured` arguments calls it.

### `NextMoonQuarterPropagate`

Calls `rm_sky_next_moon_quarter_propagate` with spans of values and standard deviations and an optional correlation matrix. `NextMoonQuarter` with `Measured` arguments calls it.

### `NextMoonApsisPropagate`

Calls `rm_sky_next_moon_apsis_propagate` with spans of values and standard deviations and an optional correlation matrix. `NextMoonApsis` with `Measured` arguments calls it.

### `NextMoonNodePropagate`

Calls `rm_sky_next_moon_node_propagate` with spans of values and standard deviations and an optional correlation matrix. `NextMoonNode` with `Measured` arguments calls it.

### `NextLunarEclipsePropagate`

Calls `rm_sky_next_lunar_eclipse_propagate` with spans of values and standard deviations and an optional correlation matrix. `NextLunarEclipse` with `Measured` arguments calls it.

### `NextSolarEclipsePropagate`

Calls `rm_sky_next_solar_eclipse_propagate` with spans of values and standard deviations and an optional correlation matrix. `NextSolarEclipse` with `Measured` arguments calls it.

### `NextSolarLongitudePropagate`

Calls `rm_sky_next_solar_longitude_propagate` with spans of values and standard deviations and an optional correlation matrix. `NextSolarLongitude` with `Measured` arguments calls it.

### `NextApsisKeplerPropagate`

Calls `rm_sky_next_apsis_kepler_propagate` with spans of values and standard deviations and an optional correlation matrix. `NextApsisKepler` with `Measured` arguments calls it.

### `ErrorKind`

Gives the kind of error for a diagnostic code.

### `ErrorKindName`

Gives the name of an error kind.

### `Version`

Gives the version text of the C library.

Not in this language: none.

## Release notes

Version 0.1.2 adds the C# and .NET binding with typed results, error details, callbacks and
concurrent calls over the full C function surface.

Source: https://github.com/ricemath/ricemath-sky/tree/main/csharp

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
