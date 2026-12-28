# ricemath-sky, for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-sky/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sky/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sky/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sky/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sky/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-sky/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-sky/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sky/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sky/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sky/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sky/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sky/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sky/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sky/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sky/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sky/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sky/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sky/blob/main/vb/README.md)

`ricemath-sky` is a library of astronomy math. It finds Sun and Moon positions,
rise and set times, twilight, Moon phases, eclipses, and calendar dates.
It needs no network or ephemeris file. The Sun model is accurate to about
0.01 degree; the Moon model to about 10 arcseconds.

This page is for VB.NET on .NET 10 or newer. A Visual Basic program calls the assembly
`RiceMath.Sky` of the C# package, the same assembly that the page
[C# and .NET](https://github.com/ricemath/ricemath-sky/blob/main/csharp/README.md) describes.
VBA in Office is not covered. For Excel, use the page
[Excel](https://github.com/ricemath/ricemath-sky/blob/main/docs/excel.md).

## Install

Build the library from the source. Run the commands from the root of the repository:

```text
cargo build --release -p ricemath-sky-capi
dotnet build csharp/src/RiceMath.Sky.csproj -c Release
```

Add a project reference to `csharp/src/RiceMath.Sky.csproj` in your `.vbproj` file. Use the
path from your project to that file:

```xml
<ItemGroup>
  <ProjectReference Include="../csharp/src/RiceMath.Sky.csproj" />
</ItemGroup>
```

Then set the environment variable `RICEMATH_SKY_LIB` to the full path of the C library that
`cargo` built. On Linux the file is `target/release/libricemath_sky_capi.so`. On macOS it is
`libricemath_sky_capi.dylib`, and on Windows `ricemath_sky_capi.dll`. When the file is not
found, the error message names `RICEMATH_SKY_LIB` and the expected file name.

## Example

Save this complete program as `Program.vb`:

```vb
Imports System
Imports System.Globalization
Imports RiceMath.Sky

Module Example
    Sub Main()
        Dim jd As Double = Sky.JulianDay(2024, 6UI, 21.0)
        Dim dt As Double = Sky.DeltaT(2024.5)
        Dim tt As Double = Sky.TtFromUt1(jd, dt)
        Dim inv As CultureInfo = CultureInfo.InvariantCulture
        Console.WriteLine("JD UT1: " & jd.ToString("F9", inv))
        Console.WriteLine("Delta T: " & dt.ToString("F9", inv) & " s")
        Console.WriteLine("JD TT: " & tt.ToString("F9", inv))
    End Sub
End Module
```

Output:

```text
JD UT1: 2460482.500000000
Delta T: 74.167962250 s
JD TT: 2460482.500858426
```

## Errors

A failed call throws `SkyException`. No method returns a status number. The exception has
`Kind` (the enum `SkyErrorKind`), `Field` (the input that failed), `Reason`, `Code`, `Set`,
`Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue`. `Set` tells which of the last
five fields hold a value: 1 for `Expected`, 2 for `Found`, 4 for `Index`, 8 for
`ExpectedValue`, 16 for `FoundValue`.

```vb
Imports System
Imports RiceMath.Sky

Module Errors
    Sub Main()
        Try
            Sky.JulianDay(2024, 13UI, 1.0)
        Catch ex As SkyException
            Console.WriteLine(ex.Kind.ToString() & ": " & ex.Field & ": " & ex.Reason)
        End Try
    End Sub
End Module
```

Output:

```text
InvalidInput: month: must be in 1 ..= 12
```

## Numbers with an uncertainty

Plain calls do not change. This section is for readers who have a measured number and want the
error of the result. Replace each real input by one `New Measured(value, stdDev)`, in the order
of the plain call. The integer inputs stay integers. `Measured.Exact(x)` is an exact input
(standard deviation 0). The method with the same name returns a `MeasuredResult`. Read
`Value(output)`, `StdDev(output)` and `Gradient(output)`; the value has the same bits as the
plain call. A `stdDev` that is negative, infinite or NaN throws `SkyException` that names
`std_dev`.

```vb
Imports System
Imports System.Globalization
Imports RiceMath.Sky

Module Uncertain
    Sub Main()
        Dim inv As CultureInfo = CultureInfo.InvariantCulture
        Dim plain As Double = Sky.DeltaT(2024.5)
        Dim result As MeasuredResult = Sky.DeltaT(New Measured(2024.5, 0.1))
        Console.WriteLine("Delta T: " & plain.ToString("F6", inv) & " s")
        Console.WriteLine("Delta T: " & result.Value("value").ToString("F6", inv) &
                          " s +/- " & result.StdDev("value").ToString("F6", inv) & " s")
    End Sub
End Module
```

Output:

```text
Delta T: 74.167962 s
Delta T: 74.167962 s +/- 0.059603 s
```

When an input is within 2 standard deviations of the edge of its range, the result is complete
and `Warnings` names the input. `ToString()` shows the warnings. A warning looks like this:

```text
near_limit: latitude is within 2 standard deviations of a limit
```

An output that a jump of the formula leaves without a value has `IsAvailable(output)` false, and
reading it throws `SkyException` (kind `Unavailable`) with the reason.

## Functions

Every function is a shared method of `Sky`. Floating-point values are `Double`. A `Single`
value widens to `Double` when you pass it. Angles are radians. A Julian day has the time scale
of the argument name. Delta T is in seconds. Moon and observer distances are in km, Sun
distances in au, heights in metres, pressure in hPa and temperature in degrees Celsius.
Longitude is positive east.

A result with several values is a structure, for example `Equatorial`. A flag such as `HasRise`
is a `Boolean`; an absent event has `False` and a NaN time. A boundary table is an array of
`ConstellationBoundary`. A callback is a delegate (`BodyFunc`, `DistanceFunc`, `PositionFunc`)
that runs on the calling thread. Use `AddressOf` or a lambda. When the delegate throws, the
search stops and the same exception is thrown again after the C call returns.

Functions that cannot be called from Visual Basic: none. Each function of the C library has a
method.

| Function | What it does |
|---|---|
| `CalendarDate` | Turns a Julian day number back into a calendar date. |
| `DeltaT` | Tells you how much the Earth's turning differs from a perfect clock in a given year. |
| `TtFromUt1` | Changes a time on the Earth-turning scale (UT1) to the smooth scale (TT). |
| `Ut1FromTt` | Changes a time on the smooth scale (TT) to the Earth-turning scale (UT1). |
| `MeanObliquity` | Tells you the tilt of the Earth's axis at a given time. |
| `Nutation` | Tells you how much the Earth's axis wobbles at a given time. |
| `EclipticToEquatorial` | Changes a place on the sky from ecliptic coordinates to right ascension and declination. |
| `EquatorialToHorizontal` | Tells you where in your own sky a body is: its compass direction and its height above the horizon. |
| `GreenwichMeanSiderealTime` | Tells you which part of the sky is on the meridian at Greenwich, in star time. |
| `GreenwichApparentSiderealTime` | Tells you the star time at Greenwich with the wobble of the axis included. |
| `AngularSeparation` | Tells you how far apart two points on the sky are, as an angle. |
| `SunPosition` | Tells you where the Sun is on the sky at a given time. |
| `MoonPosition` | Tells you where the Moon is on the sky at a given time, and how far away it is. |
| `GeocentricObserver` | Tells you where an observer stands, as seen from the centre of the Earth. |
| `TopocentricEquatorial` | Tells you where a near body, such as the Moon, appears from your place, and not from the centre of the Earth. |
| `RefractionFromApparent` | Tells you how much the air lifts a body that you see at a given height. |
| `PhaseAngle` | Tells you the angle Sun-Moon-Earth, seen from the Moon. |
| `IlluminatedFraction` | Tells you how much of the Moon's face is lit, from 0 (dark) to 1 (fully lit). |
| `BrightLimbAngle` | Tells you which way the lit edge of the Moon points in the sky. |
| `MoonIllumination` | Tells you how lit the Moon is at a given time. |
| `NextMoonQuarter` | Tells you the next new Moon, first quarter, full Moon or last quarter after a given time, and when it happens. |
| `SunRiseSet` | Tells you when the Sun rises, when it is highest and when it sets on a given day at a given place. |
| `MoonRiseSet` | Tells you when the Moon rises, when it is highest and when it sets on a given day at a given place. |
| `Twilight` | Tells you when the sky becomes light in the morning and dark in the evening. |
| `SunTimes` | Gives sunrise, solar noon, sunset, the three kinds of dawn and dusk, and the length of the day for one date and place, in one record. |
| `RiseTransitSet` | Finds when any body rises, crosses the meridian and sets in one day at one place. |
| `ConstellationAt` | Tells you which constellation a place on the sky is in, at a given time. |
| `ConstellationAtB1875` | Tells you which constellation a place on the sky is in, using the star positions of the year 1875. |
| `LocalSolarEclipse` | Gives the times and the size of a solar eclipse as seen from one place on Earth. |
| `NextApsisKepler` | Tells you when a body on a simple orbit next reaches its closest or farthest point from the Sun. |
| `NextApsisSearch` | Finds when a planet or other body next reaches its closest or farthest point from the Sun, by searching its distance. |
| `PlanetTransitSearch` | Finds when a planet passes in front of the Sun, as seen from the Earth, in a given time window. |
| `JulianDay` | Turns a calendar date into a Julian day number. |
| `DayOfYear` | Tells you the day number of a date within its year, from 1 to 366. |
| `GregorianEaster` | Gives the date of Easter Sunday in a given year, by the Gregorian calendar rule. |
| `DayOfWeek` | Tells you the day of the week for a Julian day number, with Sunday as 0 and Saturday as 6. |
| `JdFromUnix` | Turns Unix seconds, counted from midnight on 1970-01-01, into a Julian day number. |
| `MoonTopocentric` | Tells you where the Moon appears from a place on Earth, as right ascension and declination. |
| `EquationOfTime` | Tells you the difference between apparent solar time and mean solar time at a given time. |
| `SunHourAngle` | Tells you how far the Sun has moved west of the meridian at a given place and time. |
| `SunHorizontal` | Tells you where the Sun is in your own sky at a given place and time: its compass direction and its height above the horizon. |
| `NextMoonApsis` | Tells you when the Moon is next closest to or farthest from the Earth. |
| `NextMoonNode` | Tells you when the Moon next crosses the plane of the Earth's orbit, going north or going south. |
| `NextLunarEclipse` | Tells you when the next lunar eclipse happens after a given time, and how big it is. |
| `NextSolarEclipse` | Tells you when the next solar eclipse happens after a given time, and how big it is. |
| `NextSolarLongitude` | Tells you when the Sun next reaches a given position along the ecliptic, after a given time. |
| `EquinoxSolstice` | Tells you when an equinox or a solstice happens in a given year. |
| `LunarShadowRadii` | Tells you how wide the Earth's shadow is at the distance of the Moon. |
| `ParallacticAngle` | Tells you the angle of a body's sky direction from the vertical, as seen from your place. |
| `UnixFromJd` | Turns a Julian day number into Unix seconds, counted from midnight on 1970-01-01. |
| `MoonHorizontal` | Tells you where the Moon is in your own sky at a given place and time: its compass direction and its height above the horizon. |
| `RefractionFromTrue` | Tells you how much the air lifts a body at a given true height. |
| `EquatorialToEcliptic` | Changes a place on the sky from right ascension and declination to ecliptic coordinates. |
| `HorizontalToEquatorial` | Changes a place on the sky from compass direction and height above the horizon to hour angle and declination. |
| `PrecessEquatorial` | Moves a place on the sky from the star positions of one date to those of another date. |
| `EquatorialToGalactic` | Changes a place on the sky from right ascension and declination to galactic coordinates. |
| `GalacticToEquatorial` | Changes a place on the sky from galactic coordinates to right ascension and declination. |
| `JulianDayPropagate` | Calls `rm_sky_julian_day_propagate` with spans of values and standard deviations and an optional correlation matrix. `JulianDay` with `Measured` arguments calls it. |
| `SunPositionPropagate` | Calls `rm_sky_sun_position_propagate` with spans of values and standard deviations and an optional correlation matrix. `SunPosition` with `Measured` arguments calls it. |
| `MoonIlluminationPropagate` | Calls `rm_sky_moon_illumination_propagate` with spans of values and standard deviations and an optional correlation matrix. `MoonIllumination` with `Measured` arguments calls it. |
| `IlluminatedFractionPropagate` | Calls `rm_sky_illuminated_fraction_propagate` with spans of values and standard deviations and an optional correlation matrix. `IlluminatedFraction` with `Measured` arguments calls it. |
| `AngularSeparationPropagate` | Calls `rm_sky_angular_separation_propagate` with spans of values and standard deviations and an optional correlation matrix. `AngularSeparation` with `Measured` arguments calls it. |
| `DeltaTPropagate` | Calls `rm_sky_delta_t_propagate` with spans of values and standard deviations and an optional correlation matrix. `DeltaT` with `Measured` arguments calls it. |
| `MeanObliquityPropagate` | Calls `rm_sky_mean_obliquity_propagate` with spans of values and standard deviations and an optional correlation matrix. `MeanObliquity` with `Measured` arguments calls it. |
| `NutationPropagate` | Calls `rm_sky_nutation_propagate` with spans of values and standard deviations and an optional correlation matrix. `Nutation` with `Measured` arguments calls it. |
| `EclipticToEquatorialPropagate` | Calls `rm_sky_ecliptic_to_equatorial_propagate` with spans of values and standard deviations and an optional correlation matrix. `EclipticToEquatorial` with `Measured` arguments calls it. |
| `EquatorialToEclipticPropagate` | Calls `rm_sky_equatorial_to_ecliptic_propagate` with spans of values and standard deviations and an optional correlation matrix. `EquatorialToEcliptic` with `Measured` arguments calls it. |
| `EquatorialToHorizontalPropagate` | Calls `rm_sky_equatorial_to_horizontal_propagate` with spans of values and standard deviations and an optional correlation matrix. `EquatorialToHorizontal` with `Measured` arguments calls it. |
| `HorizontalToEquatorialPropagate` | Calls `rm_sky_horizontal_to_equatorial_propagate` with spans of values and standard deviations and an optional correlation matrix. `HorizontalToEquatorial` with `Measured` arguments calls it. |
| `ParallacticAnglePropagate` | Calls `rm_sky_parallactic_angle_propagate` with spans of values and standard deviations and an optional correlation matrix. `ParallacticAngle` with `Measured` arguments calls it. |
| `GreenwichMeanSiderealTimePropagate` | Calls `rm_sky_greenwich_mean_sidereal_time_propagate` with spans of values and standard deviations and an optional correlation matrix. `GreenwichMeanSiderealTime` with `Measured` arguments calls it. |
| `GreenwichApparentSiderealTimePropagate` | Calls `rm_sky_greenwich_apparent_sidereal_time_propagate` with spans of values and standard deviations and an optional correlation matrix. `GreenwichApparentSiderealTime` with `Measured` arguments calls it. |
| `PrecessEquatorialPropagate` | Calls `rm_sky_precess_equatorial_propagate` with spans of values and standard deviations and an optional correlation matrix. `PrecessEquatorial` with `Measured` arguments calls it. |
| `EquatorialToGalacticPropagate` | Calls `rm_sky_equatorial_to_galactic_propagate` with spans of values and standard deviations and an optional correlation matrix. `EquatorialToGalactic` with `Measured` arguments calls it. |
| `GalacticToEquatorialPropagate` | Calls `rm_sky_galactic_to_equatorial_propagate` with spans of values and standard deviations and an optional correlation matrix. `GalacticToEquatorial` with `Measured` arguments calls it. |
| `PhaseAnglePropagate` | Calls `rm_sky_phase_angle_propagate` with spans of values and standard deviations and an optional correlation matrix. `PhaseAngle` with `Measured` arguments calls it. |
| `BrightLimbAnglePropagate` | Calls `rm_sky_bright_limb_angle_propagate` with spans of values and standard deviations and an optional correlation matrix. `BrightLimbAngle` with `Measured` arguments calls it. |
| `MoonTopocentricPropagate` | Calls `rm_sky_moon_topocentric_propagate` with spans of values and standard deviations and an optional correlation matrix. `MoonTopocentric` with `Measured` arguments calls it. |
| `MoonHorizontalPropagate` | Calls `rm_sky_moon_horizontal_propagate` with spans of values and standard deviations and an optional correlation matrix. `MoonHorizontal` with `Measured` arguments calls it. |
| `GeocentricObserverPropagate` | Calls `rm_sky_geocentric_observer_propagate` with spans of values and standard deviations and an optional correlation matrix. `GeocentricObserver` with `Measured` arguments calls it. |
| `TopocentricEquatorialPropagate` | Calls `rm_sky_topocentric_equatorial_propagate` with spans of values and standard deviations and an optional correlation matrix. `TopocentricEquatorial` with `Measured` arguments calls it. |
| `RefractionFromApparentPropagate` | Calls `rm_sky_refraction_from_apparent_propagate` with spans of values and standard deviations and an optional correlation matrix. `RefractionFromApparent` with `Measured` arguments calls it. |
| `RefractionFromTruePropagate` | Calls `rm_sky_refraction_from_true_propagate` with spans of values and standard deviations and an optional correlation matrix. `RefractionFromTrue` with `Measured` arguments calls it. |
| `EquationOfTimePropagate` | Calls `rm_sky_equation_of_time_propagate` with spans of values and standard deviations and an optional correlation matrix. `EquationOfTime` with `Measured` arguments calls it. |
| `SunHourAnglePropagate` | Calls `rm_sky_sun_hour_angle_propagate` with spans of values and standard deviations and an optional correlation matrix. `SunHourAngle` with `Measured` arguments calls it. |
| `SunHorizontalPropagate` | Calls `rm_sky_sun_horizontal_propagate` with spans of values and standard deviations and an optional correlation matrix. `SunHorizontal` with `Measured` arguments calls it. |
| `TtFromUt1Propagate` | Calls `rm_sky_tt_from_ut1_propagate` with spans of values and standard deviations and an optional correlation matrix. `TtFromUt1` with `Measured` arguments calls it. |
| `Ut1FromTtPropagate` | Calls `rm_sky_ut1_from_tt_propagate` with spans of values and standard deviations and an optional correlation matrix. `Ut1FromTt` with `Measured` arguments calls it. |
| `JdFromUnixPropagate` | Calls `rm_sky_jd_from_unix_propagate` with spans of values and standard deviations and an optional correlation matrix. `JdFromUnix` with `Measured` arguments calls it. |
| `UnixFromJdPropagate` | Calls `rm_sky_unix_from_jd_propagate` with spans of values and standard deviations and an optional correlation matrix. `UnixFromJd` with `Measured` arguments calls it. |
| `MoonPositionPropagate` | Calls `rm_sky_moon_position_propagate` with spans of values and standard deviations and an optional correlation matrix. `MoonPosition` with `Measured` arguments calls it. |
| `LunarShadowRadiiPropagate` | Calls `rm_sky_lunar_shadow_radii_propagate` with spans of values and standard deviations and an optional correlation matrix. `LunarShadowRadii` with `Measured` arguments calls it. |
| `NextMoonQuarterPropagate` | Calls `rm_sky_next_moon_quarter_propagate` with spans of values and standard deviations and an optional correlation matrix. `NextMoonQuarter` with `Measured` arguments calls it. |
| `NextMoonApsisPropagate` | Calls `rm_sky_next_moon_apsis_propagate` with spans of values and standard deviations and an optional correlation matrix. `NextMoonApsis` with `Measured` arguments calls it. |
| `NextMoonNodePropagate` | Calls `rm_sky_next_moon_node_propagate` with spans of values and standard deviations and an optional correlation matrix. `NextMoonNode` with `Measured` arguments calls it. |
| `NextLunarEclipsePropagate` | Calls `rm_sky_next_lunar_eclipse_propagate` with spans of values and standard deviations and an optional correlation matrix. `NextLunarEclipse` with `Measured` arguments calls it. |
| `NextSolarEclipsePropagate` | Calls `rm_sky_next_solar_eclipse_propagate` with spans of values and standard deviations and an optional correlation matrix. `NextSolarEclipse` with `Measured` arguments calls it. |
| `NextSolarLongitudePropagate` | Calls `rm_sky_next_solar_longitude_propagate` with spans of values and standard deviations and an optional correlation matrix. `NextSolarLongitude` with `Measured` arguments calls it. |
| `NextApsisKeplerPropagate` | Calls `rm_sky_next_apsis_kepler_propagate` with spans of values and standard deviations and an optional correlation matrix. `NextApsisKepler` with `Measured` arguments calls it. |
| `rm_sky_error_kind` | Gives the kind of error for a diagnostic code. |
| `rm_sky_error_kind_name` | Gives the name of an error kind. |
| `rm_sky_version` | Gives the version text of the C library. |

### `CalendarDate`

`Function CalendarDate(jd As Double) As CalendarDate`

**In plain words:** Turns a Julian day number back into a calendar date. You need it to show a result to a person.

**Inputs:**
- `jd`: Julian day, in days. It must give a year from -9999 to 9999.

**Result:** a `CalendarDate` with `year`, `month` and `day`. The day has the fraction of the day.

**It fails when:** `jd` is not a number, or it is outside the years -9999 to 9999.

**Method:** It reverses the day count of `julian_day`.

### `DeltaT`

`Function DeltaT(year As Double) As Double`

**In plain words:** Tells you how much the Earth's turning differs from a perfect clock in a given year. You need it for the time functions and for sunrise and moonrise.

**Inputs:**
- `year`: year with a fraction (2026.5 is the middle of 2026). From -9999 to 9999.

**Result:** Delta T, in seconds (TT minus UT1).

**It fails when:** `year` is not a number, or it is outside -9999 to 9999.

**Method:** It uses a fixed rule that is stated in the crate documentation. It is an estimate, and it is less sure for years far from today.

### `TtFromUt1`

`Function TtFromUt1(jdUt1 As Double, deltaT As Double) As Double`

**In plain words:** Changes a time on the Earth-turning scale (UT1) to the smooth scale (TT). You need it when you have a clock time and a function asks for TT.

**Inputs:**
- `jd_ut1`: Julian day in UT1, in days.
- `delta_t`: TT minus UT1, in seconds. At most 1000000 in size.

**Result:** the Julian day in TT, in days.

**It fails when:** `jd_ut1` is not a number, or `delta_t` is not a number or is larger than 1000000 seconds in size.

**Method:** It adds `delta_t`, changed to days, to the Julian day.

### `Ut1FromTt`

`Function Ut1FromTt(jdTt As Double, deltaT As Double) As Double`

**In plain words:** Changes a time on the smooth scale (TT) to the Earth-turning scale (UT1). You need it to go back from an astronomy time to a clock time.

**Inputs:**
- `jd_tt`: Julian day in TT, in days.
- `delta_t`: TT minus UT1, in seconds. At most 1000000 in size.

**Result:** the Julian day in UT1, in days.

**It fails when:** `jd_tt` is not a number, or `delta_t` is not a number or is larger than 1000000 seconds in size.

**Method:** It subtracts `delta_t`, changed to days, from the Julian day.

### `MeanObliquity`

`Function MeanObliquity(jdTt As Double) As Double`

**In plain words:** Tells you the tilt of the Earth's axis at a given time. You need it to change between ecliptic and equatorial coordinates.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0.

**Result:** the mean tilt of the axis, in radians. It is about 0.409 radians.

**It fails when:** `jd_tt` is not a number, or it is more than 365250 days from J2000.0.

**Method:** It evaluates a polynomial in time that gives the slow change of the tilt.

### `Nutation`

`Function Nutation(jdTt As Double) As Nutation`

**In plain words:** Tells you how much the Earth's axis wobbles at a given time. You need it when you want sky positions that are exact to a few arcseconds.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0.

**Result:** a `Nutation` with `longitude` and `obliquity`, both small angles in radians.

**It fails when:** `jd_tt` is not a number, or it is more than 365250 days from J2000.0.

**Method:** It adds the terms of a short series of the wobble.

### `EclipticToEquatorial`

`Function EclipticToEquatorial(longitude As Double, latitude As Double, obliquity As Double) As Equatorial`

**In plain words:** Changes a place on the sky from ecliptic coordinates to right ascension and declination. You need it when a position comes as a longitude along the Sun's path.

**Inputs:**
- `longitude`: ecliptic longitude, in radians. Any finite number.
- `latitude`: ecliptic latitude, in radians. From -pi/2 to pi/2.
- `obliquity`: tilt of the axis, in radians. From -pi/2 to pi/2. Use `mean_obliquity`.

**Result:** an `Equatorial` with `right_ascension` (0 up to 2 pi) and `declination`, in radians.

**It fails when:** an input is not a number, `latitude` is outside -pi/2 to pi/2, or `obliquity` is outside -pi/2 to pi/2.

**Method:** It turns the coordinates about the axis by the angle of the tilt.

### `EquatorialToHorizontal`

`Function EquatorialToHorizontal(hourAngle As Double, declination As Double, latitude As Double) As Horizontal`

**In plain words:** Tells you where in your own sky a body is: its compass direction and its height above the horizon. You need it to point a telescope or to know if a body is up.

**Inputs:**
- `hour_angle`: hour angle of the body, in radians. Any finite number.
- `declination`: declination of the body, in radians. From -pi/2 to pi/2.
- `latitude`: latitude of the observer, in radians. From -pi/2 to pi/2.

**Result:** a `Horizontal` with `azimuth` (0 up to 2 pi, from the north to the east) and `altitude`, in radians.

**It fails when:** an input is not a number, or `declination` or `latitude` is outside -pi/2 to pi/2.

**Method:** It turns the equatorial coordinates into the local frame of the observer with spherical trigonometry.

### `GreenwichMeanSiderealTime`

`Function GreenwichMeanSiderealTime(jdUt1 As Double) As Double`

**In plain words:** Tells you which part of the sky is on the meridian at Greenwich, in star time. You need it to find the hour angle of a body.

**Inputs:**
- `jd_ut1`: Julian day in UT1, in days. Within 365250 days of J2000.0.

**Result:** the mean sidereal time at Greenwich, in radians, from 0 up to 2 pi.

**It fails when:** `jd_ut1` is not a number, or it is more than 365250 days from J2000.0.

**Method:** It evaluates a polynomial in time that gives the angle of the Earth.

### `GreenwichApparentSiderealTime`

`Function GreenwichApparentSiderealTime(jdUt1 As Double, jdTt As Double) As Double`

**In plain words:** Tells you the star time at Greenwich with the wobble of the axis included. Use it when you need the most exact answer.

**Inputs:**
- `jd_ut1`: Julian day in UT1, in days. Within 365250 days of J2000.0.
- `jd_tt`: the same instant in TT, in days. Within 365250 days of J2000.0.

**Result:** the apparent sidereal time at Greenwich, in radians, from 0 up to 2 pi.

**It fails when:** `jd_ut1` or `jd_tt` is not a number, or is more than 365250 days from J2000.0.

**Method:** It adds the effect of the nutation to the mean sidereal time.

### `AngularSeparation`

`Function AngularSeparation(ra1 As Double, dec1 As Double, ra2 As Double, dec2 As Double) As Double`

**In plain words:** Tells you how far apart two points on the sky are, as an angle. You need it to ask if two bodies are close.

**Inputs:**
- `ra1`, `ra2`: right ascensions of the two points, in radians. Any finite number.
- `dec1`, `dec2`: declinations of the two points, in radians. From -pi/2 to pi/2.

**Result:** the angle between the two points, in radians, from 0 to pi.

**It fails when:** an input is not a number, or a declination is outside -pi/2 to pi/2.

**Method:** It uses a formula of spherical trigonometry that stays exact for very small angles.

### `SunPosition`

`Function SunPosition(jdTt As Double) As SunPosition`

**In plain words:** Tells you where the Sun is on the sky at a given time. You need it for sunrise, shadows and solar panels.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0.

**Result:** a `SunPosition` with `true_longitude`, `apparent_longitude`, `distance` (in astronomical units), `right_ascension` and `declination`. Angles are in radians. The error is about 0.01 degree.

**It fails when:** `jd_tt` is not a number, or it is more than 365250 days from J2000.0.

**Method:** It sums a short series for the orbit of the Earth and corrects the result for the wobble and for the speed of light.

### `MoonPosition`

`Function MoonPosition(jdTt As Double) As MoonPosition`

**In plain words:** Tells you where the Moon is on the sky at a given time, and how far away it is. You need it for moonrise, eclipses and tides.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0.

**Result:** a `MoonPosition` with ecliptic `longitude`, `latitude` and `apparent_longitude`, `right_ascension`, `declination`, `parallax` (all in radians) and `distance` (in kilometres). The error is about 10 arcseconds.

**It fails when:** `jd_tt` is not a number, or it is more than 365250 days from J2000.0.

**Method:** It sums the terms of a shortened lunar series.

### `GeocentricObserver`

`Function GeocentricObserver(latitude As Double, heightM As Double) As ObserverPosition`

**In plain words:** Tells you where an observer stands, as seen from the centre of the Earth. The Earth is a little flat, so this takes more than the latitude. You need it before `topocentric_equatorial`.

**Inputs:**
- `latitude`: geodetic latitude, in radians. From -pi/2 to pi/2.
- `height_m`: height above sea level, in metres. From -10000 to 100000.

**Result:** an `ObserverPosition` with `rho_sin` and `rho_cos`. They are lengths in units of the equatorial radius of the Earth.

**It fails when:** an input is not a number, `latitude` is outside -pi/2 to pi/2, or `height_m` is outside -10000 to 100000.

**Method:** It uses the flattened shape of the Earth to find the distances from the equator plane and from the polar axis.

### `TopocentricEquatorial`

`Function TopocentricEquatorial(rightAscension As Double, declination As Double, distanceKm As Double, latitude As Double, heightM As Double, localSiderealTime As Double) As Equatorial`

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

`Function RefractionFromApparent(altitude As Double, pressureHpa As Double, temperatureC As Double) As Double`

**In plain words:** Tells you how much the air lifts a body that you see at a given height. Use it to find the true height from the height that you see.

**Inputs:**
- `altitude`: the height that you see above the horizon, in radians. From -2 degrees to pi/2.
- `pressure_hpa`: air pressure, in hectopascals. Zero or more.
- `temperature_c`: air temperature, in degrees Celsius. Above -273.

**Result:** the lift by the air, in radians.

**It fails when:** an input is not a number, `altitude` is outside its range, `pressure_hpa` is below 0, or `temperature_c` is not above -273.

**Method:** It uses an empirical formula for the bending of light, scaled for pressure and temperature.

### `PhaseAngle`

`Function PhaseAngle(elongation As Double, sunDistanceKm As Double, moonDistanceKm As Double) As Double`

**In plain words:** Tells you the angle Sun-Moon-Earth, seen from the Moon. It is small when the Moon looks full and large when it looks new.

**Inputs:**
- `elongation`: angle between the Sun and the Moon in the sky, in radians. From 0 to pi.
- `sun_distance_km`: distance from the Earth to the Sun, in kilometres. Above 0.
- `moon_distance_km`: distance from the Earth to the Moon, in kilometres. Above 0.

**Result:** the phase angle, in radians, from 0 to pi.

**It fails when:** an input is not a number, `elongation` is outside 0 to pi, or a distance is not above 0.

**Method:** It solves the triangle Earth-Moon-Sun.

### `IlluminatedFraction`

`Function IlluminatedFraction(phaseAngle As Double) As Double`

**In plain words:** Tells you how much of the Moon's face is lit, from 0 (dark) to 1 (fully lit). You need it to draw the Moon or to say how bright the night is.

**Inputs:**
- `phase_angle`: phase angle, in radians. From 0 to pi.

**Result:** the lit fraction, from 0 to 1.

**It fails when:** `phase_angle` is not a number, or it is outside 0 to pi.

**Method:** It evaluates (1 + cos of the phase angle) divided by 2.

### `BrightLimbAngle`

`Function BrightLimbAngle(sunRightAscension As Double, sunDeclination As Double, moonRightAscension As Double, moonDeclination As Double) As Double`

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

`Function MoonIllumination(jdTt As Double) As MoonIllumination`

**In plain words:** Tells you how lit the Moon is at a given time. It gives the elongation, the phase angle and the lit fraction in one call.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0.

**Result:** a `MoonIllumination` with `elongation`, `phase_angle` (both in radians) and `illuminated_fraction` (from 0 to 1).

**It fails when:** `jd_tt` is not a number, or it is more than 365250 days from J2000.0.

**Method:** It finds the Sun and the Moon with `sun_position` and `moon_position`, then it finds the phase from the angle between them.

### `NextMoonQuarter`

`Function NextMoonQuarter(jdTt As Double) As MoonQuarter`

**In plain words:** Tells you the next new Moon, first quarter, full Moon or last quarter after a given time, and when it happens.

**Inputs:**
- `jd_tt`: Julian day in TT, in days. Within 365250 days of J2000.0. The search needs up to ten more days inside that range.

**Result:** a `MoonQuarter` with `quarter` (`New`, `FirstQuarter`, `Full` or `LastQuarter`) and `jd_tt`, the time of the event in TT.

**It fails when:** `jd_tt` is not a number, the search leaves the range, or the search finds no quarter in ten days.

**Method:** It steps forward in time and then bisects, which means it halves the search window, until the Moon and Sun longitudes have the angle of the quarter.

### `SunRiseSet`

`Function SunRiseSet(jdUt1Start As Double, deltaT As Double, latitude As Double, longitude As Double) As DayEvents`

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

`Function MoonRiseSet(jdUt1Start As Double, deltaT As Double, latitude As Double, longitude As Double) As DayEvents`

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

`Function Twilight(jdUt1Start As Double, deltaT As Double, latitude As Double, longitude As Double, kind As Integer) As DayEvents`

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

`Function SunTimes(year As Integer, month As Integer, day As Integer, utcOffsetHours As Double, latitudeDeg As Double, longitudeDeg As Double) As SunTimes`

**In plain words:** Gives sunrise, solar noon, sunset, the three kinds of dawn and dusk, and the length of the day for one date and place, in one record. In Rust it is `ricemath_sky::whole_task::sun_times`, not at the crate root. C, WebAssembly and Python have it too. C, WebAssembly and Python take plain numbers: a caller with measured inputs uses `sun_rise_set_u` and `twilight_u`.

**Inputs:**
- `year`, `month`, `day`: a real calendar date.
- `utc_offset_hours`: the clock offset from UTC, with summer time in it (London in June: 1). From -14 to 14.
- `latitude_deg`: latitude in degrees, north positive. From -90 to 90.
- `longitude_deg`: longitude in degrees, east positive. From -180 to 180.

**Result:** a `SunTimes` with `sunrise`, `noon`, `sunset`, `civil_dawn`, `civil_dusk`, `nautical_dawn`, `nautical_dusk`, `astronomical_dawn` and `astronomical_dusk` as local clock hours from 0 to 24 (`None` when the event does not happen), `day_length` in hours, `kind` (`Normal`, `PolarDay` or `PolarNight`) and `delta_t` in seconds. `sun_times_u` takes a `Measured` latitude and longitude.

**It fails when:** the date does not exist, or an input is NaN, infinite or outside its range. The error names the argument.

**Method:** It calls `sun_rise_set` and `twilight` and changes the Julian days to local hours. UTC is used as UT1; the difference is less than 1 second.

### `RiseTransitSet`

`Function RiseTransitSet(jdUt1Start As Double, deltaT As Double, latitude As Double, longitude As Double, body As BodyFunc) As DayEvents`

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

`Function ConstellationAt(rightAscension As Double, declination As Double, jdTt As Double, boundaries As ConstellationBoundary()) As Constellation`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `ConstellationAtB1875`

`Function ConstellationAtB1875(rightAscension As Double, declination As Double, boundaries As ConstellationBoundary()) As Constellation`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `LocalSolarEclipse`

`Function LocalSolarEclipse(jdTt As Double, deltaT As Double, latitude As Double, longitude As Double, heightM As Double) As LocalEclipse`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `NextApsisKepler`

`Function NextApsisKepler(jdTt As Double, apsis As Integer, epochJdTt As Double, meanAnomaly As Double, meanMotion As Double, semiMajorAxis As Double, eccentricity As Double) As ApsisEvent`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `NextApsisSearch`

`Function NextApsisSearch(jdTt As Double, apsis As Integer, stepDays As Double, distance As DistanceFunc) As ApsisEvent`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `PlanetTransitSearch`

`Function PlanetTransitSearch(jdTtStart As Double, jdTtEnd As Double, sunRadiusKm As Double, planetRadiusKm As Double, sun As PositionFunc, planet As PositionFunc) As Transit`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `JulianDay`

`Function JulianDay(year As Integer, month As UInteger, day As Double) As Double`

**In plain words:** Turns a calendar date into a Julian day number. You need it when you want to do math with dates. Use it first, before most other functions.

**Inputs:**
- `year`: whole number, from -9999 to 9999. Year 0 is 1 BC.
- `month`: whole number, from 1 to 12.
- `day`: day of the month, with the fraction of the day after the decimal point (0.5 is noon). From 1 up to, but not including, the number of days in the month plus 1.

**Result:** the Julian day, as a number of days. It has the same time scale as the date that you gave.

**It fails when:** the year is outside -9999 to 9999, the month is outside 1 to 12, or the day is not a number or is outside the days of that month.

**Method:** It counts the days with the rules of the Gregorian calendar, which the library also uses for years before 1582.

### `DayOfYear`

`Function DayOfYear(year As Integer, month As UInteger, day As UInteger) As UInteger`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `GregorianEaster`

`Function GregorianEaster(year As Integer) As Easter`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `DayOfWeek`

`Function DayOfWeek(jd As Double) As UInteger`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `JdFromUnix`

`Function JdFromUnix(seconds As Double) As Double`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `MoonTopocentric`

`Function MoonTopocentric(jdUt1 As Double, deltaT As Double, latitude As Double, longitude As Double, heightM As Double) As Equatorial`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `EquationOfTime`

`Function EquationOfTime(jdTt As Double) As Double`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `SunHourAngle`

`Function SunHourAngle(jdUt1 As Double, deltaT As Double, longitude As Double) As Double`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `SunHorizontal`

`Function SunHorizontal(jdUt1 As Double, deltaT As Double, latitude As Double, longitude As Double) As Horizontal`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `NextMoonApsis`

`Function NextMoonApsis(jdTt As Double) As MoonApsis`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `NextMoonNode`

`Function NextMoonNode(jdTt As Double) As MoonNode`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `NextLunarEclipse`

`Function NextLunarEclipse(jdTt As Double) As LunarEclipse`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `NextSolarEclipse`

`Function NextSolarEclipse(jdTt As Double) As SolarEclipse`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `NextSolarLongitude`

`Function NextSolarLongitude(jdTt As Double, longitude As Double) As Double`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `EquinoxSolstice`

`Function EquinoxSolstice(year As Integer, k As UInteger) As Double`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `LunarShadowRadii`

`Function LunarShadowRadii(jdTt As Double) As ShadowRadii`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `ParallacticAngle`

`Function ParallacticAngle(hourAngle As Double, declination As Double, latitude As Double) As Double`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `UnixFromJd`

`Function UnixFromJd(jd As Double) As Double`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `MoonHorizontal`

`Function MoonHorizontal(jdUt1 As Double, deltaT As Double, latitude As Double, longitude As Double, heightM As Double) As Horizontal`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `RefractionFromTrue`

`Function RefractionFromTrue(altitude As Double, pressureHpa As Double, temperatureC As Double) As Double`

**In plain words:** Tells you how much the air lifts a body at a given true height. Use it to find the height that you will see from the true height.

**Inputs:**
- `altitude`: the true height above the horizon, in radians. From -2 degrees to pi/2.
- `pressure_hpa`: air pressure, in hectopascals. Zero or more.
- `temperature_c`: air temperature, in degrees Celsius. Above -273.

**Result:** the lift by the air, in radians.

**It fails when:** an input is not a number, `altitude` is outside its range, `pressure_hpa` is below 0, or `temperature_c` is not above -273.

**Method:** It uses an empirical formula for the bending of light, scaled for pressure and temperature.

### `EquatorialToEcliptic`

`Function EquatorialToEcliptic(rightAscension As Double, declination As Double, obliquity As Double) As Ecliptic`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `HorizontalToEquatorial`

`Function HorizontalToEquatorial(azimuth As Double, altitude As Double, latitude As Double) As HourAngleDeclination`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `PrecessEquatorial`

`Function PrecessEquatorial(rightAscension As Double, declination As Double, jdTtFrom As Double, jdTtTo As Double) As Equatorial`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `EquatorialToGalactic`

`Function EquatorialToGalactic(rightAscension As Double, declination As Double) As Galactic`

**Inputs and result:** as in the C library. Angles are radians. Times are Julian days, and the name of the argument gives the scale.

### `GalacticToEquatorial`

`Function GalacticToEquatorial(longitude As Double, latitude As Double) As Equatorial`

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

No release yet. The package is built from the source.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
