# ricemath-sky, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-sky/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sky/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sky/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sky/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sky/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-sky/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-sky/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sky/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sky/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sky/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sky/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sky/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sky/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sky/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sky/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sky/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sky/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sky/blob/main/vb/README.md)

`ricemath-sky` is a library of astronomy math. A library is a set of ready-made functions that a program can call. You give it a date, a place on Earth, or the position of a star. It gives you back an answer that you can use in your own program.

The library answers everyday questions about the sky. When does the Sun rise at my house? When does it get dark? Is the Moon full tonight? How high is the Moon above the horizon right now?

Weather apps, garden planners, photo planners, boat and hiking tools, and school projects use questions like these. The library reads no data file and needs no network. It is small, and it gives the same answer on every computer.

Example: you want to know when the Sun sets in Denver on a given day. You call `SunRiseSet` with the day, the latitude and the longitude of Denver. It gives you the time of sunrise, solar noon and sunset.

The library is a model, not a perfect copy of the sky. The Sun is correct to about 0.01 degree. The Moon is correct to about 10 arcseconds. That is good enough for planning, for display and for teaching.

In Go, the library is the package `sky`. It is a port of the Rust crate in this repository. It is plain Go code. It uses only the Go standard library and has no other dependency.

## Install

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/sky.svg)](https://pkg.go.dev/ricemath.com/sky)

- **Go version:** Go 1.24 or newer.
- **Platforms:** any platform that Go supports. The package is pure Go. It is built for Linux (amd64, arm64 and s390x), macOS (arm64), Windows (amd64) and WebAssembly (`js/wasm`).
- **Needs:** no cgo, no C compiler and no other Go module.

Get the package:

```sh
go get ricemath.com/sky@latest
```

For a fixed version, use `go get ricemath.com/sky@v<version>`. The file [INSTALL.md](INSTALL.md) has more ways to install.

Import the package in your code:

```go
import sky "ricemath.com/sky"
```

## Quick start

This program is the first checked example of the package. It finds the mean obliquity of the ecliptic at J2000:

```go
package main

import (
	"fmt"

	sky "ricemath.com/sky"
)

func main() {
	angle, err := sky.MeanObliquity(2451545.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("mean obliquity %.10g rad\n", angle)
}
```

It prints:

```text
mean obliquity 0.4090928042 rad
```

This program gets a result. It turns a calendar date into a Julian day and then finds the Sun distance:

```go
package main

import (
	"fmt"

	sky "ricemath.com/sky"
)

func main() {
	jd, err := sky.JulianDay(2000, 1, 1.5)
	if err != nil {
		panic(err)
	}
	sun, err := sky.NewSunPosition(jd)
	if err != nil {
		panic(err)
	}
	fmt.Printf("Julian day %.1f\n", jd)
	fmt.Printf("Sun distance %.6f au\n", sun.Distance)
}
```

It prints:

```text
Julian day 2451545.0
Sun distance 0.983308 au
```

This program shows an error. The year 10000 is outside the range of the library:

```go
package main

import (
	"errors"
	"fmt"

	sky "ricemath.com/sky"
)

func main() {
	_, err := sky.JulianDay(10000, 1, 1.0)
	fmt.Printf("invalid input: %t\n", errors.Is(err, sky.ErrInvalidInput))
	var invalid *sky.InvalidInputError
	if errors.As(err, &invalid) {
		fmt.Printf("field %s: %s\n", invalid.Name, invalid.Reason)
	}
}
```

It prints:

```text
invalid input: true
field year: must be in -9999 ..= 9999
```

## Functions

All angles are in radians. A Julian day is a count of days with a fraction for the time of day. Time inputs say `Ut1` or `Tt` in the name. They are not UTC. Each function returns its result and an `error`. Click a name to read its section.

| Function | Call | Result |
|---|---|---|
| [`JulianDay`](#julianday) | `sky.JulianDay(year int32, month uint32, day float64)` | `float64` |
| [`NewCalendarDate`](#newcalendardate) | `sky.NewCalendarDate(jd float64)` | `CalendarDate` |
| [`DeltaT`](#deltat) | `sky.DeltaT(year float64)` | `float64` |
| [`TtFromUt1`](#ttfromut1) | `sky.TtFromUt1(jdUt1 float64, deltaT float64)` | `float64` |
| [`Ut1FromTt`](#ut1fromtt) | `sky.Ut1FromTt(jdTt float64, deltaT float64)` | `float64` |
| [`MeanObliquity`](#meanobliquity) | `sky.MeanObliquity(jdTt float64)` | `float64` |
| [`NewNutation`](#newnutation) | `sky.NewNutation(jdTt float64)` | `Nutation` |
| [`EclipticToEquatorial`](#ecliptictoequatorial) | `sky.EclipticToEquatorial(longitude float64, latitude float64, obliquity float64)` | `Equatorial` |
| [`EquatorialToHorizontal`](#equatorialtohorizontal) | `sky.EquatorialToHorizontal(hourAngle float64, declination float64, latitude float64)` | `Horizontal` |
| [`GreenwichMeanSiderealTime`](#greenwichmeansiderealtime) | `sky.GreenwichMeanSiderealTime(jdUt1 float64)` | `float64` |
| [`GreenwichApparentSiderealTime`](#greenwichapparentsiderealtime) | `sky.GreenwichApparentSiderealTime(jdUt1 float64, jdTt float64)` | `float64` |
| [`AngularSeparation`](#angularseparation) | `sky.AngularSeparation(ra1 float64, dec1 float64, ra2 float64, dec2 float64)` | `float64` |
| [`NewSunPosition`](#newsunposition) | `sky.NewSunPosition(jdTt float64)` | `SunPosition` |
| [`NewMoonPosition`](#newmoonposition) | `sky.NewMoonPosition(jdTt float64)` | `MoonPosition` |
| [`GeocentricObserver`](#geocentricobserver) | `sky.GeocentricObserver(latitude float64, heightM float64)` | `ObserverPosition` |
| [`TopocentricEquatorial`](#topocentricequatorial) | `sky.TopocentricEquatorial(rightAscension float64, declination float64, distanceKm float64, latitude float64, heightM float64, localSiderealTime float64)` | `Equatorial` |
| [`RefractionFromApparent`](#refractionfromapparent) | `sky.RefractionFromApparent(altitude float64, pressureHpa float64, temperatureC float64)` | `float64` |
| [`RefractionFromTrue`](#refractionfromtrue) | `sky.RefractionFromTrue(altitude float64, pressureHpa float64, temperatureC float64)` | `float64` |
| [`RiseTransitSet`](#risetransitset) | `sky.RiseTransitSet(jdUt1Start float64, deltaT float64, latitude float64, longitude float64, body func(float64) (BodyState, error))` | `DayEvents` |
| [`SunRiseSet`](#sunriseset) | `sky.SunRiseSet(jdUt1Start float64, deltaT float64, latitude float64, longitude float64)` | `DayEvents` |
| [`NewTwilight`](#newtwilight) | `sky.NewTwilight(jdUt1Start float64, deltaT float64, latitude float64, longitude float64, kind Twilight)` | `DayEvents` |
| [`MoonRiseSet`](#moonriseset) | `sky.MoonRiseSet(jdUt1Start float64, deltaT float64, latitude float64, longitude float64)` | `DayEvents` |
| [`PhaseAngle`](#phaseangle) | `sky.PhaseAngle(elongation float64, sunDistanceKm float64, moonDistanceKm float64)` | `float64` |
| [`IlluminatedFraction`](#illuminatedfraction) | `sky.IlluminatedFraction(phaseAngle float64)` | `float64` |
| [`BrightLimbAngle`](#brightlimbangle) | `sky.BrightLimbAngle(sunRightAscension float64, sunDeclination float64, moonRightAscension float64, moonDeclination float64)` | `float64` |
| [`NewMoonIllumination`](#newmoonillumination) | `sky.NewMoonIllumination(jdTt float64)` | `MoonIllumination` |
| [`NextMoonQuarter`](#nextmoonquarter) | `sky.NextMoonQuarter(jdTt float64)` | `MoonQuarter` |

### `JulianDay`

**In plain words:** Turns a calendar date into a Julian day number. You need it when you want to do math with dates. Use it first, before most other functions.

**Call:** `sky.JulianDay(year int32, month uint32, day float64) (float64, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `year` | `int32` | year | whole number, from -9999 to 9999. | Year 0 is 1 BC. |
| `month` | `uint32` | none | whole number, from 1 to 12. | any finite value |
| `day` | `float64` | days | day of the month, with the fraction of the day after the decimal point (0.5 is noon). | From 1 up to, but not including, the number of days in the month plus 1. |

**Result:** `float64`. the Julian day, as a number of days. It has the same time scale as the date that you gave.

**Errors:** `ErrInvalidInput` (type `*InvalidInputError`). Cause: the year is outside -9999 to 9999, the month is outside 1 to 12, or the day is not a number or is outside the days of that month. What you must correct: give each input inside the limits above, then call `JulianDay` again. Test the error with `errors.Is(err, sky.ErrInvalidInput)`, or read `Name` and `Reason` with `errors.As`.

**Example:**

```go
jd, err := sky.JulianDay(2000, 1, 1.5)
if err != nil {
	panic(err)
}
fmt.Printf("%.1f\n", jd)
```

```text
2451545.0
```

**Method:** It counts the days with the rules of the Gregorian calendar, which the library also uses for years before 1582.

### `NewCalendarDate`

**In plain words:** Turns a Julian day number back into a calendar date. You need it to show a result to a person.

**Call:** `sky.NewCalendarDate(jd float64) (CalendarDate, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jd` | `float64` | days | Julian day, in days. | It must give a year from -9999 to 9999. |

**Result:** `CalendarDate`. a `CalendarDate` with `Year`, `Month` and `Day`. The day has the fraction of the day.

**Errors:** `ErrInvalidInput` (type `*InvalidInputError`). Cause: `Jd` is not a number, or it is outside the years -9999 to 9999. What you must correct: give each input inside the limits above, then call `NewCalendarDate` again. Test the error with `errors.Is(err, sky.ErrInvalidInput)`, or read `Name` and `Reason` with `errors.As`.

**Example:**

```go
date, err := sky.NewCalendarDate(2451545.0)
if err != nil {
	panic(err)
}
fmt.Printf("%d-%02d, day %.1f\n", date.Year, date.Month, date.Day)
```

```text
2000-01, day 1.5
```

**Method:** It reverses the day count of `JulianDay`.

### `DeltaT`

**In plain words:** Tells you how much the Earth's turning differs from a perfect clock in a given year. You need it for the time functions and for sunrise and moonrise.

**Call:** `sky.DeltaT(year float64) (float64, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `year` | `float64` | year | year with a fraction (2026.5 is the middle of 2026). | From -9999 to 9999. |

**Result:** `float64`. Delta T, in seconds (TT minus UT1).

**Errors:** `ErrInvalidInput` (type `*InvalidInputError`). Cause: `Year` is not a number, or it is outside -9999 to 9999. What you must correct: give each input inside the limits above, then call `DeltaT` again. Test the error with `errors.Is(err, sky.ErrInvalidInput)`, or read `Name` and `Reason` with `errors.As`.

**Example:**

```go
dt, err := sky.DeltaT(2000.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.4f s\n", dt)
```

```text
63.8600 s
```

**Method:** It uses a fixed rule that is stated in the crate documentation. It is an estimate, and it is less sure for years far from today.

### `TtFromUt1`

**In plain words:** Changes a time on the Earth-turning scale (UT1) to the smooth scale (TT). You need it when you have a clock time and a function asks for TT.

**Call:** `sky.TtFromUt1(jdUt1 float64, deltaT float64) (float64, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jdUt1` | `float64` | days | Julian day in UT1, in days. | any finite value |
| `deltaT` | `float64` | s | TT minus UT1, in seconds. | At most 1000000 in size. |

**Result:** `float64`. the Julian day in TT, in days.

**Errors:** `ErrInvalidInput` (type `*InvalidInputError`). Cause: `JdUt1` is not a number, or `DeltaT` is not a number or is larger than 1000000 seconds in size. What you must correct: give each input inside the limits above, then call `TtFromUt1` again. Test the error with `errors.Is(err, sky.ErrInvalidInput)`, or read `Name` and `Reason` with `errors.As`.

**Example:**

```go
tt, err := sky.TtFromUt1(2451545.0, 64.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", tt)
```

```text
2451545.000741
```

**Method:** It adds `DeltaT`, changed to days, to the Julian day.

### `Ut1FromTt`

**In plain words:** Changes a time on the smooth scale (TT) to the Earth-turning scale (UT1). You need it to go back from an astronomy time to a clock time.

**Call:** `sky.Ut1FromTt(jdTt float64, deltaT float64) (float64, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jdTt` | `float64` | days | Julian day in TT, in days. | any finite value |
| `deltaT` | `float64` | s | TT minus UT1, in seconds. | At most 1000000 in size. |

**Result:** `float64`. the Julian day in UT1, in days.

**Errors:** `ErrInvalidInput` (type `*InvalidInputError`). Cause: `JdTt` is not a number, or `DeltaT` is not a number or is larger than 1000000 seconds in size. What you must correct: give each input inside the limits above, then call `Ut1FromTt` again. Test the error with `errors.Is(err, sky.ErrInvalidInput)`, or read `Name` and `Reason` with `errors.As`.

**Example:**

```go
ut1, err := sky.Ut1FromTt(2451545.0, 64.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", ut1)
```

```text
2451544.999259
```

**Method:** It subtracts `DeltaT`, changed to days, from the Julian day.

### `MeanObliquity`

**In plain words:** Tells you the tilt of the Earth's axis at a given time. You need it to change between ecliptic and equatorial coordinates.

**Call:** `sky.MeanObliquity(jdTt float64) (float64, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jdTt` | `float64` | days | Julian day in TT, in days. | Within 365250 days of J2000.0. |

**Result:** `float64`. the mean tilt of the axis, in radians. It is about 0.409 radians.

**Errors:** `ErrInvalidInput` (type `*InvalidInputError`). Cause: `JdTt` is not a number, or it is more than 365250 days from J2000.0. What you must correct: give each input inside the limits above, then call `MeanObliquity` again. Test the error with `errors.Is(err, sky.ErrInvalidInput)`, or read `Name` and `Reason` with `errors.As`.

**Example:**

```go
angle, err := sky.MeanObliquity(2451545.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g rad\n", angle)
```

```text
0.4090928042 rad
```

**Method:** It evaluates a polynomial in time that gives the slow change of the tilt.

### `NewNutation`

**In plain words:** Tells you how much the Earth's axis wobbles at a given time. You need it when you want sky positions that are exact to a few arcseconds.

**Call:** `sky.NewNutation(jdTt float64) (Nutation, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jdTt` | `float64` | days | Julian day in TT, in days. | Within 365250 days of J2000.0. |

**Result:** `Nutation`. a `Nutation` with `Longitude` and `Obliquity`, both small angles in radians.

**Errors:** `ErrInvalidInput` (type `*InvalidInputError`). Cause: `JdTt` is not a number, or it is more than 365250 days from J2000.0. What you must correct: give each input inside the limits above, then call `NewNutation` again. Test the error with `errors.Is(err, sky.ErrInvalidInput)`, or read `Name` and `Reason` with `errors.As`.

**Example:**

```go
n, err := sky.NewNutation(2451545.0)
if err != nil {
	panic(err)
}
fmt.Printf("longitude %.8g rad, obliquity %.8g rad\n", n.Longitude, n.Obliquity)
```

```text
longitude -6.8025938e-05 rad, obliquity -2.7931899e-05 rad
```

**Method:** It adds the terms of a short series of the wobble.

### `EclipticToEquatorial`

**In plain words:** Changes a place on the sky from ecliptic coordinates to right ascension and declination. You need it when a position comes as a longitude along the Sun's path.

**Call:** `sky.EclipticToEquatorial(longitude float64, latitude float64, obliquity float64) (Equatorial, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `longitude` | `float64` | rad | ecliptic longitude, in radians. | Any finite number. |
| `latitude` | `float64` | rad | ecliptic latitude, in radians. | From -pi/2 to pi/2. |
| `obliquity` | `float64` | rad | tilt of the axis, in radians. | From -pi/2 to pi/2. Use `MeanObliquity`. |

**Result:** `Equatorial`. an `Equatorial` with `RightAscension` (0 up to 2 pi) and `Declination`, in radians.

**Errors:** `ErrInvalidInput` (type `*InvalidInputError`). Cause: an input is not a number, `Latitude` is outside -pi/2 to pi/2, or `Obliquity` is outside -pi/2 to pi/2. What you must correct: give each input inside the limits above, then call `EclipticToEquatorial` again. Test the error with `errors.Is(err, sky.ErrInvalidInput)`, or read `Name` and `Reason` with `errors.As`.

**Example:**

```go
eq, err := sky.EclipticToEquatorial(1.0, 0.1, 0.4090928)
if err != nil {
	panic(err)
}
fmt.Printf("RA %.8g rad, Dec %.8g rad\n", eq.RightAscension, eq.Declination)
```

```text
RA 0.93502396 rad, Dec 0.43856544 rad
```

**Method:** It turns the coordinates about the axis by the angle of the tilt.

### `EquatorialToHorizontal`

**In plain words:** Tells you where in your own sky a body is: its compass direction and its height above the horizon. You need it to point a telescope or to know if a body is up.

**Call:** `sky.EquatorialToHorizontal(hourAngle float64, declination float64, latitude float64) (Horizontal, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hourAngle` | `float64` | rad | hour angle of the body, in radians. | Any finite number. |
| `declination` | `float64` | rad | declination of the body, in radians. | From -pi/2 to pi/2. |
| `latitude` | `float64` | rad | latitude of the observer, in radians. | From -pi/2 to pi/2. |

**Result:** `Horizontal`. a `Horizontal` with `Azimuth` (0 up to 2 pi, from the north to the east) and `Altitude`, in radians.

**Errors:** `ErrInvalidInput` (type `*InvalidInputError`). Cause: an input is not a number, or `Declination` or `Latitude` is outside -pi/2 to pi/2. What you must correct: give each input inside the limits above, then call `EquatorialToHorizontal` again. Test the error with `errors.Is(err, sky.ErrInvalidInput)`, or read `Name` and `Reason` with `errors.As`.

**Example:**

```go
h, err := sky.EquatorialToHorizontal(0.5, 0.3, 0.8)
if err != nil {
	panic(err)
}
fmt.Printf("azimuth %.8g rad, altitude %.8g rad\n", h.Azimuth, h.Altitude)
```

```text
azimuth 4.0000634 rad, altitude 0.92082776 rad
```

**Method:** It turns the equatorial coordinates into the local frame of the observer with spherical trigonometry.

### `GreenwichMeanSiderealTime`

**In plain words:** Tells you which part of the sky is on the meridian at Greenwich, in star time. You need it to find the hour angle of a body.

**Call:** `sky.GreenwichMeanSiderealTime(jdUt1 float64) (float64, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jdUt1` | `float64` | days | Julian day in UT1, in days. | Within 365250 days of J2000.0. |

**Result:** `float64`. the mean sidereal time at Greenwich, in radians, from 0 up to 2 pi.

**Errors:** `ErrInvalidInput` (type `*InvalidInputError`). Cause: `JdUt1` is not a number, or it is more than 365250 days from J2000.0. What you must correct: give each input inside the limits above, then call `GreenwichMeanSiderealTime` again. Test the error with `errors.Is(err, sky.ErrInvalidInput)`, or read `Name` and `Reason` with `errors.As`.

**Example:**

```go
t, err := sky.GreenwichMeanSiderealTime(2451545.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g rad\n", t)
```

```text
4.894961213 rad
```

**Method:** It evaluates a polynomial in time that gives the angle of the Earth.

### `GreenwichApparentSiderealTime`

**In plain words:** Tells you the star time at Greenwich with the wobble of the axis included. Use it when you need the most exact answer.

**Call:** `sky.GreenwichApparentSiderealTime(jdUt1 float64, jdTt float64) (float64, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jdUt1` | `float64` | days | Julian day in UT1, in days. | Within 365250 days of J2000.0. |
| `jdTt` | `float64` | days | the same instant in TT, in days. | Within 365250 days of J2000.0. |

**Result:** `float64`. the apparent sidereal time at Greenwich, in radians, from 0 up to 2 pi.

**Errors:** `ErrInvalidInput` (type `*InvalidInputError`). Cause: `JdUt1` or `JdTt` is not a number, or is more than 365250 days from J2000.0. What you must correct: give each input inside the limits above, then call `GreenwichApparentSiderealTime` again. Test the error with `errors.Is(err, sky.ErrInvalidInput)`, or read `Name` and `Reason` with `errors.As`.

**Example:**

```go
t, err := sky.GreenwichApparentSiderealTime(2451545.0, 2451545.000743)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g rad\n", t)
```

```text
4.894898799 rad
```

**Method:** It adds the effect of the nutation to the mean sidereal time.

### `AngularSeparation`

**In plain words:** Tells you how far apart two points on the sky are, as an angle. You need it to ask if two bodies are close.

**Call:** `sky.AngularSeparation(ra1 float64, dec1 float64, ra2 float64, dec2 float64) (float64, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ra1` | `float64` | rad | right ascensions of the two points, in radians. | Any finite number. |
| `dec1` | `float64` | rad | declinations of the two points, in radians. | From -pi/2 to pi/2. |
| `ra2` | `float64` | rad | right ascensions of the two points, in radians. | Any finite number. |
| `dec2` | `float64` | rad | declinations of the two points, in radians. | From -pi/2 to pi/2. |

**Result:** `float64`. the angle between the two points, in radians, from 0 to pi.

**Errors:** `ErrInvalidInput` (type `*InvalidInputError`). Cause: an input is not a number, or a declination is outside -pi/2 to pi/2. What you must correct: give each input inside the limits above, then call `AngularSeparation` again. Test the error with `errors.Is(err, sky.ErrInvalidInput)`, or read `Name` and `Reason` with `errors.As`.

**Example:**

```go
d, err := sky.AngularSeparation(0.0, 0.0, 1.0, 0.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g rad\n", d)
```

```text
1 rad
```

**Method:** It uses a formula of spherical trigonometry that stays exact for very small angles.

### `NewSunPosition`

**In plain words:** Tells you where the Sun is on the sky at a given time. You need it for sunrise, shadows and solar panels.

**Call:** `sky.NewSunPosition(jdTt float64) (SunPosition, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jdTt` | `float64` | days | Julian day in TT, in days. | Within 365250 days of J2000.0. |

**Result:** `SunPosition`. a `SunPosition` with `TrueLongitude`, `ApparentLongitude`, `Distance` (in astronomical units), `RightAscension` and `Declination`. Angles are in radians. The error is about 0.01 degree.

**Errors:** `ErrInvalidInput` (type `*InvalidInputError`). Cause: `JdTt` is not a number, or it is more than 365250 days from J2000.0. What you must correct: give each input inside the limits above, then call `NewSunPosition` again. Test the error with `errors.Is(err, sky.ErrInvalidInput)`, or read `Name` and `Reason` with `errors.As`.

**Example:**

```go
sun, err := sky.NewSunPosition(2451545.0)
if err != nil {
	panic(err)
}
fmt.Printf("apparent longitude %.8g rad, distance %.8g au\n", sun.ApparentLongitude, sun.Distance)
```

```text
apparent longitude 4.8934242 rad, distance 0.98330843 au
```

**Method:** It sums a short series for the orbit of the Earth and corrects the result for the wobble and for the speed of light.

### `NewMoonPosition`

**In plain words:** Tells you where the Moon is on the sky at a given time, and how far away it is. You need it for moonrise, eclipses and tides.

**Call:** `sky.NewMoonPosition(jdTt float64) (MoonPosition, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jdTt` | `float64` | days | Julian day in TT, in days. | Within 365250 days of J2000.0. |

**Result:** `MoonPosition`. a `MoonPosition` with ecliptic `Longitude`, `Latitude` and `ApparentLongitude`, `RightAscension`, `Declination`, `Parallax` (all in radians) and `Distance` (in kilometres). The error is about 10 arcseconds.

**Errors:** `ErrInvalidInput` (type `*InvalidInputError`). Cause: `JdTt` is not a number, or it is more than 365250 days from J2000.0. What you must correct: give each input inside the limits above, then call `NewMoonPosition` again. Test the error with `errors.Is(err, sky.ErrInvalidInput)`, or read `Name` and `Reason` with `errors.As`.

**Example:**

```go
moon, err := sky.NewMoonPosition(2451545.0)
if err != nil {
	panic(err)
}
fmt.Printf("longitude %.8g rad, distance %.8g km\n", moon.Longitude, moon.Distance)
```

```text
longitude 3.8976468 rad, distance 402444.81 km
```

**Method:** It sums the terms of a shortened lunar series.

### `GeocentricObserver`

**In plain words:** Tells you where an observer stands, as seen from the centre of the Earth. The Earth is a little flat, so this takes more than the latitude. You need it before `topocentric_equatorial`.

**Call:** `sky.GeocentricObserver(latitude float64, heightM float64) (ObserverPosition, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `latitude` | `float64` | rad | geodetic latitude, in radians. | From -pi/2 to pi/2. |
| `heightM` | `float64` | m | height above sea level, in metres. | From -10000 to 100000. |

**Result:** `ObserverPosition`. an `ObserverPosition` with `RhoSin` and `RhoCos`. They are lengths in units of the equatorial radius of the Earth.

**Errors:** `ErrInvalidInput` (type `*InvalidInputError`). Cause: an input is not a number, `Latitude` is outside -pi/2 to pi/2, or `HeightM` is outside -10000 to 100000. What you must correct: give each input inside the limits above, then call `GeocentricObserver` again. Test the error with `errors.Is(err, sky.ErrInvalidInput)`, or read `Name` and `Reason` with `errors.As`.

**Example:**

```go
o, err := sky.GeocentricObserver(0.8, 100.0)
if err != nil {
	panic(err)
}
fmt.Printf("rhoSin %.8g, rhoCos %.8g\n", o.RhoSin, o.RhoCos)
```

```text
rhoSin 0.71379561, rhoCos 0.69792079
```

**Method:** It uses the flattened shape of the Earth to find the distances from the equator plane and from the polar axis.

### `TopocentricEquatorial`

**In plain words:** Tells you where a near body, such as the Moon, appears from your place, and not from the centre of the Earth. You need it when a body is close enough that your position matters.

**Call:** `sky.TopocentricEquatorial(rightAscension float64, declination float64, distanceKm float64, latitude float64, heightM float64, localSiderealTime float64) (Equatorial, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `rightAscension` | `float64` | rad | right ascension seen from the centre of the Earth, in radians. | any finite value |
| `declination` | `float64` | rad | declination seen from the centre of the Earth, in radians. | From -pi/2 to pi/2. |
| `distanceKm` | `float64` | m | distance of the body, in kilometres. | It must be above 0. |
| `latitude` | `float64` | rad | geodetic latitude of the observer, in radians. | From -pi/2 to pi/2. |
| `heightM` | `float64` | m | height of the observer, in metres. | From -10000 to 100000. |
| `localSiderealTime` | `float64` | rad | sidereal time at the observer, in radians. | any finite value |

**Result:** `Equatorial`. an `Equatorial` with the new `RightAscension` and `Declination`, in radians.

**Errors:** `ErrInvalidInput` (type `*InvalidInputError`). Cause: an input is not a number or is outside its range. The error names the first input that fails. What you must correct: give each input inside the limits above, then call `TopocentricEquatorial` again. Test the error with `errors.Is(err, sky.ErrInvalidInput)`, or read `Name` and `Reason` with `errors.As`.

**Example:**

```go
eq, err := sky.TopocentricEquatorial(1.0, 0.2, 384400.0, 0.8, 100.0, 1.2)
if err != nil {
	panic(err)
}
fmt.Printf("RA %.8g rad, Dec %.8g rad\n", eq.RightAscension, eq.Declination)
```

```text
RA 0.99762508 rad, Dec 0.19051924 rad
```

**Method:** It subtracts the parallax shift that the position of the observer causes.

### `RefractionFromApparent`

**In plain words:** Tells you how much the air lifts a body that you see at a given height. Use it to find the true height from the height that you see.

**Call:** `sky.RefractionFromApparent(altitude float64, pressureHpa float64, temperatureC float64) (float64, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | `float64` | rad | the height that you see above the horizon, in radians. | From -2 degrees to pi/2. |
| `pressureHpa` | `float64` | none | air pressure, in hectopascals. | Zero or more. |
| `temperatureC` | `float64` | deg C | air temperature, in degrees Celsius. | Above -273. |

**Result:** `float64`. the lift by the air, in radians.

**Errors:** `ErrInvalidInput` (type `*InvalidInputError`). Cause: an input is not a number, `Altitude` is outside its range, `PressureHpa` is below 0, or `TemperatureC` is not above -273. What you must correct: give each input inside the limits above, then call `RefractionFromApparent` again. Test the error with `errors.Is(err, sky.ErrInvalidInput)`, or read `Name` and `Reason` with `errors.As`.

**Example:**

```go
r, err := sky.RefractionFromApparent(0.2, 1010.0, 10.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.8g rad\n", r)
```

```text
0.0013779689 rad
```

**Method:** It uses an empirical formula for the bending of light, scaled for pressure and temperature.

### `RefractionFromTrue`

**In plain words:** Tells you how much the air lifts a body at a given true height. Use it to find the height that you will see from the true height.

**Call:** `sky.RefractionFromTrue(altitude float64, pressureHpa float64, temperatureC float64) (float64, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | `float64` | rad | the true height above the horizon, in radians. | From -2 degrees to pi/2. |
| `pressureHpa` | `float64` | none | air pressure, in hectopascals. | Zero or more. |
| `temperatureC` | `float64` | deg C | air temperature, in degrees Celsius. | Above -273. |

**Result:** `float64`. the lift by the air, in radians.

**Errors:** `ErrInvalidInput` (type `*InvalidInputError`). Cause: an input is not a number, `Altitude` is outside its range, `PressureHpa` is below 0, or `TemperatureC` is not above -273. What you must correct: give each input inside the limits above, then call `RefractionFromTrue` again. Test the error with `errors.Is(err, sky.ErrInvalidInput)`, or read `Name` and `Reason` with `errors.As`.

**Example:**

```go
r, err := sky.RefractionFromTrue(0.2, 1010.0, 10.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.8g rad\n", r)
```

```text
0.0013862769 rad
```

**Method:** It uses an empirical formula for the bending of light, scaled for pressure and temperature.

### `RiseTransitSet`

**In plain words:** Finds when any body rises, crosses the meridian and sets in one day at one place. You need it for a body that the library has no ready function for. You give the body as a small function.

**Call:** `sky.RiseTransitSet(jdUt1Start float64, deltaT float64, latitude float64, longitude float64, body func(float64) (BodyState, error)) (DayEvents, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jdUt1Start` | `float64` | days | start of the day, as a UT1 Julian day. | Within 365250 days of J2000.0. |
| `deltaT` | `float64` | s | TT minus UT1, in seconds. | At most 1000000 in size. |
| `latitude` | `float64` | rad | geodetic latitude, in radians. | From -pi/2 to pi/2. |
| `longitude` | `float64` | rad | longitude, in radians. | East is positive. At most 2 pi in size. |
| `body` | `func(float64) (BodyState, error)` | none | a function that gives a `BodyState` (right ascension, declination and the standard altitude of the event) for a TT time. | any finite value |

**Result:** `DayEvents`. a `DayEvents` with `Rise`, `Transit` and `Set`. Each is a time or `nil` when the event does not happen that day. `nil` is not an error.

**Errors:** `ErrInvalidInput` (type `*InvalidInputError`) and `ErrNoValue` (type `*NoValueError`). Cause: an input is not a number or is outside its range. It also fails when `Body` gives a value that is not finite or a declination above pi/2 in size, or when `Body` itself fails. What you must correct: give each input inside the limits above, then call `RiseTransitSet` again. Test the error with `errors.Is(err, sky.ErrInvalidInput)`, or read `Name` and `Reason` with `errors.As`.

**Example:**

```go
body := func(float64) (sky.BodyState, error) {
	return sky.BodyState{RightAscension: 1.0, Declination: 0.3, StandardAltitude: -0.0098907809}, nil
}
ev, err := sky.RiseTransitSet(2451544.5, 63.86, 0.0, 0.0, body)
if err != nil {
	panic(err)
}
if ev.Rise != nil {
	fmt.Printf("rise %.4f UT1\n", *ev.Rise)
}
```

```text
rise 2451545.1281 UT1
```

**Method:** It samples the height of the body through the day and refines each crossing of the standard altitude.

### `SunRiseSet`

**In plain words:** Tells you when the Sun rises, when it is highest and when it sets on a given day at a given place.

**Call:** `sky.SunRiseSet(jdUt1Start float64, deltaT float64, latitude float64, longitude float64) (DayEvents, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jdUt1Start` | `float64` | days | start of the day, as a UT1 Julian day. | Within 365250 days of J2000.0. |
| `deltaT` | `float64` | s | TT minus UT1, in seconds. | At most 1000000 in size. |
| `latitude` | `float64` | rad | geodetic latitude, in radians. | From -pi/2 to pi/2. |
| `longitude` | `float64` | rad | longitude, in radians. | East is positive. At most 2 pi in size. |

**Result:** `DayEvents`. a `DayEvents` with `Rise`, `Transit` and `Set` as UT1 Julian days. Near the poles, in polar day or night, `Rise` and `Set` can be `nil`.

**Errors:** `ErrInvalidInput` (type `*InvalidInputError`) and `ErrNoValue` (type `*NoValueError`). Cause: an input is not a number or is outside its range, or the Sun position has no value. What you must correct: give each input inside the limits above, then call `SunRiseSet` again. Test the error with `errors.Is(err, sky.ErrInvalidInput)`, or read `Name` and `Reason` with `errors.As`.

**Example:**

```go
ev, err := sky.SunRiseSet(2451544.5, 64.0, 0.7, 0.0)
if err != nil {
	panic(err)
}
if ev.Rise != nil && ev.Set != nil {
	fmt.Printf("rise %.4f, set %.4f UT1\n", *ev.Rise, *ev.Set)
}
```

```text
rise 2451544.8071, set 2451545.1976 UT1
```

**Method:** It calls `RiseTransitSet` with the Sun and the standard altitude of -50 arcminutes.

### `NewTwilight`

**In plain words:** Tells you when the sky becomes light in the morning and dark in the evening. You choose how dark: civil, nautical or astronomical.

**Call:** `sky.NewTwilight(jdUt1Start float64, deltaT float64, latitude float64, longitude float64, kind Twilight) (DayEvents, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jdUt1Start` | `float64` | days | start of the day, as a UT1 Julian day. | Within 365250 days of J2000.0. |
| `deltaT` | `float64` | s | TT minus UT1, in seconds. | At most 1000000 in size. |
| `latitude` | `float64` | rad | geodetic latitude, in radians. | From -pi/2 to pi/2. |
| `longitude` | `float64` | rad | longitude, in radians. | East is positive. At most 2 pi in size. |
| `kind` | `Twilight` | none | `TwilightCivil` (Sun 6 degrees below the horizon), `TwilightNautical` (12 degrees) or `TwilightAstronomical` (18 degrees). | any finite value |

**Result:** `DayEvents`. a `DayEvents`. `Rise` is dawn, `Transit` is solar noon and `Set` is dusk. A missing event is `nil`.

**Errors:** `ErrInvalidInput` (type `*InvalidInputError`) and `ErrNoValue` (type `*NoValueError`). Cause: an input is not a number or is outside its range, or the Sun position has no value. What you must correct: give each input inside the limits above, then call `NewTwilight` again. Test the error with `errors.Is(err, sky.ErrInvalidInput)`, or read `Name` and `Reason` with `errors.As`.

**Example:**

```go
ev, err := sky.NewTwilight(2451544.5, 64.0, 0.7, 0.0, sky.TwilightCivil)
if err != nil {
	panic(err)
}
if ev.Rise != nil && ev.Set != nil {
	fmt.Printf("dawn %.4f, dusk %.4f UT1\n", *ev.Rise, *ev.Set)
}
```

```text
dawn 2451544.7859, dusk 2451545.2188 UT1
```

**Method:** It calls `RiseTransitSet` with the Sun, at the depression that you chose.

### `MoonRiseSet`

**In plain words:** Tells you when the Moon rises, when it is highest and when it sets on a given day at a given place. The Moon can rise late, so a day can have no moonrise.

**Call:** `sky.MoonRiseSet(jdUt1Start float64, deltaT float64, latitude float64, longitude float64) (DayEvents, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jdUt1Start` | `float64` | days | start of the day, as a UT1 Julian day. | Within 365250 days of J2000.0. |
| `deltaT` | `float64` | s | TT minus UT1, in seconds. | At most 1000000 in size. |
| `latitude` | `float64` | rad | geodetic latitude, in radians. | From -pi/2 to pi/2. |
| `longitude` | `float64` | rad | longitude, in radians. | East is positive. At most 2 pi in size. |

**Result:** `DayEvents`. a `DayEvents` with `Rise`, `Transit` and `Set`. A missing event is `nil`.

**Errors:** `ErrInvalidInput` (type `*InvalidInputError`) and `ErrNoValue` (type `*NoValueError`). Cause: an input is not a number or is outside its range, or the Moon state is not finite. What you must correct: give each input inside the limits above, then call `MoonRiseSet` again. Test the error with `errors.Is(err, sky.ErrInvalidInput)`, or read `Name` and `Reason` with `errors.As`.

**Example:**

```go
ev, err := sky.MoonRiseSet(2451544.5, 64.0, 0.7, 0.0)
if err != nil {
	panic(err)
}
if ev.Rise != nil && ev.Set != nil {
	fmt.Printf("rise %.4f, set %.4f UT1\n", *ev.Rise, *ev.Set)
}
```

```text
rise 2451544.5997, set 2451545.0639 UT1
```

**Method:** It calls `RiseTransitSet` with the position of the Moon.

### `PhaseAngle`

**In plain words:** Tells you the angle Sun-Moon-Earth, seen from the Moon. It is small when the Moon looks full and large when it looks new.

**Call:** `sky.PhaseAngle(elongation float64, sunDistanceKm float64, moonDistanceKm float64) (float64, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `elongation` | `float64` | rad | angle between the Sun and the Moon in the sky, in radians. | From 0 to pi. |
| `sunDistanceKm` | `float64` | m | distance from the Earth to the Sun, in kilometres. | Above 0. |
| `moonDistanceKm` | `float64` | m | distance from the Earth to the Moon, in kilometres. | Above 0. |

**Result:** `float64`. the phase angle, in radians, from 0 to pi.

**Errors:** `ErrInvalidInput` (type `*InvalidInputError`). Cause: an input is not a number, `Elongation` is outside 0 to pi, or a distance is not above 0. What you must correct: give each input inside the limits above, then call `PhaseAngle` again. Test the error with `errors.Is(err, sky.ErrInvalidInput)`, or read `Name` and `Reason` with `errors.As`.

**Example:**

```go
a, err := sky.PhaseAngle(1e-08, 147100000.0, 356500.0)
if err != nil {
	panic(err)
}
fmt.Printf("%.10g rad\n", a)
```

```text
3.141592644 rad
```

**Method:** It solves the triangle Earth-Moon-Sun.

### `IlluminatedFraction`

**In plain words:** Tells you how much of the Moon's face is lit, from 0 (dark) to 1 (fully lit). You need it to draw the Moon or to say how bright the night is.

**Call:** `sky.IlluminatedFraction(phaseAngle float64) (float64, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `phaseAngle` | `float64` | rad | phase angle, in radians. | From 0 to pi. |

**Result:** `float64`. the lit fraction, from 0 to 1.

**Errors:** `ErrInvalidInput` (type `*InvalidInputError`). Cause: `PhaseAngle` is not a number, or it is outside 0 to pi. What you must correct: give each input inside the limits above, then call `IlluminatedFraction` again. Test the error with `errors.Is(err, sky.ErrInvalidInput)`, or read `Name` and `Reason` with `errors.As`.

**Example:**

```go
f, err := sky.IlluminatedFraction(1.5707963)
if err != nil {
	panic(err)
}
fmt.Printf("%.6f\n", f)
```

```text
0.500000
```

**Method:** It evaluates (1 + cos of the phase angle) divided by 2.

### `BrightLimbAngle`

**In plain words:** Tells you which way the lit edge of the Moon points in the sky. You need it to draw the Moon with the right tilt.

**Call:** `sky.BrightLimbAngle(sunRightAscension float64, sunDeclination float64, moonRightAscension float64, moonDeclination float64) (float64, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sunRightAscension` | `float64` | rad | right ascension of the Sun, in radians. | any finite value |
| `sunDeclination` | `float64` | rad | declination of the Sun, in radians. | From -pi/2 to pi/2. |
| `moonRightAscension` | `float64` | rad | right ascension of the Moon, in radians. | any finite value |
| `moonDeclination` | `float64` | rad | declination of the Moon, in radians. | From -pi/2 to pi/2. |

**Result:** `float64`. the angle of the lit edge, in radians. It is measured from the north point of the Moon to the east.

**Errors:** `ErrInvalidInput` (type `*InvalidInputError`). Cause: an input is not a number, or a declination is outside -pi/2 to pi/2. What you must correct: give each input inside the limits above, then call `BrightLimbAngle` again. Test the error with `errors.Is(err, sky.ErrInvalidInput)`, or read `Name` and `Reason` with `errors.As`.

**Example:**

```go
a, err := sky.BrightLimbAngle(1.0, 0.2, 1.3, 0.1)
if err != nil {
	panic(err)
}
fmt.Printf("%.8g rad\n", a)
```

```text
5.0577515 rad
```

**Method:** It uses a formula of spherical trigonometry on the positions of the Sun and the Moon.

### `NewMoonIllumination`

**In plain words:** Tells you how lit the Moon is at a given time. It gives the elongation, the phase angle and the lit fraction in one call.

**Call:** `sky.NewMoonIllumination(jdTt float64) (MoonIllumination, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jdTt` | `float64` | days | Julian day in TT, in days. | Within 365250 days of J2000.0. |

**Result:** `MoonIllumination`. a `MoonIllumination` with `Elongation`, `PhaseAngle` (both in radians) and `IlluminatedFraction` (from 0 to 1).

**Errors:** `ErrInvalidInput` (type `*InvalidInputError`). Cause: `JdTt` is not a number, or it is more than 365250 days from J2000.0. What you must correct: give each input inside the limits above, then call `NewMoonIllumination` again. Test the error with `errors.Is(err, sky.ErrInvalidInput)`, or read `Name` and `Reason` with `errors.As`.

**Example:**

```go
m, err := sky.NewMoonIllumination(2451545.0)
if err != nil {
	panic(err)
}
fmt.Printf("elongation %.6g rad, fraction %.6g\n", m.Elongation, m.IlluminatedFraction)
```

```text
elongation 0.998481 rad, fraction 0.230179
```

**Method:** It finds the Sun and the Moon with `SunPosition` and `MoonPosition`, then it finds the phase from the angle between them.

### `NextMoonQuarter`

**In plain words:** Tells you the next new Moon, first quarter, full Moon or last quarter after a given time, and when it happens.

**Call:** `sky.NextMoonQuarter(jdTt float64) (MoonQuarter, error)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `jdTt` | `float64` | days | Julian day in TT, in days. | Within 365250 days of J2000.0. The search needs up to ten more days inside that range. |

**Result:** `MoonQuarter`. a `MoonQuarter` with `Quarter` (`QuarterNew`, `QuarterFirstQuarter`, `QuarterFull` or `QuarterLastQuarter`) and `JdTt`, the time of the event in TT.

**Errors:** `ErrInvalidInput` (type `*InvalidInputError`) and `ErrNoConvergence` (type `*NoConvergenceError`). Cause: `JdTt` is not a number, the search leaves the range, or the search finds no quarter in ten days. What you must correct: give each input inside the limits above, then call `NextMoonQuarter` again. Test the error with `errors.Is(err, sky.ErrInvalidInput)`, or read `Name` and `Reason` with `errors.As`.

**Example:**

```go
q, err := sky.NextMoonQuarter(2451545.0)
if err != nil {
	panic(err)
}
fmt.Printf("%v at %.4f TT\n", q.Quarter, q.JdTt)
```

```text
New at 2451550.2603 TT
```

**Method:** It steps forward in time and then bisects, which means it halves the search window, until the Moon and Sun longitudes have the angle of the quarter.

### Other functions

The Go package has more functions than the 27 above. Each one returns its result and an `error`.

| Function | Call | Result |
|---|---|---|
| `EquatorialToEcliptic` | `sky.EquatorialToEcliptic(rightAscension, declination, obliquity float64) (Ecliptic, error)` | coordinates/corrections, rad |
| `HorizontalToEquatorial` | `sky.HorizontalToEquatorial(azimuth, altitude, latitude float64) (HourAngleDeclination, error)` | coordinates/corrections, rad |
| `ParallacticAngle` | `sky.ParallacticAngle(hourAngle, declination, latitude float64) (float64, error)` | rad |
| `PrecessEquatorial` | `sky.PrecessEquatorial(rightAscension, declination, jdTtFrom, jdTtTo float64) (Equatorial, error)` | coordinates/corrections, rad |
| `EquatorialToGalactic` | `sky.EquatorialToGalactic(rightAscension, declination float64) (Galactic, error)` | coordinates/corrections, rad |
| `GalacticToEquatorial` | `sky.GalacticToEquatorial(longitude, latitude float64) (Equatorial, error)` | coordinates/corrections, rad |
| `DayOfWeek` | `sky.DayOfWeek(jd float64) (uint32, error)` | Sunday = 0 through Saturday = 6 |
| `DayOfYear` | `sky.DayOfYear(year int32, month, day uint32) (uint32, error)` | Gregorian ordinal day, 1–366 |
| `GregorianEaster` | `sky.GregorianEaster(year int32) (month, day uint32, err error)` | Gregorian month and day |
| `JdFromUnix` | `sky.JdFromUnix(seconds float64) (float64, error)` | Julian days (scale preserved; Unix excludes leap seconds) |
| `UnixFromJd` | `sky.UnixFromJd(jd float64) (float64, error)` | Unix seconds, excluding leap seconds |
| `EquationOfTime` | `sky.EquationOfTime(jdTt float64) (float64, error)` | rad |
| `SunHourAngle` | `sky.SunHourAngle(jdUt1, deltaT, longitude float64) (float64, error)` | rad |
| `SunHorizontal` | `sky.SunHorizontal(jdUt1, deltaT, latitude, longitude float64) (Horizontal, error)` | coordinates/corrections, rad |
| `MoonTopocentric` | `sky.MoonTopocentric(jdUt1, deltaT, latitude, longitude, heightM float64) (Equatorial, error)` | coordinates/corrections, rad |
| `MoonHorizontal` | `sky.MoonHorizontal(jdUt1, deltaT, latitude, longitude, heightM float64) (Horizontal, error)` | coordinates/corrections, rad |
| `NextMoonApsis` | `sky.NextMoonApsis(jdTt float64) (MoonApsis, error)` | perigee flag, TT Julian day, distance: km |
| `NextMoonNode` | `sky.NextMoonNode(jdTt float64) (MoonNode, error)` | ascending flag and TT Julian day |
| `LunarShadowRadii` | `sky.LunarShadowRadii(jdTt float64) (float64, float64, error)` | umbra, penumbra angular radii: rad |
| `NextLunarEclipse` | `sky.NextLunarEclipse(jdTt float64) (LunarEclipse, error)` | kind, TT Julian day, separation: rad; magnitudes: lunar diameters |
| `NextSolarEclipse` | `sky.NextSolarEclipse(jdTt float64) (SolarEclipse, error)` | kind, TT Julian day, axis distance: Earth equatorial radii |
| `NewLocalSolarEclipse` | `sky.NewLocalSolarEclipse(jdTt, deltaT, latitude, longitude, heightM float64) (*LocalSolarEclipse, error)` | contacts, magnitude and Moon/Sun ratio; nil when the disks do not overlap |
| `NextSolarLongitude` | `sky.NextSolarLongitude(jdTt, longitude float64) (float64, error)` | TT Julian days |
| `EquinoxSolstice` | `sky.EquinoxSolstice(year int32, k uint32) (float64, error)` | TT Julian days |

## Batch calls through C

The `cgo` package, built with `-tags ricemath_capi`, provides
`MeanObliquityBatch`, `GreenwichMeanSiderealTimeBatch`, `IlluminatedFractionBatch`,
`TtFromUt1Batch` and `Ut1FromTtBatch`. Each takes `[]float64` inputs and returns
`([]float64, error)` using one C batch call. The time conversions take two slices
of equal length. Empty slices return empty results. An invalid element becomes
NaN; other elements are still computed. Use `errors.As` to obtain `*BatchError`:
`HasIndex` and `Index` identify the first invalid row, and `Unwrap` exposes its
scalar error. A length mismatch returns an error with `HasIndex == false`.

## Errors

Each function that can fail returns an `error` as its last value. The error is one of three kinds:

| Sentinel | Concrete type | Text | Meaning |
|---|---|---|---|
| `ErrInvalidInput` | `*InvalidInputError` | `invalid input {name}: {reason}` | An input is outside its limits. `Name` is the input. |
| `ErrNoValue` | `*NoValueError` | `no value: {reason}` | The result has no finite value. |
| `ErrNoConvergence` | `*NoConvergenceError` | `no convergence: {reason}` | A search did not find its answer in the allowed steps. |

- Use `errors.Is(err, sky.ErrInvalidInput)` to find the kind of an error. It also works for a wrapped error.
- Use `errors.As(err, &invalid)` with `var invalid *sky.InvalidInputError` to read `Name` and `Reason`.
- The second program in Quick start shows both calls.

## Number types

- Real inputs and results are `float64`.
- Calendar years are `int32`. Months and integer days are `uint32`.
- Choices are named integer types, for example `Twilight` and `Quarter`. Use the named constants, such as `sky.TwilightCivil`.
- A result with several parts is a struct. Its fields use CamelCase names. For example, `jd_tt` is `JdTt`.
- A time that may not happen, such as a sunrise, is a `*float64`. It is `nil` when the event does not happen. This is not an error.
- The package has no single-precision (`float32`) functions. Convert a `float32` to `float64` before you call a function.
- Constants: `sky.J2000` is the Julian day 2451545.0. `sky.JDSpan` is 365250 days, the limit around `J2000` for most inputs. `sky.Version` is the version text.

## Accuracy

- The Sun is correct to about 0.01 degree. The Moon is correct to about 10 arcseconds. This is good for planning, display and teaching.
- The [validation report](https://github.com/ricemath/ricemath-sky/blob/main/docs/validation-report.json) compares the 27 functions with a calculation at 40 digits (mpmath) on 3484 test rows. 262 rows test errors and 140 rows test events that do not happen.
- The largest error is 0.9229 of its allowed tolerance. The limit is 1.
- The Go tests replay the same rows with the same tolerances.
- No one measured the accuracy against a real ephemeris. No one compared the results with an independent astronomy package.

## Release notes

Versions: a release is the git tag `go/v<version>`, for example `go/v0.1.2`. The version is the version of the Rust crate. Version 0 makes no promise of stability. See [CHANGELOG.md](CHANGELOG.md).

Newest first. These are the changes that a user of Go can see. The [full list](https://github.com/ricemath/ricemath-sky/blob/main/CHANGELOG.md) has all languages.

- **0.1.2:** the first Go release. It has the 27 functions of the library and more. Install it with `go get ricemath.com/sky@latest`.
- **Unreleased:** a plain-language page for every function.
- The 27 functions are the same as in the Rust crate `ricemath-sky` 0.1.0 and 0.1.1 (2026-12-08).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-sky/issues).

Documentation: https://pkg.go.dev/ricemath.com/sky and the [Go page](https://github.com/ricemath/ricemath-sky/blob/HEAD/docs/go.md).

Licence: MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).

## Technical notes

For maintainers. The text below shows how the package is made and checked.

- The Go functions follow the steps of the Rust code with the same number types. Go uses `math` from the standard library. Rust uses `libm`. The two can differ in the last bits. The lunar polynomial uses `math.FMA`.
- The Go tests read the generated test tables in `tests/` and replay each row with the tolerance of the row. They need no third-party Go module.
- Run the checks from `go/`: `go build ./...`, `go vet ./...` and `CGO_ENABLED=1 go test -race -count=1 ./...`. Run the whole gate from the repository root with `tools/gate.sh`.
- This page is checked by `TestReadmeExamples` in `go/readme_test.go`. It runs each example and compares the printed result with the text block after it.
- The optional package `skycgo` (`go/cgo`) calls the Rust C library for the same 27 functions. Build the library first with `cargo build --release -p ricemath-sky-capi`. See [docs/go.md](https://github.com/ricemath/ricemath-sky/blob/main/docs/go.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### `SunTimes`

`sky.SunTimes(year int32, month, day uint32, utcOffsetHours, latitudeDeg,
longitudeDeg float64) (SunTimesValues, error)` returns sunrise, solar noon,
sunset and three kinds of dawn and dusk for one local calendar day.
The UTC offset includes summer time and is in [-14, 14] hours. Latitude and
longitude are degrees north and east, in [-90, 90] and [-180, 180]. The date
must exist and the solar model must support it (years 1000 to 3000).

The nine event fields are pointers to local clock hours from 0 to 24, or nil
when absent. `DayLength` is in hours; `DeltaT` is in seconds. `Kind` is
`Normal`, `PolarDay` or `PolarNight`. Calendar errors precede offset, latitude
and longitude errors; model errors propagate. UTC approximates UT1, with a
flat horizon and normal refraction. Call, for example,
`times, err := sky.SunTimes(2026, 6, 21, 1, 51.5, -0.1)`.
