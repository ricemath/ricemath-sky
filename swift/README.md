# ricemath-sky, for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-sky/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sky/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sky/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sky/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sky/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-sky/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-sky/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sky/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sky/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sky/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sky/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sky/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sky/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sky/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sky/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sky/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sky/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sky/blob/main/vb/README.md)

This package lets a Swift 6 program on Linux call the ricemath-sky library. It computes the position of the Sun and the Moon, rise and set times, moon phases, eclipses, time scales and coordinate changes. It calls the C library of this project. The package has no other dependency.

This release is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release. The package is not in a package index: use it from a folder, as the next section shows.

## Install

Build the C library with cargo. Run the commands from the root of the repository:

```sh
cargo build --release -p ricemath-sky-capi
```

This makes `target/release/libricemath_sky_capi.so`. Then add the `swift/` folder to your package as a path dependency:

```swift
// In the Package.swift of your program:
dependencies: [
    .package(path: "/path/to/ricemath-sky/swift"),
],
targets: [
    .executableTarget(name: "MyProgram", dependencies: [
        .product(name: "RiceMathSky", package: "swift"),
    ]),
]
```

Build and run your program with the path of the C library on the linker command line:

```sh
swift build -Xlinker -L -Xlinker /path/to/ricemath-sky/target/release \
  -Xlinker -rpath -Xlinker /path/to/ricemath-sky/target/release
```

The `-rpath` option lets the program find the library when it runs. You can set `LD_LIBRARY_PATH` instead.

## Example

This complete program is `swift/Sources/RiceMathSkyExample/main.swift`:

```swift
import RiceMathSky

do {
    let jd = try julianDay(year: 2000, month: 1, day: 1.5)
    let sun = try sunPosition(jdTt: jd)
    print("Julian day: \(jd)")
    print("Sun distance (au): \(sun.distance)")

    let dt = try deltaT(year: Measured(value: 2024.0, stdDev: 0.5))
    print("Delta T (s): \(dt.value) +/- \(dt.stdDev), note \(dt.note)")

    _ = try julianDay(year: 2000, month: 13, day: 1.0)
} catch let error as SkyError {
    print("Error: \(error.kindName) in \(error.field)")
}
```

Output:

```text
Julian day: 2451545.0
Sun distance (au): 0.9833084339561644
Delta T (s): 73.871344 +/- 0.295221, note 0
Error: invalid_input in month
```

## Errors

A call that fails throws `SkyError`. A call never returns a status number. A `SkyError` has these parts:

- `kind`: a `SkyErrorKind` value, for example `.invalidInput`, `.noValue` or `.noConvergence`.
- `kindName`: the name of the kind as text, for example `invalid_input`.
- `field`: the name of the input that the library did not accept.
- `reason`: a short text that tells why.
- `code`: the number that the C library gives. Use it only to compare with the C page.
- `expected`, `found` and `index`: extra numbers, or `nil` when the library gives none.

```swift
do {
    _ = try julianDay(year: 2024, month: 13, day: 1.0)
} catch let error as SkyError {
    print(error.kind, error.field, error.reason)
}
```

A call can run on any thread. The library keeps no state between calls. A closure that you give to a search call runs on the calling thread. When the closure throws, the search stops and the call throws the same error.

## Uncertainty

A plain call takes numbers and gives a number. A call with an uncertainty takes a `Measured` (a `value` and a `stdDev`, the standard deviation) and gives a `MeasuredOut`. A `MeasuredOut` has a `value`, a `stdDev` and a `note`.

```swift
let result = try deltaT(year: Measured(value: 2024.0, stdDev: 0.5))
print(result.value, result.stdDev, noteText(note: result.note))
```

How to read the `note`:

- `0`: no note. The `value` and the `stdDev` are good.
- `1`: the input is near a limit of the method. The `stdDev` can be too small. `noteText(note:)` tells which input.
- `2`: no value is available. The `value` and the `stdDev` are not numbers (NaN).

A result with several parts (for example the result of `sunPosition`) holds one `MeasuredOut` for each part. A `Propagate` call takes arrays: the `value` and the `stdDev` of each input, and an optional `corr` array (the table of correlations, `n` by `n`, row by row). It returns the arrays `values`, `stdDevs` and `notes`. When you set `gradient: true`, it also returns the `gradient`: the entry `k * n + i` is the change of output `k` for a unit change of input `i`. A call with a wrong array length throws `SkyError`. For more about numbers with an uncertainty, see the [guide](https://github.com/ricemath/ricemath-sky/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Functions

Each function name is the name of the C function, in lowerCamelCase, without the prefix. Angles are radians. A Julian day is a number of days; the name of the input tells the time scale (`jdTt` for TT, `jdUt1` for UT1). Delta T is in seconds. Distances of the Moon and of the observer are in km, distances of the Sun are in au, a height is in metres, pressure is in hPa and temperature is in degrees Celsius. Longitude is positive east. A result with several parts is a struct that you can send to another thread (`Sendable`). A part that says `has` is a flag: 1 when the event exists, 0 when it does not (the time is then NaN). A function that takes an array of constellation boundary rows takes `[ConstellationBoundary]`: you supply the table. A function that takes a function (`riseTransitSet`, `nextApsisSearch`, `planetTransitSearch`) takes a Swift closure.

A call with `Float` values gives a `Float` result. The `Float` form of a plain function exists when the result is one number. The C library has no separate `Float` form of a plain call, so the `Float` form converts the numbers. The uncertain calls have a native `Float` form. This package has no `bulk` or `batch` calls, because the C library has none.

<!-- functions: begin generated block (python3 -I tools/gen_swift.py) -->
| Function | Inputs, with units | Result, with unit | Other forms |
|---|---|---|---|
| `calendarDate` | jd: Double (days) | CalendarDateValues: year (year), month (month, 1 to 12), day (day) | none |
| `deltaT` | year: Double (year) | Double (seconds) | `Float` inputs and result, `deltaTPropagate` (`Double` and `Float` arrays), `Measured` inputs and `MeasuredOut` result (`Float` forms too) |
| `ttFromUt1` | jdUt1: Double (days), deltaT: Double (seconds) | Double (days) | `Float` inputs and result, `ttFromUt1Propagate` (`Double` and `Float` arrays), `Measured` inputs and `MeasuredOut` result (`Float` forms too) |
| `ut1FromTt` | jdTt: Double (days), deltaT: Double (seconds) | Double (days) | `Float` inputs and result, `ut1FromTtPropagate` (`Double` and `Float` arrays), `Measured` inputs and `MeasuredOut` result (`Float` forms too) |
| `meanObliquity` | jdTt: Double (days) | Double (radians) | `Float` inputs and result, `meanObliquityPropagate` (`Double` and `Float` arrays), `Measured` inputs and `MeasuredOut` result (`Float` forms too) |
| `nutation` | jdTt: Double (days) | NutationValues: longitude (radians), obliquity (radians) | `nutationPropagate` (`Double` and `Float` arrays), `Measured` inputs and `MeasuredOut` result (`Float` forms too) |
| `eclipticToEquatorial` | longitude: Double (radians), latitude: Double (radians), obliquity: Double (radians) | Equatorial: rightAscension (radians), declination (radians) | `eclipticToEquatorialPropagate` (`Double` and `Float` arrays), `Measured` inputs and `MeasuredOut` result (`Float` forms too) |
| `equatorialToHorizontal` | hourAngle: Double (radians), declination: Double (radians), latitude: Double (radians) | Horizontal: azimuth (radians), altitude (radians) | `equatorialToHorizontalPropagate` (`Double` and `Float` arrays), `Measured` inputs and `MeasuredOut` result (`Float` forms too) |
| `greenwichMeanSiderealTime` | jdUt1: Double (days) | Double (radians) | `Float` inputs and result, `greenwichMeanSiderealTimePropagate` (`Double` and `Float` arrays), `Measured` inputs and `MeasuredOut` result (`Float` forms too) |
| `greenwichApparentSiderealTime` | jdUt1: Double (days), jdTt: Double (days) | Double (radians) | `Float` inputs and result, `greenwichApparentSiderealTimePropagate` (`Double` and `Float` arrays), `Measured` inputs and `MeasuredOut` result (`Float` forms too) |
| `angularSeparation` | ra1: Double (number), dec1: Double (number), ra2: Double (number), dec2: Double (number) | Double (radians) | `Float` inputs and result, `angularSeparationPropagate` (`Double` and `Float` arrays), `Measured` inputs and `MeasuredOut` result (`Float` forms too) |
| `sunPosition` | jdTt: Double (days) | SunPositionValues: trueLongitude (radians), apparentLongitude (radians), distance (au), rightAscension (radians), declination (radians) | `sunPositionPropagate` (`Double` and `Float` arrays), `Measured` inputs and `MeasuredOut` result (`Float` forms too) |
| `moonPosition` | jdTt: Double (days) | MoonPositionValues: longitude (radians), latitude (radians), distance (km), parallax (radians), apparentLongitude (radians), rightAscension (radians), declination (radians) | `moonPositionPropagate` (`Double` and `Float` arrays), `Measured` inputs and `MeasuredOut` result (`Float` forms too) |
| `geocentricObserver` | latitude: Double (radians), heightM: Double (metres) | ObserverPosition: rhoSin (equatorial radii), rhoCos (equatorial radii) | `geocentricObserverPropagate` (`Double` and `Float` arrays), `Measured` inputs and `MeasuredOut` result (`Float` forms too) |
| `topocentricEquatorial` | rightAscension: Double (radians), declination: Double (radians), distanceKm: Double (km), latitude: Double (radians), heightM: Double (metres), localSiderealTime: Double (radians) | Equatorial: rightAscension (radians), declination (radians) | `topocentricEquatorialPropagate` (`Double` and `Float` arrays), `Measured` inputs and `MeasuredOut` result (`Float` forms too) |
| `refractionFromApparent` | altitude: Double (radians), pressureHpa: Double (hPa), temperatureC: Double (degrees Celsius) | Double (radians) | `Float` inputs and result, `refractionFromApparentPropagate` (`Double` and `Float` arrays), `Measured` inputs and `MeasuredOut` result (`Float` forms too) |
| `phaseAngle` | elongation: Double (radians), sunDistanceKm: Double (km), moonDistanceKm: Double (km) | Double (radians) | `Float` inputs and result, `phaseAnglePropagate` (`Double` and `Float` arrays), `Measured` inputs and `MeasuredOut` result (`Float` forms too) |
| `illuminatedFraction` | phaseAngle: Double (radians) | Double (fraction) | `Float` inputs and result, `illuminatedFractionPropagate` (`Double` and `Float` arrays), `Measured` inputs and `MeasuredOut` result (`Float` forms too) |
| `brightLimbAngle` | sunRightAscension: Double (radians), sunDeclination: Double (radians), moonRightAscension: Double (radians), moonDeclination: Double (radians) | Double (radians) | `Float` inputs and result, `brightLimbAnglePropagate` (`Double` and `Float` arrays), `Measured` inputs and `MeasuredOut` result (`Float` forms too) |
| `moonIllumination` | jdTt: Double (days) | MoonIlluminationValues: elongation (radians), phaseAngle (radians), illuminatedFraction (fraction) | `moonIlluminationPropagate` (`Double` and `Float` arrays), `Measured` inputs and `MeasuredOut` result (`Float` forms too) |
| `nextMoonQuarter` | jdTt: Double (days) | MoonQuarter: quarter (number), jdTt (days) | `nextMoonQuarterPropagate` (`Double` and `Float` arrays) |
| `sunRiseSet` | jdUt1Start: Double (days), deltaT: Double (seconds), latitude: Double (radians), longitude: Double (radians) | DayEvents: rise (days), transit (days), set (days), hasRise (flag, 0 or 1), hasTransit (flag, 0 or 1), hasSet (flag, 0 or 1) | none |
| `moonRiseSet` | jdUt1Start: Double (days), deltaT: Double (seconds), latitude: Double (radians), longitude: Double (radians) | DayEvents: rise (days), transit (days), set (days), hasRise (flag, 0 or 1), hasTransit (flag, 0 or 1), hasSet (flag, 0 or 1) | none |
| `twilight` | jdUt1Start: Double (days), deltaT: Double (seconds), latitude: Double (radians), longitude: Double (radians), kind: Int32 (whole number) | DayEvents: rise (days), transit (days), set (days), hasRise (flag, 0 or 1), hasTransit (flag, 0 or 1), hasSet (flag, 0 or 1) | none |
| `sunTimes` | year: Int32 (year), month: Int32 (month, 1 to 12), day: Int32 (day), utcOffsetHours: Double (hours), latitudeDeg: Double (degrees), longitudeDeg: Double (degrees) | SunTimesValues: sunrise (number), noon (number), sunset (number), civilDawn (number), civilDusk (number), nauticalDawn (number), nauticalDusk (number), astronomicalDawn (number), astronomicalDusk (number), hasSunrise (flag, 0 or 1), hasNoon (flag, 0 or 1), hasSunset (flag, 0 or 1), hasCivilDawn (flag, 0 or 1), hasCivilDusk (flag, 0 or 1), hasNauticalDawn (flag, 0 or 1), hasNauticalDusk (flag, 0 or 1), hasAstronomicalDawn (flag, 0 or 1), hasAstronomicalDusk (flag, 0 or 1), dayLength (number), kind (whole number), deltaT (seconds) | none |
| `riseTransitSet` | jdUt1Start: Double (days), deltaT: Double (seconds), latitude: Double (radians), longitude: Double (radians), body: BodyFn | DayEvents: rise (days), transit (days), set (days), hasRise (flag, 0 or 1), hasTransit (flag, 0 or 1), hasSet (flag, 0 or 1) | none |
| `constellationAt` | rightAscension: Double (radians), declination: Double (radians), jdTt: Double (days), boundaries: array | Constellation: hasMatch (flag, 0 or 1), abbreviation (number) | none |
| `constellationAtB1875` | rightAscension: Double (radians), declination: Double (radians), boundaries: array | Constellation: hasMatch (flag, 0 or 1), abbreviation (number) | none |
| `localSolarEclipse` | jdTt: Double (days), deltaT: Double (seconds), latitude: Double (radians), longitude: Double (radians), heightM: Double (metres) | LocalEclipse: hasEclipse (flag, 0 or 1), hasSecondContact (flag, 0 or 1), hasThirdContact (flag, 0 or 1), kind (whole number), maximumJdTt (days), maximumSunAltitude (number), magnitude (number), moonSunRatio (number), firstContactJdTt (days), firstContactSunAltitude (number), secondContactJdTt (days), secondContactSunAltitude (number), thirdContactJdTt (days), thirdContactSunAltitude (number), fourthContactJdTt (days), fourthContactSunAltitude (number) | none |
| `nextApsisKepler` | jdTt: Double (days), apsis: Int32 (number), epochJdTt: Double (days), meanAnomaly: Double (number), meanMotion: Double (number), semiMajorAxis: Double (number), eccentricity: Double (number) | ApsisEvent: jdTt (days), distance (km) | `nextApsisKeplerPropagate` (`Double` and `Float` arrays) |
| `nextApsisSearch` | jdTt: Double (days), apsis: Int32 (number), stepDays: Double (days), distance: DistanceFn | ApsisEvent: jdTt (days), distance (km) | none |
| `planetTransitSearch` | jdTtStart: Double (days), jdTtEnd: Double (days), sunRadiusKm: Double (km), planetRadiusKm: Double (km), sun: PositionFn, planet: PositionFn | Transit: hasTransit (flag, 0 or 1), hasInterior (flag, 0 or 1), exteriorIngress (days), interiorIngress (days), greatest (days), interiorEgress (days), exteriorEgress (days), minSeparation (number) | none |
| `julianDay` | year: Int32 (year), month: UInt32 (month, 1 to 12), day: Double (day) | Double (days) | `Float` inputs and result, `julianDayPropagate` (`Double` and `Float` arrays), `Measured` inputs and `MeasuredOut` result (`Float` forms too) |
| `dayOfYear` | year: Int32 (year), month: UInt32 (month, 1 to 12), day: UInt32 (day) | Double (whole number) | none |
| `gregorianEaster` | year: Int32 (year) | month: UInt32, day: UInt32 | none |
| `dayOfWeek` | jd: Double (days) | Double (whole number) | none |
| `jdFromUnix` | seconds: Double (seconds) | Double (days) | `Float` inputs and result, `jdFromUnixPropagate` (`Double` and `Float` arrays), `Measured` inputs and `MeasuredOut` result (`Float` forms too) |
| `moonTopocentric` | jdUt1: Double (days), deltaT: Double (seconds), latitude: Double (radians), longitude: Double (radians), heightM: Double (metres) | Equatorial: rightAscension (radians), declination (radians) | `moonTopocentricPropagate` (`Double` and `Float` arrays), `Measured` inputs and `MeasuredOut` result (`Float` forms too) |
| `equationOfTime` | jdTt: Double (days) | Double (number) | `Float` inputs and result, `equationOfTimePropagate` (`Double` and `Float` arrays), `Measured` inputs and `MeasuredOut` result (`Float` forms too) |
| `sunHourAngle` | jdUt1: Double (days), deltaT: Double (seconds), longitude: Double (radians) | Double (radians) | `Float` inputs and result, `sunHourAnglePropagate` (`Double` and `Float` arrays), `Measured` inputs and `MeasuredOut` result (`Float` forms too) |
| `sunHorizontal` | jdUt1: Double (days), deltaT: Double (seconds), latitude: Double (radians), longitude: Double (radians) | Horizontal: azimuth (radians), altitude (radians) | `sunHorizontalPropagate` (`Double` and `Float` arrays), `Measured` inputs and `MeasuredOut` result (`Float` forms too) |
| `nextMoonApsis` | jdTt: Double (days) | MoonApsis: perigee (flag, 0 or 1), jdTt (days), distance (km) | `nextMoonApsisPropagate` (`Double` and `Float` arrays) |
| `nextMoonNode` | jdTt: Double (days) | MoonNode: ascending (flag, 0 or 1), jdTt (days) | `nextMoonNodePropagate` (`Double` and `Float` arrays) |
| `nextLunarEclipse` | jdTt: Double (days) | LunarEclipse: kind (whole number), jdTt (days), separation (radians), umbralMagnitude (number), penumbralMagnitude (number) | `nextLunarEclipsePropagate` (`Double` and `Float` arrays) |
| `nextSolarEclipse` | jdTt: Double (days) | SolarEclipse: kind (whole number), jdTt (days), axisDistance (number) | `nextSolarEclipsePropagate` (`Double` and `Float` arrays) |
| `nextSolarLongitude` | jdTt: Double (days), longitude: Double (radians) | Double (days) | `Float` inputs and result, `nextSolarLongitudePropagate` (`Double` and `Float` arrays), `Measured` inputs and `MeasuredOut` result (`Float` forms too) |
| `equinoxSolstice` | year: Int32 (year), k: UInt32 (number) | Double (days) | none |
| `lunarShadowRadii` | jdTt: Double (days) | umbra: Double, penumbra: Double | `lunarShadowRadiiPropagate` (`Double` and `Float` arrays), `Measured` inputs and `MeasuredOut` result (`Float` forms too) |
| `parallacticAngle` | hourAngle: Double (radians), declination: Double (radians), latitude: Double (radians) | Double (radians) | `Float` inputs and result, `parallacticAnglePropagate` (`Double` and `Float` arrays), `Measured` inputs and `MeasuredOut` result (`Float` forms too) |
| `unixFromJd` | jd: Double (days) | Double (seconds) | `Float` inputs and result, `unixFromJdPropagate` (`Double` and `Float` arrays), `Measured` inputs and `MeasuredOut` result (`Float` forms too) |
| `moonHorizontal` | jdUt1: Double (days), deltaT: Double (seconds), latitude: Double (radians), longitude: Double (radians), heightM: Double (metres) | Horizontal: azimuth (radians), altitude (radians) | `moonHorizontalPropagate` (`Double` and `Float` arrays), `Measured` inputs and `MeasuredOut` result (`Float` forms too) |
| `refractionFromTrue` | altitude: Double (radians), pressureHpa: Double (hPa), temperatureC: Double (degrees Celsius) | Double (radians) | `Float` inputs and result, `refractionFromTruePropagate` (`Double` and `Float` arrays), `Measured` inputs and `MeasuredOut` result (`Float` forms too) |
| `equatorialToEcliptic` | rightAscension: Double (radians), declination: Double (radians), obliquity: Double (radians) | Ecliptic: longitude (radians), latitude (radians) | `equatorialToEclipticPropagate` (`Double` and `Float` arrays), `Measured` inputs and `MeasuredOut` result (`Float` forms too) |
| `horizontalToEquatorial` | azimuth: Double (radians), altitude: Double (radians), latitude: Double (radians) | HourAngleDeclination: hourAngle (radians), declination (radians) | `horizontalToEquatorialPropagate` (`Double` and `Float` arrays), `Measured` inputs and `MeasuredOut` result (`Float` forms too) |
| `precessEquatorial` | rightAscension: Double (radians), declination: Double (radians), jdTtFrom: Double (days), jdTtTo: Double (days) | Equatorial: rightAscension (radians), declination (radians) | `precessEquatorialPropagate` (`Double` and `Float` arrays), `Measured` inputs and `MeasuredOut` result (`Float` forms too) |
| `equatorialToGalactic` | rightAscension: Double (radians), declination: Double (radians) | Galactic: longitude (radians), latitude (radians) | `equatorialToGalacticPropagate` (`Double` and `Float` arrays), `Measured` inputs and `MeasuredOut` result (`Float` forms too) |
| `galacticToEquatorial` | longitude: Double (radians), latitude: Double (radians) | Equatorial: rightAscension (radians), declination (radians) | `galacticToEquatorialPropagate` (`Double` and `Float` arrays), `Measured` inputs and `MeasuredOut` result (`Float` forms too) |
| `version`, `errorKind`, `errorKindName`, `noteText` | numbers | text | none |

### `angularSeparation`

`func angularSeparation(ra1: Double, dec1: Double, ra2: Double, dec2: Double) throws -> Double`

**In plain words:** Tells you how far apart two points on the sky are, as an angle. You need it to ask if two bodies are close.

### `eclipticToEquatorial`

`func eclipticToEquatorial(longitude: Double, latitude: Double, obliquity: Double) throws -> Equatorial`

**In plain words:** Changes a place on the sky from ecliptic coordinates to right ascension and declination. You need it when a position comes as a longitude along the Sun's path.

### `equatorialToHorizontal`

`func equatorialToHorizontal(hourAngle: Double, declination: Double, latitude: Double) throws -> Horizontal`

**In plain words:** Tells you where in your own sky a body is: its compass direction and its height above the horizon. You need it to point a telescope or to know if a body is up.

### `greenwichApparentSiderealTime`

`func greenwichApparentSiderealTime(jdUt1: Double, jdTt: Double) throws -> Double`

**In plain words:** Tells you the star time at Greenwich with the wobble of the axis included. Use it when you need the most exact answer.

### `greenwichMeanSiderealTime`

`func greenwichMeanSiderealTime(jdUt1: Double) throws -> Double`

**In plain words:** Tells you which part of the sky is on the meridian at Greenwich, in star time. You need it to find the hour angle of a body.

### `meanObliquity`

`func meanObliquity(jdTt: Double) throws -> Double`

**In plain words:** Tells you the tilt of the Earth's axis at a given time. You need it to change between ecliptic and equatorial coordinates.

### `nutation`

`func nutation(jdTt: Double) throws -> NutationValues`

**In plain words:** Tells you how much the Earth's axis wobbles at a given time. You need it when you want sky positions that are exact to a few arcseconds.

### `brightLimbAngle`

`func brightLimbAngle(sunRightAscension: Double, sunDeclination: Double, moonRightAscension: Double, moonDeclination: Double) throws -> Double`

**In plain words:** Tells you which way the lit edge of the Moon points in the sky. You need it to draw the Moon with the right tilt.

### `illuminatedFraction`

`func illuminatedFraction(phaseAngle: Double) throws -> Double`

**In plain words:** Tells you how much of the Moon's face is lit, from 0 (dark) to 1 (fully lit). You need it to draw the Moon or to say how bright the night is.

### `phaseAngle`

`func phaseAngle(elongation: Double, sunDistanceKm: Double, moonDistanceKm: Double) throws -> Double`

**In plain words:** Tells you the angle Sun-Moon-Earth, seen from the Moon. It is small when the Moon looks full and large when it looks new.

### `moonPosition`

`func moonPosition(jdTt: Double) throws -> MoonPositionValues`

**In plain words:** Tells you where the Moon is on the sky at a given time, and how far away it is. You need it for moonrise, eclipses and tides.

### `moonRiseSet`

`func moonRiseSet(jdUt1Start: Double, deltaT: Double, latitude: Double, longitude: Double) throws -> DayEvents`

**In plain words:** Tells you when the Moon rises, when it is highest and when it sets on a given day at a given place. The Moon can rise late, so a day can have no moonrise.

### `geocentricObserver`

`func geocentricObserver(latitude: Double, heightM: Double) throws -> ObserverPosition`

**In plain words:** Tells you where an observer stands, as seen from the centre of the Earth. The Earth is a little flat, so this takes more than the latitude. You need it before `topocentric_equatorial`.

### `topocentricEquatorial`

`func topocentricEquatorial(rightAscension: Double, declination: Double, distanceKm: Double, latitude: Double, heightM: Double, localSiderealTime: Double) throws -> Equatorial`

**In plain words:** Tells you where a near body, such as the Moon, appears from your place, and not from the centre of the Earth. You need it when a body is close enough that your position matters.

### `moonIllumination`

`func moonIllumination(jdTt: Double) throws -> MoonIlluminationValues`

**In plain words:** Tells you how lit the Moon is at a given time. It gives the elongation, the phase angle and the lit fraction in one call.

### `nextMoonQuarter`

`func nextMoonQuarter(jdTt: Double) throws -> MoonQuarter`

**In plain words:** Tells you the next new Moon, first quarter, full Moon or last quarter after a given time, and when it happens.

### `refractionFromApparent`

`func refractionFromApparent(altitude: Double, pressureHpa: Double, temperatureC: Double) throws -> Double`

**In plain words:** Tells you how much the air lifts a body that you see at a given height. Use it to find the true height from the height that you see.

### `refractionFromTrue`

`func refractionFromTrue(altitude: Double, pressureHpa: Double, temperatureC: Double) throws -> Double`

**In plain words:** Tells you how much the air lifts a body at a given true height. Use it to find the height that you will see from the true height.

### `riseTransitSet`

`func riseTransitSet(jdUt1Start: Double, deltaT: Double, latitude: Double, longitude: Double, body: @escaping (Double) throws -> BodyState) throws -> DayEvents`

**In plain words:** Finds when any body rises, crosses the meridian and sets in one day at one place. You need it for a body that the library has no ready function for. You give the body as a small function.

### `sunPosition`

`func sunPosition(jdTt: Double) throws -> SunPositionValues`

**In plain words:** Tells you where the Sun is on the sky at a given time. You need it for sunrise, shadows and solar panels.

### `sunRiseSet`

`func sunRiseSet(jdUt1Start: Double, deltaT: Double, latitude: Double, longitude: Double) throws -> DayEvents`

**In plain words:** Tells you when the Sun rises, when it is highest and when it sets on a given day at a given place.

### `twilight`

`func twilight(jdUt1Start: Double, deltaT: Double, latitude: Double, longitude: Double, kind: Int32) throws -> DayEvents`

**In plain words:** Tells you when the sky becomes light in the morning and dark in the evening. You choose how dark: civil, nautical or astronomical.

### `calendarDate`

`func calendarDate(jd: Double) throws -> CalendarDateValues`

**In plain words:** Turns a Julian day number back into a calendar date. You need it to show a result to a person.

### `deltaT`

`func deltaT(year: Double) throws -> Double`

**In plain words:** Tells you how much the Earth's turning differs from a perfect clock in a given year. You need it for the time functions and for sunrise and moonrise.

### `julianDay`

`func julianDay(year: Int32, month: UInt32, day: Double) throws -> Double`

**In plain words:** Turns a calendar date into a Julian day number. You need it when you want to do math with dates. Use it first, before most other functions.

### `ttFromUt1`

`func ttFromUt1(jdUt1: Double, deltaT: Double) throws -> Double`

**In plain words:** Changes a time on the Earth-turning scale (UT1) to the smooth scale (TT). You need it when you have a clock time and a function asks for TT.

### `ut1FromTt`

`func ut1FromTt(jdTt: Double, deltaT: Double) throws -> Double`

**In plain words:** Changes a time on the smooth scale (TT) to the Earth-turning scale (UT1). You need it to go back from an astronomy time to a clock time.

<!-- functions: end generated block -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
