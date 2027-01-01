# Go package

`go/` is a pure Go port of every public function of the Rust crate, with package name `sky`. It uses the Go standard library only. Install it from the module proxy.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Module, constants, errors and fixture reader | done |
| 2 | Time and calendar | done |
| 3 | Frames and coordinate transformations | done |
| 4 | Sun and Moon positions | done |
| 5 | Parallax, refraction and illumination geometry | done |
| 6 | Event search, lunar events and phases | done |
| 7 | Solar events and function coverage | done |
| 8 | Document, checked examples and README | done |
| 9 | cgo package | done |

## Use

Use Go 1.24 or newer. The module path is `ricemath.com/sky`; import it as package `sky` with `import "ricemath.com/sky"`.

Install the package from the module proxy:

```sh
go get ricemath.com/sky@latest
```

See [go/README.md](../go/README.md) for the user page and [go/INSTALL.md](../go/INSTALL.md) for more ways to install.

## API

All real inputs and outputs are `float64` (Rust `f64`). Calendar years are `int32` (Rust `i32`), months and integer days are `uint32` (Rust `u32`). Enum selectors are named Go integer types. Fallible functions return their result followed by `error`; `GregorianEaster` and `LunarShadowRadii` return two values then `error`. Names beginning with `New` distinguish functions from result types.

Angles are radians. Right ascension, azimuth and sidereal time are in `[0, 2*pi)`; latitude-type coordinates are in `[-pi/2, pi/2]`. Azimuth is north through east, longitude is positive eastward, and hour angle is westward. Time inputs are Julian days with TT or UT1 in the argument name, not UTC. Delta T is TT minus UT1 in seconds. Observer height is metres; pressure is hPa and temperature is Celsius. Sun distances are au; Moon and illumination input distances are km.

The model accepts dates within `JDSpan` days of `J2000` (ten Julian centuries either side). Calendar functions accept astronomical years -9999 through 9999, including year 0, in the proleptic Gregorian calendar. Individual input domains and checks are documented on the Go functions.

| Rust function | Go function | Result units or meaning |
|---|---|---|
| `mean_obliquity` | `MeanObliquity` | rad |
| `nutation` | `NewNutation` | coordinates/corrections, rad |
| `ecliptic_to_equatorial` | `EclipticToEquatorial` | coordinates/corrections, rad |
| `equatorial_to_ecliptic` | `EquatorialToEcliptic` | coordinates/corrections, rad |
| `equatorial_to_horizontal` | `EquatorialToHorizontal` | coordinates/corrections, rad |
| `horizontal_to_equatorial` | `HorizontalToEquatorial` | coordinates/corrections, rad |
| `parallactic_angle` | `ParallacticAngle` | rad |
| `greenwich_mean_sidereal_time` | `GreenwichMeanSiderealTime` | rad |
| `greenwich_apparent_sidereal_time` | `GreenwichApparentSiderealTime` | rad |
| `angular_separation` | `AngularSeparation` | rad |
| `precess_equatorial` | `PrecessEquatorial` | coordinates/corrections, rad |
| `equatorial_to_galactic` | `EquatorialToGalactic` | coordinates/corrections, rad |
| `galactic_to_equatorial` | `GalacticToEquatorial` | coordinates/corrections, rad |
| `julian_day` | `JulianDay` | Julian days (scale preserved; Unix excludes leap seconds) |
| `calendar_date` | `NewCalendarDate` | Gregorian date; fractional day |
| `delta_t` | `DeltaT` | TT minus UT1, seconds |
| `tt_from_ut1` | `TtFromUt1` | TT Julian days |
| `ut1_from_tt` | `Ut1FromTt` | UT1 Julian days |
| `day_of_week` | `DayOfWeek` | Sunday = 0 through Saturday = 6 |
| `day_of_year` | `DayOfYear` | Gregorian ordinal day, 1–366 |
| `gregorian_easter` | `GregorianEaster` | Gregorian month and day |
| `jd_from_unix` | `JdFromUnix` | Julian days (scale preserved; Unix excludes leap seconds) |
| `unix_from_jd` | `UnixFromJd` | Unix seconds, excluding leap seconds |
| `sun_position` | `NewSunPosition` | angles: rad; distance: au |
| `equation_of_time` | `EquationOfTime` | rad |
| `sun_hour_angle` | `SunHourAngle` | rad |
| `sun_horizontal` | `SunHorizontal` | coordinates/corrections, rad |
| `moon_position` | `NewMoonPosition` | angles: rad; distance: km |
| `moon_topocentric` | `MoonTopocentric` | coordinates/corrections, rad |
| `moon_horizontal` | `MoonHorizontal` | coordinates/corrections, rad |
| `geocentric_observer` | `GeocentricObserver` | Earth equatorial radii |
| `topocentric_equatorial` | `TopocentricEquatorial` | coordinates: rad; input distance: km; height: m |
| `refraction_from_apparent` | `RefractionFromApparent` | rad |
| `refraction_from_true` | `RefractionFromTrue` | rad |
| `rise_transit_set` | `RiseTransitSet` | optional UT1 Julian days |
| `phase_angle` | `PhaseAngle` | rad |
| `illuminated_fraction` | `IlluminatedFraction` | dimensionless fraction |
| `bright_limb_angle` | `BrightLimbAngle` | rad |
| `moon_illumination` | `NewMoonIllumination` | angles: rad; illuminated fraction: dimensionless |
| `next_moon_quarter` | `NextMoonQuarter` | quarter and TT Julian day |
| `next_moon_apsis` | `NextMoonApsis` | perigee flag, TT Julian day, distance: km |
| `next_moon_node` | `NextMoonNode` | ascending flag and TT Julian day |
| `lunar_shadow_radii` | `LunarShadowRadii` | umbra, penumbra angular radii: rad |
| `next_lunar_eclipse` | `NextLunarEclipse` | kind, TT Julian day, separation: rad; magnitudes: lunar diameters |
| `next_solar_eclipse` | `NextSolarEclipse` | kind, TT Julian day, axis distance: Earth equatorial radii |
| `local_solar_eclipse` | `NewLocalSolarEclipse` | contacts, magnitude and Moon/Sun ratio for one observer; nil when the disks do not overlap |
| `moon_rise_set` | `MoonRiseSet` | optional UT1 Julian days |
| `sun_rise_set` | `SunRiseSet` | optional UT1 Julian days |
| `twilight` | `NewTwilight` | optional UT1 Julian days |
| `next_solar_longitude` | `NextSolarLongitude` | TT Julian days |
| `equinox_solstice` | `EquinoxSolstice` | TT Julian days |

Go struct fields use exported CamelCase names; `jd_tt` becomes `JdTt`.

| Rust type | Go type | Fields and units |
|---|---|---|
| `CalendarDate` | `CalendarDate` | `Year` int32, `Month` uint32, `Day` fractional days |
| `Equatorial` | `Equatorial` | `RightAscension`, `Declination`: rad |
| `Horizontal` | `Horizontal` | `Azimuth`, `Altitude`: rad |
| `Ecliptic` | `Ecliptic` | `Longitude`, `Latitude`: rad |
| `HourAngleDeclination` | `HourAngleDeclination` | `HourAngle`, `Declination`: rad |
| `Nutation` | `Nutation` | `Longitude`, `Obliquity`: rad |
| `Galactic` | `Galactic` | `Longitude`, `Latitude`: rad |
| `SunPosition` | `SunPosition` | `TrueLongitude`, `ApparentLongitude`, `RightAscension`, `Declination`: rad; `Distance`: au |
| `MoonPosition` | `MoonPosition` | `Longitude`, `Latitude`, `Parallax`, `ApparentLongitude`, `RightAscension`, `Declination`: rad; `Distance`: km |
| `ObserverPosition` | `ObserverPosition` | `RhoSin`, `RhoCos`: Earth equatorial radii |
| `BodyState` | `BodyState` | `RightAscension`, `Declination`, `StandardAltitude`: rad |
| `DayEvents` | `DayEvents` | `Rise`, `Transit`, `Set`: *float64, UT1 days; nil when absent |
| `MoonIllumination` | `MoonIllumination` | `Elongation`, `PhaseAngle`: rad; `IlluminatedFraction`: dimensionless |
| `Quarter` | `Quarter` | selector, dimensionless |
| `MoonQuarter` | `MoonQuarter` | `Quarter` selector; `JdTt`: TT days |
| `MoonApsis` | `MoonApsis` | `Perigee` bool; `JdTt`: TT days; `Distance`: km |
| `MoonNode` | `MoonNode` | `Ascending` bool; `JdTt`: TT days |
| `LunarEclipseKind` | `LunarEclipseKind` | selector, dimensionless |
| `LunarEclipse` | `LunarEclipse` | `Kind` selector; `JdTt`: TT days; `Separation`: rad; `UmbralMagnitude`, `PenumbralMagnitude`: lunar diameters |
| `SolarEclipseKind` | `SolarEclipseKind` | selector, dimensionless |
| `SolarEclipse` | `SolarEclipse` | `Kind` selector; `JdTt`: TT days; `AxisDistance`: Earth equatorial radii |
| `LocalSolarEclipseKind` | `LocalSolarEclipseKind` | selector, dimensionless |
| `LocalContact` | `LocalContact` | `JdTt`: TT days; `SunAltitude`: rad, geometric, no refraction |
| `LocalSolarEclipse` | `LocalSolarEclipse` | `Kind`; `Maximum`, `FirstContact`, `FourthContact`; `SecondContact`, `ThirdContact`: `*LocalContact`, nil when partial; `Magnitude`, `MoonSunRatio`: dimensionless |
| `Twilight` | `Twilight` | selector for solar depression |
| `Error` | `error` with the three concrete types below | named input and reason strings |

`RiseTransitSet` takes a callback `func(float64) (BodyState, error)` receiving a TT Julian day. Callback errors propagate. Each `DayEvents` pointer is nil if its event is absent; polar day or night can be a successful result. Transit means upper transit. The search samples hourly over one UT1 day and bisects the first crossing of each kind; two crossings within an hour can be missed.

| Rust constant or variant | Go name | Unit or meaning |
|---|---|---|
| `VERSION` | `Version` | version string |
| `J2000` | `J2000` | TT Julian days |
| `DAYS_PER_JULIAN_CENTURY` | `DaysPerJulianCentury` | days |
| `SECONDS_PER_DAY` | `SecondsPerDay` | seconds |
| `JD_SPAN` | `JDSpan` | days |
| `JD_CALENDAR_MIN` | `JDCalendarMin` | Julian days, inclusive |
| `JD_CALENDAR_END` | `JDCalendarEnd` | Julian days, exclusive |
| `EARTH_EQUATORIAL_RADIUS_KM` | `EarthEquatorialRadiusKm` | km |
| `EARTH_FLATTENING` | `EarthFlattening` | dimensionless |
| `ASTRONOMICAL_UNIT_KM` | `AstronomicalUnitKm` | km per au |
| `SUN_RISE_SET_ALTITUDE` | `SunRiseSetAltitude` | rad, -50 arcminutes |
| `Quarter::New`, `Quarter::FirstQuarter`, `Quarter::Full`, `Quarter::LastQuarter` | `QuarterNew`, `QuarterFirstQuarter`, `QuarterFull`, `QuarterLastQuarter` | 0, 1, 2, 3; dimensionless selectors in order |
| `LunarEclipseKind::Penumbral`, `LunarEclipseKind::Partial`, `LunarEclipseKind::Total` | `LunarEclipseKindPenumbral`, `LunarEclipseKindPartial`, `LunarEclipseKindTotal` | 0, 1, 2; dimensionless selectors in order |
| `SolarEclipseKind::Partial`, `SolarEclipseKind::Annular`, `SolarEclipseKind::Total` | `SolarEclipseKindPartial`, `SolarEclipseKindAnnular`, `SolarEclipseKindTotal` | 0, 1, 2; dimensionless selectors in order |
| `LocalSolarEclipseKind::Partial`, `LocalSolarEclipseKind::Annular`, `LocalSolarEclipseKind::Total` | `LocalSolarEclipseKindPartial`, `LocalSolarEclipseKindAnnular`, `LocalSolarEclipseKindTotal` | 0, 1, 2; dimensionless selectors in order |
| `Twilight::Civil` | `TwilightCivil` | 0; -6 degrees |
| `Twilight::Nautical` | `TwilightNautical` | 1; -12 degrees |
| `Twilight::Astronomical` | `TwilightAstronomical` | 2; -18 degrees |

## Errors

Use `errors.Is` to classify an error, including a wrapped error. Use `errors.As` with a pointer to the concrete error pointer to read `Name` and `Reason`. The error texts match Rust `Display`, with the fields substituted:

| Rust error variant | Go sentinel | Go concrete type | Text |
|---|---|---|---|
| `Error::InvalidInput { name, reason }` | `ErrInvalidInput` | `*InvalidInputError` | `invalid input {name}: {reason}` |
| `Error::NoValue { reason }` | `ErrNoValue` | `*NoValueError` | `no value: {reason}` |
| `Error::NoConvergence { reason }` | `ErrNoConvergence` | `*NoConvergenceError` | `no convergence: {reason}` |

`InvalidInputError` has `Name` and `Reason` strings; the other two have `Reason`. Inputs are checked in argument order, and the first failing name uses the Rust input spelling, such as `jd_tt`. Check the returned error before using results.

## Results

The Go functions follow the steps of the Rust code with the same fixed-width integer and floating-point types for numerical inputs and outputs. Go uses `math` from the standard library, while Rust uses `libm`; bit equality between the two implementations is not promised. Explicit float conversions preserve rounding where a product feeds a sum; the lunar polynomial uses `math.FMA`. The Go tests replay the same generated fixture rows as the Rust tests, with the same per-row tolerances, periodic angle comparisons, named errors and absent events. Property tests also cover input order and limiting cases. These checks measure agreement with the stated models; accuracy against a real ephemeris has not been measured. See [PLAN.md](../PLAN.md) for model and route definitions.

## Tests

The Go tests read `tests/fixtures/values.tsv`, `tests/reference/local_solar_eclipse.tsv`, and these tables under `tests/data/`: `calendar.tsv`, `frame_inverses.tsv`, `precession.tsv`, `sun_local.tsv`, `moon_local.tsv`, `moon_apsides.tsv`, `lunar_eclipse.tsv`, `solar_eclipse.tsv` and `seasons.tsv`. They use the checked-in generated values without running the Python generator. No third-party Go module is required.

Run the complete repository gate from the root with `nice -n 10 tools/gate.sh`.

The Go steps run the following commands from `go/`. `gofumpt` and `goimports` must print no filenames. `golangci-lint` reads `go/.golangci.yml` (relative to the repository root). The gate uses installed tools and reports skipped tools; it does not install them. The race detector needs a C compiler.

```sh
go build ./...
go vet ./...
gofumpt -l .
goimports -l .
staticcheck ./...
golangci-lint run ./...
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  CGO_ENABLED=0 GOOS=${pair%/*} GOARCH=${pair#*/} go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

The gate also checks that `go.sum` is absent and `go.mod` has no `require`. Without a C compiler, it runs the tests and benchmarks with `CGO_ENABLED=0` instead of the race detector. Cross builds compile the package for each target; they do not execute its tests there. The gate ends with `GATE GREEN` on success.

## Example

[go/example_test.go](../go/example_test.go) contains five executable examples, using the first successful fixture arguments for each function and the first `julian_day` error row. Run the examples and document checks from `go/` with `go test -race -run 'Example|Docs' -v ./...`.

The following two function bodies are checked against their marked source and output by `TestDocsGoHoldsTheExample`. Use the import for `sky` shown above; the first body also needs `fmt`, and the second needs `errors` and `fmt`.

```go
angle, err := sky.MeanObliquity(2451545.0)
if err != nil {
	panic(err)
}
fmt.Printf("mean obliquity %.10g rad\n", angle)
```

```go
_, err := sky.JulianDay(10000, 1, 1.0)
fmt.Printf("invalid input: %t\n", errors.Is(err, sky.ErrInvalidInput))
var invalid *sky.InvalidInputError
if errors.As(err, &invalid) {
	fmt.Printf("field %s: %s\n", invalid.Name, invalid.Reason)
}
```

<!-- expected output of go/example_test.go -->
```text
mean obliquity 0.4090928042 rad
invalid input: true
field year: must be in -9999 ..= 9999
```

## Uncertainty

Each in-scope function also has a `U` call. It takes one `Measured` (a value and a standard deviation) for each numeric input, in the order of the plain call, and returns the result with a standard deviation. `sky.Exact(x)` is a `Measured` with standard deviation 0. Plain calls do not change: their signatures and results are the same, and they take no `Measured`.

Plain call and `U` call side by side, for `RefractionFromApparent` (altitude in rad, pressure in hPa, temperature in degrees C):

```go
plain, err := sky.RefractionFromApparent(0.5, 1010, 10)
if err != nil {
	panic(err)
}
u, err := sky.RefractionFromApparentU(
	sky.Measured{Value: 0.5, StdDev: 0.001}, sky.Exact(1010), sky.Measured{Value: 10, StdDev: 1})
if err != nil {
	panic(err)
}
fmt.Printf("refraction %.10g rad\n", plain)
fmt.Printf("nominal %.10g rad\n", u.Value)
fmt.Printf("std dev %.4g rad\n", u.StdDev)
```

```text
refraction 0.0005276157646 rad
nominal 0.0005276157646 rad
std dev 2.239e-06 rad
```

The nominal value of the `U` call has the same bits as the plain result. `TestDocsGoUncertainCallMatchesPlain` checks this and the output above.

A plain call and a `U` call for each function are on [go-uncertainty](pages/go-uncertainty.md).

## cgo package

The optional package `skycgo` (`ricemath.com/sky/cgo`) returns exact Rust results through the C library. First build the static library from the repository root with `cargo build --release -p ricemath-sky-capi`, then build your application with cgo enabled and a C compiler. The package links `target/release/libricemath_sky_capi.a` with `dl`, `pthread` and `m` on Linux. Its 27 numerical functions share `sky` names, signatures, result structs, enums and error types. The package comment lists the 23 pure Go functions without a C ABI. Each call owns its error detail record; use `errors.As` as with `sky`. Event callbacks run synchronously; errors propagate unchanged and panics resume after returning from C. Callback handles are released even on panic paths. With `CGO_ENABLED=0`, only package documentation builds. Agreement tests check all 3,484 shared fixture rows against oracle and route X bounds and twice each row's tolerance between packages; 2,553 value rows had identical bits. Choose `sky` by default for portability, or `skycgo` for exact Rust results. Benchmarks use the first successful fixture arguments; a single iteration includes startup noise. One run of `cd go && go test -run '^$' -bench . -benchtime 1x ./cgo/` on an Intel(R) Xeon(R) CPU @ 2.80GHz produced:

| Benchmark | ns/op |
|---|---:|
| BenchmarkMeanObliquityGo | 1255 |
| BenchmarkMeanObliquityCgo | 11389 |
| BenchmarkSunRiseSetGo | 189412 |
| BenchmarkSunRiseSetCgo | 128680 |

`local_solar_eclipse_u`: not exported; this Rust uncertainty form requires a separate go binding task.

## Forms with uncertainty that are not in this language yet

| name | reason |
| --- | --- |
| `local_solar_eclipse_u` | Not exported; the observer contact uncertainty form requires a separate Go binding task. |
