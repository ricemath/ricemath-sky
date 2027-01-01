# ricemath-sky, for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-sky/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sky/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sky/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sky/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sky/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-sky/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-sky/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sky/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sky/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sky/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sky/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sky/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sky/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sky/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sky/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sky/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sky/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sky/blob/main/vb/README.md)

`ricemath-sky` is a library of astronomy math. It finds Sun and Moon positions,
rise and set times, twilight, Moon phases, eclipses, and calendar dates.
It needs no network or ephemeris file. The Sun model is accurate to about
0.01 degree; the Moon model to about 10 arcseconds.

The Kotlin package is `com.ricemath.sky.kotlin`. It is a thin layer over the Java package
`com.ricemath.sky`. It gives named arguments, default values, results with field names and
documentation for each name. It does no calculation. It makes no native call of its own.
It runs on the desktop and server JVM with Java 22 or later. It does not run on Android.

## Install

Build the package from the source folder. Run the commands from the root of the repository:

```sh
cargo build --release -p ricemath-sky-capi
mkdir -p classes
javac --release 22 -d classes java/src/main/java/com/ricemath/sky/*.java
kotlinc -jvm-target 22 -cp classes -d classes kotlin/src/main/kotlin/com/ricemath/sky/kotlin/*.kt
```

Compile your program with `classes` on the class path. Run it with the Kotlin standard library
(`kotlin-stdlib.jar`, in the `lib` folder of your Kotlin compiler) and the system property
`ricemath.sky.lib`. Its value is the absolute path of the C library that `cargo` built, in
`target/release`:

```sh
kotlinc -jvm-target 22 -cp classes -d classes Example.kt
java --enable-native-access=ALL-UNNAMED -Dricemath.sky.lib=/absolute/path/libricemath_sky_capi.so \
  -cp classes:/path/to/kotlin/lib/kotlin-stdlib.jar ExampleKt
```

## Example

Save this complete program as `Example.kt`:

```kotlin
import com.ricemath.sky.kotlin.Sky
import java.util.Locale

fun main() {
    val jd = Sky.julianDay(year = 2024, month = 6, day = 21.0)
    val dt = Sky.deltaT(2024.5)
    println(String.format(Locale.ROOT, "JD UT1: %.9f", jd))
    println(String.format(Locale.ROOT, "Delta T: %.9f s", dt))
    println(String.format(Locale.ROOT, "JD TT: %.9f", Sky.ttFromUt1(jd, dt)))
}
```

Output:

```text
JD UT1: 2460482.500000000
Delta T: 74.167962250 s
JD TT: 2460482.500858426
```

## Errors

A failed call throws `SkyException`, an unchecked exception. No function returns a status number.
`kind` is the kind of the fault, `field` names the input, and `reason` explains the fault.

```kotlin
import com.ricemath.sky.kotlin.Sky
import com.ricemath.sky.kotlin.SkyException

fun main() {
    try {
        Sky.julianDay(2024, 13, 1.0)
    } catch (error: SkyException) {
        println("${error.kind()}: ${error.field()}: ${error.reason()}")
    }
}
```

Output:

```text
INVALID_INPUT: month: must be in 1 ..= 12
```

## Numbers with a standard deviation

A plain call takes `Double` values and gives the plain result. The same name also takes `Measured`
values. Make one with `measured(value, stdDev)`; `stdDev` is 0 for an exact value. The call gives a
`MeasuredResult`. For each output it holds the value, the standard deviation and the gradient.
Read them with `value(output)`, `stdDev(output)` and `gradient(output)`. The list `outputs` has the
names of the outputs.

Near a corner or an input limit, the list `warnings` has a `near_limit` note that names the input.
An output with no single slope is unavailable: `isAvailable(output)` is false, `unavailable` has the
reason, and `value(output)` throws `SkyException` of kind `UNAVAILABLE`.

```kotlin
import com.ricemath.sky.kotlin.Sky
import com.ricemath.sky.kotlin.measured

fun main() {
    val result = Sky.deltaT(measured(2000.0, 0.1))
    println(result)
}
```

Output:

```text
MeasuredResult[value=63.86 +/- 0.03345], warnings=[]
```

For notes, corners and correlated inputs, see the [guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-sky/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Functions

Use the functions of the object `Sky`. Each function has the arguments of the Java method of the
same name; use the argument names to call it. All numbers are `Double`, except whole numbers
(`Int`). The C library has no `float` form that this package can call. Angles are radians.
Julian days have the time scale of the argument name. Delta T is in seconds. Moon and observer
distances are km, Sun distances are au, height is metres, pressure is hPa, and temperature is
degrees Celsius. Longitude is positive east. `refractionFromApparent` and `refractionFromTrue`
use 1010 hPa and 10 degrees Celsius when you give no pressure and temperature. `twilight` uses
`kind` 0 (civil) when you give no kind.

A result with several fields has the field names of the C library, for example `Equatorial` with
`rightAscension` and `declination`. A boundary table is an `Array<ConstellationBoundary>` or a
`DoubleArray`. A callback is a lambda that gets one TT Julian day and runs on the calling thread.

A C function that this package does not have is a line in
[`kotlin/not-in-this-package.tsv`](https://github.com/ricemath/ricemath-sky/blob/main/kotlin/not-in-this-package.tsv),
with the reason. The table has one line for each function. The `float` form and the form with a
standard deviation share the line of the plain function.

<!-- kotlin-functions:begin -->

| Function | Inputs, with units | Result, with unit | Standard deviation form | `float` form |
|---|---|---|---|---|
| `angularSeparation` | `ra1` (rad), `dec1` (rad), `ra2` (rad), `dec2` (rad) | the angle between the two points, in radians, from 0 to pi | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `angularSeparationF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `angularSeparationI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `angularSeparationRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `brightLimbAngle` | `sunRightAscension` (rad), `sunDeclination` (rad), `moonRightAscension` (rad), `moonDeclination` (rad) | the angle of the lit edge, in radians | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `brightLimbAngleF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `brightLimbAngleI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `brightLimbAngleRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `calendarDate` | `jd` (days) | a `CalendarDate` with `year`, `month` and `day` | No uncertain form in the C library | No float form in the C library |
| `calendarDateF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `calendarDateI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `calendarDateRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `constellationAt` | `rightAscension` (rad), `declination` (rad), `jdTt` (days), `boundaries` (Array<ConstellationBoundary>) | `Constellation` with `hasMatch`, `abbreviation` | No uncertain form in the C library | No float form in the C library |
| `constellationAtB1875` | `rightAscension` (rad), `declination` (rad), `boundaries` (Array<ConstellationBoundary>) | `Constellation` with `hasMatch`, `abbreviation` | No uncertain form in the C library | No float form in the C library |
| `dayOfWeek` | `jd` (days) | int, Sunday = 0 through Saturday = 6 | No uncertain form in the C library | No float form in the C library |
| `dayOfWeekF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `dayOfWeekI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `dayOfWeekRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `dayOfYear` | `year` (year), `month` (Int), `day` (days) | int, ordinal day 1 through 366 | No uncertain form in the C library | No float form in the C library |
| `deltaT` | `year` (year) | Delta T, in seconds (TT minus UT1) | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `deltaTF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `deltaTI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `deltaTRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `eclipticToEquatorial` | `longitude` (rad), `latitude` (rad), `obliquity` (rad) | an `Equatorial` with `right_ascension` (0 up to 2 pi) and `declination`, in radians | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `eclipticToEquatorialF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `eclipticToEquatorialI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `eclipticToEquatorialRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `equationOfTime` | `jdTt` (days) | double, rad, apparent minus mean solar time | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `equationOfTimeF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `equationOfTimeI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `equationOfTimeRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `equatorialToEcliptic` | `rightAscension` (rad), `declination` (rad), `obliquity` (rad) | `Ecliptic` with `longitude`, `latitude` | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `equatorialToEclipticF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `equatorialToEclipticI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `equatorialToEclipticRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `equatorialToGalactic` | `rightAscension` (rad), `declination` (rad) | `Galactic` with `longitude`, `latitude` | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `equatorialToGalacticF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `equatorialToGalacticI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `equatorialToGalacticRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `equatorialToHorizontal` | `hourAngle` (rad), `declination` (rad), `latitude` (rad) | a `Horizontal` with `azimuth` (0 up to 2 pi, from the north to the east) and `altitude`, in radians | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `equatorialToHorizontalF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `equatorialToHorizontalI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `equatorialToHorizontalRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `equinoxSolstice` | `year` (year), `k` (Int) | double, TT days | No uncertain form in the C library | No float form in the C library |
| `equinoxSolsticeF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `errorKind` | `code` (Int) | `JSkyException.Kind` | No uncertain form in the C library | No float form in the C library |
| `errorKindName` | `code` (Int) | `String` | No uncertain form in the C library | No float form in the C library |
| `galacticToEquatorial` | `longitude` (rad), `latitude` (rad) | `Equatorial` with `rightAscension`, `declination` | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `galacticToEquatorialF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `galacticToEquatorialI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `galacticToEquatorialRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `geocentricObserver` | `latitude` (rad), `heightM` (m) | an `ObserverPosition` with `rho_sin` and `rho_cos` | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `geocentricObserverF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `geocentricObserverI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `geocentricObserverRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `greenwichApparentSiderealTime` | `jdUt1` (days), `jdTt` (days) | the apparent sidereal time at Greenwich, in radians, from 0 up to 2 pi | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `greenwichApparentSiderealTimeF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `greenwichApparentSiderealTimeI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `greenwichApparentSiderealTimeRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `greenwichMeanSiderealTime` | `jdUt1` (days) | the mean sidereal time at Greenwich, in radians, from 0 up to 2 pi | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `greenwichMeanSiderealTimeF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `greenwichMeanSiderealTimeI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `greenwichMeanSiderealTimeRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `gregorianEaster` | `year` (year) | an `Easter` record with integer `month` and `day` | No uncertain form in the C library | No float form in the C library |
| `horizontalToEquatorial` | `azimuth` (rad), `altitude` (rad), `latitude` (rad) | `HourAngleDeclination` with `hourAngle`, `declination` | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `horizontalToEquatorialF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `horizontalToEquatorialI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `horizontalToEquatorialRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `illuminatedFraction` | `phaseAngle` (rad) | the lit fraction, from 0 to 1 | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `illuminatedFractionF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `illuminatedFractionI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `illuminatedFractionRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `jdFromUnix` | `seconds` (s) | double, Julian days | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `jdFromUnixF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `jdFromUnixI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `jdFromUnixRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `julianDay` | `year` (year), `month` (whole number), `day` (days) | the Julian day, as a number of days | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `julianDayF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `julianDayI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `julianDayRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `localSolarEclipse` | `jdTt` (days), `deltaT` (s), `latitude` (rad), `longitude` (rad), `heightM` (m) | `LocalEclipse` with `hasEclipse`, `hasSecondContact`, `hasThirdContact`, `kind`, `maximumJdTt`, `maximumSunAltitude`, `magnitude`, `moonSunRatio`, `firstContactJdTt`, `firstContactSunAltitude`, `secondContactJdTt`, `secondContactSunAltitude`, `thirdContactJdTt`, `thirdContactSunAltitude`, `fourthContactJdTt`, `fourthContactSunAltitude` | No uncertain form in the C library | No float form in the C library |
| `localSolarEclipseF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `localSolarEclipseI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `localSolarEclipseRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `lunarShadowRadii` | `jdTt` (days) | a `ShadowRadii` record with `umbra` and `penumbra` in radians | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `lunarShadowRadiiF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `lunarShadowRadiiI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `lunarShadowRadiiRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `meanObliquity` | `jdTt` (days) | the mean tilt of the axis, in radians | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `meanObliquityF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `meanObliquityI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `meanObliquityRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `moonHorizontal` | `jdUt1` (days), `deltaT` (s), `latitude` (rad), `longitude` (rad), `heightM` (m) | `Horizontal`, rad, no refraction | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `moonHorizontalF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `moonHorizontalI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `moonHorizontalRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `moonIllumination` | `jdTt` (days) | a `MoonIllumination` with `elongation`, `phase_angle` (both in radians) and `illuminated_fraction` (from 0 to 1) | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `moonIlluminationF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `moonIlluminationI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `moonIlluminationRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `moonPosition` | `jdTt` (days) | a `MoonPosition` with ecliptic `longitude`, `latitude` and `apparent_longitude`, `right_ascension`, `declination`, `parallax` (all in radians) and `distance` (in kilometres) | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `moonPositionF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `moonPositionI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `moonPositionRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `moonRiseSet` | `jdUt1Start` (days), `deltaT` (s), `latitude` (rad), `longitude` (rad) | a `DayEvents` with `rise`, `transit` and `set` | No uncertain form in the C library | No float form in the C library |
| `moonRiseSetF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `moonRiseSetI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `moonRiseSetRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `moonTopocentric` | `jdUt1` (days), `deltaT` (s), `latitude` (rad), `longitude` (rad), `heightM` (m) | `Equatorial`, rad | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `moonTopocentricF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `moonTopocentricI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `moonTopocentricRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `nextApsisKepler` | `jdTt` (days), `apsis` (Int), `epochJdTt` (Double), `meanAnomaly` (rad), `meanMotion` (Double), `semiMajorAxis` (Double), `eccentricity` (Double) | `ApsisEvent` with `jdTt`, `distance` | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `nextApsisKeplerF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `nextApsisKeplerI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `nextApsisKeplerRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `nextApsisSearch` | `jdTt` (days), `apsis` (Int), `stepDays` (days), `distance` (Distance) | `ApsisEvent` with `jdTt`, `distance` | No uncertain form in the C library | No float form in the C library |
| `nextLunarEclipse` | `jdTt` (days) | `LunarEclipse`: int32 `kind` (0 penumbral, 1 partial, 2 total), TT `jdTt`, `separation` in rad, `umbralMagnitude`, `penumbralMagnitude` in lunar diameters | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `nextLunarEclipseF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `nextLunarEclipseI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `nextLunarEclipseRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `nextMoonApsis` | `jdTt` (days) | `MoonApsis`: int32 `perigee` flag (0/1), TT `jdTt`, `distance` in km | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `nextMoonApsisF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `nextMoonApsisI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `nextMoonApsisRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `nextMoonNode` | `jdTt` (days) | `MoonNode`: int32 `ascending` flag (0/1), TT `jdTt` | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `nextMoonNodeF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `nextMoonNodeI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `nextMoonNodeRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `nextMoonQuarter` | `jdTt` (days) | a `MoonQuarter` with `quarter` (`New`, `FirstQuarter`, `Full` or `LastQuarter`) and `jd_tt`, the time of the event in TT | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `nextMoonQuarterF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `nextMoonQuarterI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `nextMoonQuarterRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `nextSolarEclipse` | `jdTt` (days) | `SolarEclipse`: int32 `kind` (0 partial, 1 annular, 2 total), TT `jdTt`, `axisDistance` in Earth equatorial radii | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `nextSolarEclipseF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `nextSolarEclipseI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `nextSolarEclipseRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `nextSolarLongitude` | `jdTt` (days), `longitude` (rad) | double, TT days | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `nextSolarLongitudeF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `nextSolarLongitudeI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `nextSolarLongitudeRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `noteText` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `nutation` | `jdTt` (days) | a `Nutation` with `longitude` and `obliquity`, both small angles in radians | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `nutationF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `nutationI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `nutationRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `parallacticAngle` | `hourAngle` (rad), `declination` (rad), `latitude` (rad) | `Double` | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `parallacticAngleF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `parallacticAngleI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `parallacticAngleRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `phaseAngle` | `elongation` (rad), `sunDistanceKm` (km), `moonDistanceKm` (km) | the phase angle, in radians, from 0 to pi | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `phaseAngleF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `phaseAngleI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `phaseAngleRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `planetTransitSearch` | `jdTtStart` (days), `jdTtEnd` (days), `sunRadiusKm` (km), `planetRadiusKm` (km), `sun` (Position), `planet` (Position) | `Transit` with `hasTransit`, `hasInterior`, `exteriorIngress`, `interiorIngress`, `greatest`, `interiorEgress`, `exteriorEgress`, `minSeparation` | No uncertain form in the C library | No float form in the C library |
| `precessEquatorial` | `rightAscension` (rad), `declination` (rad), `jdTtFrom` (days), `jdTtTo` (days) | `Equatorial` with `rightAscension`, `declination` | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `precessEquatorialF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `precessEquatorialI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `precessEquatorialRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `refractionFromApparent` | `altitude` (rad), `pressureHpa` (hPa), `temperatureC` (deg C) | the lift by the air, in radians | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `refractionFromApparentF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `refractionFromApparentI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `refractionFromApparentRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `refractionFromTrue` | `altitude` (rad), `pressureHpa` (hPa), `temperatureC` (deg C) | the lift by the air, in radians | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `refractionFromTrueF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `refractionFromTrueI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `refractionFromTrueRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `riseTransitSet` | `jdUt1Start` (days), `deltaT` (s), `latitude` (rad), `longitude` (rad), `body` (a function that gives a `BodyState` (right ascensi) | a `DayEvents` with `rise`, `transit` and `set` | No uncertain form in the C library | No float form in the C library |
| `sunHorizontal` | `jdUt1` (days), `deltaT` (s), `latitude` (rad), `longitude` (rad) | `Horizontal`, rad, no refraction | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `sunHorizontalF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `sunHorizontalI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `sunHorizontalRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `sunHourAngle` | `jdUt1` (days), `deltaT` (s), `longitude` (rad) | double, rad westward in [0, 2 pi) | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `sunHourAngleF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `sunHourAngleI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `sunHourAngleRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `sunPosition` | `jdTt` (days) | a `SunPosition` with `true_longitude`, `apparent_longitude`, `distance` (in astronomical units), `right_ascension` and `declination` | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `sunPositionF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `sunPositionI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `sunPositionRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `sunRiseSet` | `jdUt1Start` (days), `deltaT` (s), `latitude` (rad), `longitude` (rad) | a `DayEvents` with `rise`, `transit` and `set` as UT1 Julian days | No uncertain form in the C library | No float form in the C library |
| `sunRiseSetF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `sunRiseSetI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `sunRiseSetRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `sunTimes` | `year` (year), `month` (Int), `day` (days), `utcOffsetHours` (h), `latitudeDeg` (deg), `longitudeDeg` (deg) | a `SunTimes` record with `sunrise()`, `noon()`, `sunset()`, `civilDawn()`, `civilDusk()`, `nauticalDawn()`, `nauticalDusk()`, `astronomicalDawn()` and `astronomicalDusk()` in local clock hours from 0 to 24 | No uncertain form in the C library | No float form in the C library |
| `sunTimesF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `sunTimesI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `sunTimesRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `topocentricEquatorial` | `rightAscension` (rad), `declination` (rad), `distanceKm` (km), `latitude` (rad), `heightM` (m), `localSiderealTime` (rad) | an `Equatorial` with the new `right_ascension` and `declination`, in radians | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `topocentricEquatorialF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `topocentricEquatorialI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `topocentricEquatorialRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `ttFromUt1` | `jdUt1` (days), `deltaT` (s) | the Julian day in TT, in days | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `ttFromUt1F32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `ttFromUt1I64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `ttFromUt1Ratio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `twilight` | `jdUt1Start` (days), `deltaT` (s), `latitude` (rad), `longitude` (rad), `kind` (`Civil` (Sun 6 degrees below the horizon)) | a `DayEvents` | No uncertain form in the C library | No float form in the C library |
| `twilightF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `twilightI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `twilightRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `unixFromJd` | `jd` (days) | double, Unix seconds | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `unixFromJdF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `unixFromJdI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `unixFromJdRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `ut1FromTt` | `jdTt` (days), `deltaT` (s) | the Julian day in UT1, in days | `Measured` arguments give a `MeasuredResult` (value, standard deviation) | Not in this package |
| `ut1FromTtF32` (not in this package) | - | - | No uncertain form in the C library | Not in this package |
| `ut1FromTtI64` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `ut1FromTtRatio` (not in this package) | - | - | No uncertain form in the C library | No float form in the C library |
| `version` | none | `String` | No uncertain form in the C library | No float form in the C library |

### `calendarDate`

`fun calendarDate(jd: Double): CalendarDate`

**In plain words:** Turns a Julian day number back into a calendar date. You need it to show a result to a person.

### `deltaT`

`fun deltaT(year: Double): Double`

**In plain words:** Tells you how much the Earth's turning differs from a perfect clock in a given year. You need it for the time functions and for sunrise and moonrise.

### `ttFromUt1`

`fun ttFromUt1(jdUt1: Double, deltaT: Double): Double`

**In plain words:** Changes a time on the Earth-turning scale (UT1) to the smooth scale (TT). You need it when you have a clock time and a function asks for TT.

### `ut1FromTt`

`fun ut1FromTt(jdTt: Double, deltaT: Double): Double`

**In plain words:** Changes a time on the smooth scale (TT) to the Earth-turning scale (UT1). You need it to go back from an astronomy time to a clock time.

### `meanObliquity`

`fun meanObliquity(jdTt: Double): Double`

**In plain words:** Tells you the tilt of the Earth's axis at a given time. You need it to change between ecliptic and equatorial coordinates.

### `nutation`

`fun nutation(jdTt: Double): Nutation`

**In plain words:** Tells you how much the Earth's axis wobbles at a given time. You need it when you want sky positions that are exact to a few arcseconds.

### `eclipticToEquatorial`

`fun eclipticToEquatorial(longitude: Double, latitude: Double, obliquity: Double): Equatorial`

**In plain words:** Changes a place on the sky from ecliptic coordinates to right ascension and declination. You need it when a position comes as a longitude along the Sun's path.

### `equatorialToHorizontal`

`fun equatorialToHorizontal(hourAngle: Double, declination: Double, latitude: Double): Horizontal`

**In plain words:** Tells you where in your own sky a body is: its compass direction and its height above the horizon. You need it to point a telescope or to know if a body is up.

### `greenwichMeanSiderealTime`

`fun greenwichMeanSiderealTime(jdUt1: Double): Double`

**In plain words:** Tells you which part of the sky is on the meridian at Greenwich, in star time. You need it to find the hour angle of a body.

### `greenwichApparentSiderealTime`

`fun greenwichApparentSiderealTime(jdUt1: Double, jdTt: Double): Double`

**In plain words:** Tells you the star time at Greenwich with the wobble of the axis included. Use it when you need the most exact answer.

### `angularSeparation`

`fun angularSeparation(ra1: Double, dec1: Double, ra2: Double, dec2: Double): Double`

**In plain words:** Tells you how far apart two points on the sky are, as an angle. You need it to ask if two bodies are close.

### `sunPosition`

`fun sunPosition(jdTt: Double): SunPosition`

**In plain words:** Tells you where the Sun is on the sky at a given time. You need it for sunrise, shadows and solar panels.

### `moonPosition`

`fun moonPosition(jdTt: Double): MoonPosition`

**In plain words:** Tells you where the Moon is on the sky at a given time, and how far away it is. You need it for moonrise, eclipses and tides.

### `geocentricObserver`

`fun geocentricObserver(latitude: Double, heightM: Double): ObserverPosition`

**In plain words:** Tells you where an observer stands, as seen from the centre of the Earth. The Earth is a little flat, so this takes more than the latitude. You need it before `topocentric_equatorial`.

### `topocentricEquatorial`

`fun topocentricEquatorial(rightAscension: Double, declination: Double, distanceKm: Double, latitude: Double, heightM: Double, localSiderealTime: Double): Equatorial`

**In plain words:** Tells you where a near body, such as the Moon, appears from your place, and not from the centre of the Earth. You need it when a body is close enough that your position matters.

### `refractionFromApparent`

`fun refractionFromApparent(altitude: Double, pressureHpa: Double = 1010.0, temperatureC: Double = 10.0): Double`

**In plain words:** Tells you how much the air lifts a body that you see at a given height. Use it to find the true height from the height that you see.

### `phaseAngle`

`fun phaseAngle(elongation: Double, sunDistanceKm: Double, moonDistanceKm: Double): Double`

**In plain words:** Tells you the angle Sun-Moon-Earth, seen from the Moon. It is small when the Moon looks full and large when it looks new.

### `illuminatedFraction`

`fun illuminatedFraction(phaseAngle: Double): Double`

**In plain words:** Tells you how much of the Moon's face is lit, from 0 (dark) to 1 (fully lit). You need it to draw the Moon or to say how bright the night is.

### `brightLimbAngle`

`fun brightLimbAngle(sunRightAscension: Double, sunDeclination: Double, moonRightAscension: Double, moonDeclination: Double): Double`

**In plain words:** Tells you which way the lit edge of the Moon points in the sky. You need it to draw the Moon with the right tilt.

### `moonIllumination`

`fun moonIllumination(jdTt: Double): MoonIllumination`

**In plain words:** Tells you how lit the Moon is at a given time. It gives the elongation, the phase angle and the lit fraction in one call.

### `nextMoonQuarter`

`fun nextMoonQuarter(jdTt: Double): MoonQuarter`

**In plain words:** Tells you the next new Moon, first quarter, full Moon or last quarter after a given time, and when it happens.

### `sunRiseSet`

`fun sunRiseSet(jdUt1Start: Double, deltaT: Double, latitude: Double, longitude: Double): DayEvents`

**In plain words:** Tells you when the Sun rises, when it is highest and when it sets on a given day at a given place.

### `moonRiseSet`

`fun moonRiseSet(jdUt1Start: Double, deltaT: Double, latitude: Double, longitude: Double): DayEvents`

**In plain words:** Tells you when the Moon rises, when it is highest and when it sets on a given day at a given place. The Moon can rise late, so a day can have no moonrise.

### `twilight`

`fun twilight(jdUt1Start: Double, deltaT: Double, latitude: Double, longitude: Double, kind: Int = 0): DayEvents`

**In plain words:** Tells you when the sky becomes light in the morning and dark in the evening. You choose how dark: civil, nautical or astronomical.

### `sunTimes`

`fun sunTimes(year: Int, month: Int, day: Int, utcOffsetHours: Double, latitudeDeg: Double, longitudeDeg: Double): SunTimes`

**In plain words:** Gives sunrise, solar noon, sunset, the three kinds of dawn and dusk, and the length of the day for one date and place, in one record. In Rust it is `ricemath_sky::whole_task::sun_times`, not at the crate root. C, WebAssembly, Python, Go (`sky.SunTimes`), Perl (`sun_times`), R (`sun_times`) and MATLAB/Octave (`ricemath.sky.sun_times`) have it too. C, WebAssembly and Python take plain numbers: a caller with measured inputs uses `sun_rise_set_u` and `twilight_u`.

### `riseTransitSet`

`fun riseTransitSet(jdUt1Start: Double, deltaT: Double, latitude: Double, longitude: Double, body: Body): DayEvents`

**In plain words:** Finds when any body rises, crosses the meridian and sets in one day at one place. You need it for a body that the library has no ready function for. You give the body as a small function.

### `julianDay`

`fun julianDay(year: Int, month: Int, day: Double): Double`

**In plain words:** Turns a calendar date into a Julian day number. You need it when you want to do math with dates. Use it first, before most other functions.

### `refractionFromTrue`

`fun refractionFromTrue(altitude: Double, pressureHpa: Double = 1010.0, temperatureC: Double = 10.0): Double`

**In plain words:** Tells you how much the air lifts a body at a given true height. Use it to find the height that you will see from the true height.

<!-- kotlin-functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
