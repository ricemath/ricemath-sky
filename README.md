# ricemath-sky

**Languages:** [Rust](https://github.com/ricemath/ricemath-sky/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sky/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sky/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sky/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sky/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-sky/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-sky/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sky/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sky/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sky/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sky/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sky/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sky/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sky/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sky/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sky/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sky/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sky/blob/main/vb/README.md)

Ada: the package is not on the Alire index yet, so `alr with ricemath_sky` does not work today. Build it from the source: see the [Ada page](https://github.com/ricemath/ricemath-sky/blob/main/docs/ada.md#use-from-source).

Perl: install with `cpanm Math::RiceMath::Sky`. See [Perl install instructions](https://github.com/ricemath/ricemath-sky/blob/main/docs/perl.md).

`ricemath-sky` is a library of astronomy math. A library is a set of ready-made functions that a program can call. You give it a date, a place on Earth, or the position of a star. It gives you back an answer that you can use in your own program.

The library answers everyday questions about the sky. When does the Sun rise at my house? When does it get dark? Is the Moon full tonight? How high is the Moon above the horizon right now?

Weather apps, garden planners, photo planners, boat and hiking tools, and school projects use questions like these. The library reads no data file and needs no network. It is small, and it gives the same answer on every computer.

Example: you want to know when the Sun sets in Denver on a given day. You call `sun_rise_set` with the day, the latitude and the longitude of Denver. It gives you the time of sunrise, solar noon and sunset.

The library is a model, not a perfect copy of the sky. The Sun is correct to about 0.01 degree. The Moon is correct to about 10 arcseconds. That is good enough for planning, for display and for teaching.

The Rust crate has these properties:

- It works with `no_std`.
- It allocates no memory.
- It has no unsafe code.
- It uses `f64`.
- All transcendental math uses `libm`, so results have the same bits on every platform.
- It reads no ephemeris file.

The crate uses short solar and truncated lunar series, the IAU 1980 obliquity and the IAU 1982 sidereal time.
For the meaning of the words that this page uses, see the [word list](https://github.com/ricemath/ricemath-sky/blob/main/docs/pages/functions.md#words-to-know).

## Install

Run this command in your project:

```sh
cargo add ricemath-sky
```

Or add this line to the `[dependencies]` table of `Cargo.toml`:

```toml
ricemath-sky = "0.1"
```

- Versions: the crate needs Rust 1.85 or later (edition 2024).
- Platforms: the crate has no platform code, so it builds for every target that Rust supports.
- `no_std`: turn off the default `std` feature: `ricemath-sky = { version = "0.1", default-features = false }`.
- Import: functions are at the crate root. Use `use ricemath_sky::{julian_day, sun_rise_set};`.
- Go: run `go get ricemath.com/sky@latest`. The package page is https://pkg.go.dev/ricemath.com/sky.
- Worked examples: [daily sky tasks in Rust and Python](https://github.com/ricemath/ricemath-sky/blob/main/docs/pages/examples.md).

## Quick start

This program calculates sunrise, solar noon and sunset at Greenwich.
It uses the delta-T estimate of the crate.
The calendar date is a UT1 date, not a UTC date.
The crate does not convert UTC to UT1.

```rust
use ricemath_sky::{delta_t, julian_day, sun_rise_set};
let start = julian_day(2024, 3, 20.0).unwrap();
let latitude = 51.48_f64.to_radians();
let events = sun_rise_set(
    start,
    delta_t(2024.0).unwrap(),
    latitude,
    0.0,
)
.unwrap();
let sunrise = events.rise.unwrap();
let noon = events.transit.unwrap();
let sunset = events.set.unwrap();
assert!(start <= sunrise && sunrise < noon);
assert!(noon < sunset && sunset <= start + 1.0);
// Each event is a UT1 Julian day; an absent event is None.
```

An event can be absent at some locations or dates, so handle the `Option` value.

This program gives an error. Month 13 does not exist:

```rust
use ricemath_sky::julian_day;
match julian_day(2024, 13, 1.0) {
    Ok(jd) => println!("{jd}"),
    Err(error) => println!("{error}"),
}
```

```text
invalid input month: must be in 1 ..= 12
```

Tests run each example on this page: `readme_sunrise_block_1` and the other `readme_sunrise_block_N` tests in [`tests/doc_examples.rs`](https://github.com/ricemath/ricemath-sky/blob/main/tests/doc_examples.rs).
A test compares each printed result below with the real output of its example.

**Number types.** Each function `name` takes `f64`. The form `name_f32` takes `f32` and rounds one time. The form `name_u` takes measured numbers, which carry an uncertainty. The form `name_ratio` takes integers and exact ratios.

The ratio form is exact when the function is a formula of `+`, `-`, `*` and `/` only. Its inputs stay exact until the last step, which rounds once to `f64`. A function without such a formula gives the `f64` result of the plain function. A 64-bit integer that `f64` cannot hold, such as `9007199254740993`, is an error and gives no result.

Example of the `f64` form: `julian_day(2024, 3, 20.0)` gives `Ok(2460389.5)`. Example of the `f32` form: `julian_day_f32(2024, 3, 20.0)` gives `Ok(2460389.5)`, as an `f32`. Example of the ratio form: `julian_day_ratio(2024, 3, (41, 2))` gives `Ok(2460390.0)`, for the day 41/2.

The file `docs/number-forms.tsv` has the list of the forms of every function.

## Functions

The crate re-exports 27 functions at the crate root.
The public modules contain more functions.
To choose a calculation, use the [guide index and "Which function do I need?" map](https://github.com/ricemath/ricemath-sky/blob/main/docs/guide/index.md).

Rules for all functions:

- All functions return `Result<value, Error>`.
- Angles are radians. Longitudes are positive east.
- Azimuth starts at north and increases towards east.
- Right ascension (RA), azimuth and sidereal time are in `[0, 2π)`.
- Latitude-type outputs are in `[-π/2, π/2]`.
- TT is Terrestrial Time. UT1 is Universal Time, which follows the rotation of the Earth.
- au means astronomical unit.
- Numeric inputs must be finite. The checks run in argument order and report the first invalid input.

This table is the index. Each name links to its section.

- [`angular_separation`](#angular_separation): returns Separation (rad); inputs Two RA/declination pairs (rad). Vincenty atan2 form.
- [`ecliptic_to_equatorial`](#ecliptic_to_equatorial): returns Equatorial: RA, declination (rad); inputs Ecliptic longitude, latitude, obliquity (rad). Vector rotation.
- [`equatorial_to_horizontal`](#equatorial_to_horizontal): returns Horizontal: azimuth, altitude (rad); inputs Hour angle, declination, geodetic latitude (rad). Altitude above the horizon.
- [`greenwich_apparent_sidereal_time`](#greenwich_apparent_sidereal_time): returns Greenwich apparent sidereal time (rad); inputs UT1 and TT Julian days (days). Adds the equation of the equinoxes.
- [`greenwich_mean_sidereal_time`](#greenwich_mean_sidereal_time): returns Greenwich mean sidereal time (rad); inputs UT1 Julian day (days). IAU 1982; whole turns split off.
- [`mean_obliquity`](#mean_obliquity): returns Mean obliquity (rad); inputs TT Julian day (days). IAU 1980 polynomial.
- [`nutation`](#nutation): returns Nutation: longitude and obliquity corrections (rad); inputs TT Julian day (days). Four-term series.
- [`bright_limb_angle`](#bright_limb_angle): returns Bright-limb position angle (rad, north towards east); inputs Sun and Moon RA/declination (rad). Wrapped to [0, 2π).
- [`illuminated_fraction`](#illuminated_fraction): returns Illuminated disc fraction (dimensionless, 0 to 1); inputs Phase angle (rad). cos² of half angle; 0 is new Moon, 1 is full Moon.
- [`phase_angle`](#phase_angle): returns Lunar phase angle (rad); inputs Elongation (rad), Sun and Moon distances (km). Geocentric illumination geometry.
- [`moon_position`](#moon_position): returns MoonPosition: longitude, latitude, apparent longitude, parallax, RA, declination (rad), distance (km); inputs TT Julian day (days). 60 longitude/distance terms and 60 latitude terms; equinox of date.
- [`moon_rise_set`](#moon_rise_set): returns DayEvents: optional moonrise, transit, moonset (UT1 Julian days); inputs UT1 start (days), delta T (s), latitude/longitude (rad). Standard altitude includes lunar parallax; set may precede rise.
- [`geocentric_observer`](#geocentric_observer): returns ObserverPosition: rho_sin, rho_cos (Earth equatorial radii); inputs Geodetic latitude (rad), ellipsoid height (m). Components relative to the equator plane and polar axis.
- [`topocentric_equatorial`](#topocentric_equatorial): returns Equatorial: topocentric RA, declination (rad); inputs RA, declination (rad), distance (km), latitude (rad), height (m), local sidereal time (rad). Subtracts observer vector from body vector.
- [`moon_illumination`](#moon_illumination): returns MoonIllumination: elongation, phase angle (rad), fraction (dimensionless); inputs TT Julian day (days). Uses the apparent Sun and Moon positions.
- [`next_moon_quarter`](#next_moon_quarter): returns MoonQuarter: Quarter kind, TT Julian day (days); inputs TT start (days). Next new Moon, first quarter, full Moon or last quarter.
- [`refraction_from_apparent`](#refraction_from_apparent): returns Refraction correction (rad); inputs Apparent altitude (rad), pressure (hPa), temperature (°C). Bennett; subtract from apparent altitude for true altitude.
- [`refraction_from_true`](#refraction_from_true): returns Refraction correction (rad); inputs True altitude (rad), pressure (hPa), temperature (°C). Saemundsson; add to true altitude for apparent altitude.
- [`rise_transit_set`](#rise_transit_set): returns DayEvents: optional rise, transit, set (UT1 Julian days); inputs UT1 start (days), delta T (s), latitude/longitude (rad), body callback at TT (days). Callback returns BodyState: RA, declination, standard altitude (rad).
- [`sun_position`](#sun_position): returns SunPosition: true/apparent longitude, RA, declination (rad), distance (au); inputs TT Julian day (days). Equation of the centre through sin 3M; equinox of date.
- [`sun_rise_set`](#sun_rise_set): returns DayEvents: optional sunrise, solar noon, sunset (UT1 Julian days); inputs UT1 start (days), delta T (s), latitude/longitude (rad). Standard solar altitude −50 arcminutes.
- [`twilight`](#twilight): returns DayEvents: optional dawn, solar noon, dusk (UT1 Julian days); inputs UT1 start (days), delta T (s), latitude/longitude (rad), Twilight kind. Civil −6°, nautical −12°, astronomical −18°.
- [`calendar_date`](#calendar_date): returns CalendarDate: year, month, fractional day (days); inputs Julian day (days). Inverse Gregorian conversion.
- [`delta_t`](#delta_t): returns TT − UT1 (s); inputs Decimal year (years). Espenak–Meeus segments and long-term parabola; an estimate.
- [`julian_day`](#julian_day): returns Gregorian date as Julian day (days); inputs Year, month, fractional day (days). Proleptic Gregorian, including year zero.
- [`tt_from_ut1`](#tt_from_ut1): returns TT Julian day (days); inputs UT1 Julian day (days), delta T (s). Adds delta T / 86400.
- [`ut1_from_tt`](#ut1_from_tt): returns UT1 Julian day (days); inputs TT Julian day (days), delta T (s). Subtracts delta T / 86400.

### Time

### `julian_day`

- **In plain words:** Turns a calendar date into a Julian day number. You need it when you want to do math with dates. Use it first, before most other functions.

- **Call:**

  ```rust
  pub fn julian_day(year: i32, month: u32, day: f64) -> Result<f64, Error>
  ```

- **Inputs:**

  - `year` (`i32`, unit years): Year. Year 0 is 1 BC. Limits: -9999 to 9999.
  - `month` (`u32`, no unit): Month number. Limits: 1 to 12.
  - `day` (`f64`, unit days): Day of the month with the fraction of the day (0.5 is noon). Limits: From 1 up to, but not including, the number of days in the month plus 1.

- **Result:** `f64`, in days. The Julian day, in the same time scale as the date that you gave.
- **Errors:** `InvalidInput`. The year is outside -9999 to 9999, the month is outside 1 to 12, or the day is not a number or is outside the days of that month. Give a date that exists.
- **Example:**

  ```rust
  use ricemath_sky::julian_day;
  println!("{:?}", julian_day(2024, 3, 20.0));
  ```

  ```text
  Ok(2460389.5)
  ```

- **Method:** It counts the days with the rules of the proleptic Gregorian calendar, which the library also uses for years before 1582.

### `calendar_date`

- **In plain words:** Turns a Julian day number back into a calendar date. You need it to show a result to a person.

- **Call:**

  ```rust
  pub fn calendar_date(jd: f64) -> Result<CalendarDate, Error>
  ```

- **Inputs:**

  - `jd` (`f64`, unit days): Julian day. Limits: Finite, and it must give a year from -9999 to 9999.

- **Result:** `CalendarDate`. Fields: `year` (`i32`, years), `month` (`u32`, 1 to 12) and `day` (`f64`, days, with the fraction of the day).
- **Errors:** `InvalidInput`. `jd` is not a number, or it is outside the years -9999 to 9999. Give a Julian day in that range.
- **Example:**

  ```rust
  use ricemath_sky::calendar_date;
  println!("{:?}", calendar_date(2_460_389.5));
  ```

  ```text
  Ok(CalendarDate { year: 2024, month: 3, day: 20.0 })
  ```

- **Method:** It reverses the day count of `julian_day` (inverse proleptic Gregorian conversion).

### `delta_t`

- **In plain words:** Tells you how much the Earth's turning differs from a perfect clock in a given year. You need it for the time functions and for sunrise and moonrise.

- **Call:**

  ```rust
  pub fn delta_t(year: f64) -> Result<f64, Error>
  ```

- **Inputs:**

  - `year` (`f64`, unit years): Year with a fraction (2026.5 is the middle of 2026). Limits: -9999 to 9999.

- **Result:** `f64`, in seconds. Delta T (TT minus UT1).
- **Errors:** `InvalidInput`. `year` is not a number, or it is outside -9999 to 9999. Give a decimal year in that range.
- **Example:**

  ```rust
  use ricemath_sky::delta_t;
  println!("{:?}", delta_t(2024.2));
  ```

  ```text
  Ok(73.98965596000002)
  ```

- **Method:** It uses the Espenak–Meeus segments and the long-term parabola of Morrison and Stephenson. It is an estimate, and it is less sure for years far from today.

### `tt_from_ut1`

- **In plain words:** Changes a time on the Earth-turning scale (UT1) to the smooth scale (TT). You need it when you have a clock time and a function asks for TT.

- **Call:**

  ```rust
  pub fn tt_from_ut1(jd_ut1: f64, delta_t: f64) -> Result<f64, Error>
  ```

- **Inputs:**

  - `jd_ut1` (`f64`, unit days): Julian day in UT1. Limits: Finite.
  - `delta_t` (`f64`, unit seconds): TT minus UT1. Limits: Magnitude at most 1000000.

- **Result:** `f64`, in days. The Julian day in TT.
- **Errors:** `InvalidInput`. `jd_ut1` is not a number, or `delta_t` is not a number or is larger than 1000000 seconds in size. Give finite values and a smaller delta T.
- **Example:**

  ```rust
  use ricemath_sky::tt_from_ut1;
  println!("{:?}", tt_from_ut1(2_460_389.5, 69.2));
  ```

  ```text
  Ok(2460389.500800926)
  ```

- **Method:** It adds delta T divided by 86400 (seconds per day) to the Julian day.

### `ut1_from_tt`

- **In plain words:** Changes a time on the smooth scale (TT) to the Earth-turning scale (UT1). You need it to go back from an astronomy time to a clock time.

- **Call:**

  ```rust
  pub fn ut1_from_tt(jd_tt: f64, delta_t: f64) -> Result<f64, Error>
  ```

- **Inputs:**

  - `jd_tt` (`f64`, unit days): Julian day in TT. Limits: Finite.
  - `delta_t` (`f64`, unit seconds): TT minus UT1. Limits: Magnitude at most 1000000.

- **Result:** `f64`, in days. The Julian day in UT1.
- **Errors:** `InvalidInput`. `jd_tt` is not a number, or `delta_t` is not a number or is larger than 1000000 seconds in size. Give finite values and a smaller delta T.
- **Example:**

  ```rust
  use ricemath_sky::ut1_from_tt;
  println!("{:?}", ut1_from_tt(2_460_389.5, 69.2));
  ```

  ```text
  Ok(2460389.499199074)
  ```

- **Method:** It subtracts delta T divided by 86400 (seconds per day) from the Julian day.

### Frames

### `mean_obliquity`

- **In plain words:** Tells you the tilt of the Earth's axis at a given time. You need it to change between ecliptic and equatorial coordinates.

- **Call:**

  ```rust
  pub fn mean_obliquity(jd_tt: f64) -> Result<f64, Error>
  ```

- **Inputs:**

  - `jd_tt` (`f64`, unit days): Julian day in TT. Limits: Within 365250 days of J2000.0.

- **Result:** `f64`, in radians. The mean tilt of the axis. It is about 0.409 radians.
- **Errors:** `InvalidInput`. `jd_tt` is not a number, or it is more than 365250 days from J2000.0. Give a date from about year 1000 to year 3000.
- **Example:**

  ```rust
  use ricemath_sky::mean_obliquity;
  println!("{:?}", mean_obliquity(2_460_389.5));
  ```

  ```text
  Ok(0.40903784465622667)
  ```

- **Method:** It evaluates the IAU 1980 polynomial in time that gives the slow change of the tilt.

### `nutation`

- **In plain words:** Tells you how much the Earth's axis wobbles at a given time. You need it when you want sky positions that are exact to a few arcseconds.

- **Call:**

  ```rust
  pub fn nutation(jd_tt: f64) -> Result<Nutation, Error>
  ```

- **Inputs:**

  - `jd_tt` (`f64`, unit days): Julian day in TT. Limits: Within 365250 days of J2000.0.

- **Result:** `Nutation`. Fields: `longitude` (`f64`, radians, the correction in ecliptic longitude) and `obliquity` (`f64`, radians, the correction of the tilt).
- **Errors:** `InvalidInput`. `jd_tt` is not a number, or it is more than 365250 days from J2000.0. Give a date from about year 1000 to year 3000.
- **Example:**

  ```rust
  use ricemath_sky::nutation;
  println!("{:?}", nutation(2_460_389.5));
  ```

  ```text
  Ok(Nutation { longitude: -2.2053209406274934e-5, obliquity: 4.48297024581737e-5 })
  ```

- **Method:** It adds the terms of a four-term series of the wobble.

### `ecliptic_to_equatorial`

- **In plain words:** Changes a place on the sky from ecliptic coordinates to right ascension and declination. You need it when a position comes as a longitude along the Sun's path.

- **Call:**

  ```rust
  pub fn ecliptic_to_equatorial(
      longitude: f64,
      latitude: f64,
      obliquity: f64,
  ) -> Result<Equatorial, Error>
  ```

- **Inputs:**

  - `longitude` (`f64`, unit radians): Ecliptic longitude. Limits: Any finite number.
  - `latitude` (`f64`, unit radians): Ecliptic latitude. Limits: -π/2 to π/2.
  - `obliquity` (`f64`, unit radians): Tilt of the axis. Use `mean_obliquity`. Limits: -π/2 to π/2.

- **Result:** `Equatorial`. Fields: `right_ascension` (`f64`, radians, 0 up to 2π) and `declination` (`f64`, radians).
- **Errors:** `InvalidInput`. An input is not a number, `latitude` is outside -π/2 to π/2, or `obliquity` is outside -π/2 to π/2. Correct the input that the error names.
- **Example:**

  ```rust
  use ricemath_sky::ecliptic_to_equatorial;
  println!("{:?}", ecliptic_to_equatorial(1.0, 0.1, 0.4091));
  ```

  ```text
  Ok(Equatorial { right_ascension: 0.9350219571910975, declination: 0.4385712319577142 })
  ```

- **Method:** It turns the coordinates about the axis by the angle of the tilt (a vector rotation).

### `equatorial_to_horizontal`

- **In plain words:** Tells you where in your own sky a body is: its compass direction and its height above the horizon. You need it to point a telescope or to know if a body is up.

- **Call:**

  ```rust
  pub fn equatorial_to_horizontal(
      hour_angle: f64,
      declination: f64,
      latitude: f64,
  ) -> Result<Horizontal, Error>
  ```

- **Inputs:**

  - `hour_angle` (`f64`, unit radians): Hour angle of the body. Limits: Any finite number.
  - `declination` (`f64`, unit radians): Declination of the body. Limits: -π/2 to π/2.
  - `latitude` (`f64`, unit radians): Latitude of the observer. Limits: -π/2 to π/2.

- **Result:** `Horizontal`. Fields: `azimuth` (`f64`, radians, 0 up to 2π, from the north to the east) and `altitude` (`f64`, radians, above the horizon).
- **Errors:** `InvalidInput`. An input is not a number, or `declination` or `latitude` is outside -π/2 to π/2. Correct the input that the error names.
- **Example:**

  ```rust
  use ricemath_sky::equatorial_to_horizontal;
  println!("{:?}", equatorial_to_horizontal(0.5, 0.2, 0.9));
  ```

  ```text
  Ok(Horizontal { azimuth: 3.8483698291388415, altitude: 0.7618526633779273 })
  ```

- **Method:** It turns the equatorial coordinates into the local frame of the observer with spherical trigonometry.

### `greenwich_mean_sidereal_time`

- **In plain words:** Tells you which part of the sky is on the meridian at Greenwich, in star time. You need it to find the hour angle of a body.

- **Call:**

  ```rust
  pub fn greenwich_mean_sidereal_time(jd_ut1: f64) -> Result<f64, Error>
  ```

- **Inputs:**

  - `jd_ut1` (`f64`, unit days): Julian day in UT1. Limits: Within 365250 days of J2000.0.

- **Result:** `f64`, in radians. The mean sidereal time at Greenwich, from 0 up to 2π.
- **Errors:** `InvalidInput`. `jd_ut1` is not a number, or it is more than 365250 days from J2000.0. Give a date from about year 1000 to year 3000.
- **Example:**

  ```rust
  use ricemath_sky::greenwich_mean_sidereal_time;
  println!("{:?}", greenwich_mean_sidereal_time(2_460_389.5));
  ```

  ```text
  Ok(3.1070137064428)
  ```

- **Method:** It evaluates the IAU 1982 polynomial in time that gives the angle of the Earth, and it splits off whole turns.

### `greenwich_apparent_sidereal_time`

- **In plain words:** Tells you the star time at Greenwich with the wobble of the axis included. Use it when you need the most exact answer.

- **Call:**

  ```rust
  pub fn greenwich_apparent_sidereal_time(
      jd_ut1: f64,
      jd_tt: f64,
  ) -> Result<f64, Error>
  ```

- **Inputs:**

  - `jd_ut1` (`f64`, unit days): Julian day in UT1. Limits: Within 365250 days of J2000.0.
  - `jd_tt` (`f64`, unit days): The same instant in TT. Limits: Within 365250 days of J2000.0.

- **Result:** `f64`, in radians. The apparent sidereal time at Greenwich, from 0 up to 2π.
- **Errors:** `InvalidInput`. `jd_ut1` or `jd_tt` is not a number, or is more than 365250 days from J2000.0. Correct the day that the error names.
- **Example:**

  ```rust
  use ricemath_sky::greenwich_apparent_sidereal_time;
  println!(
      "{:?}",
      greenwich_apparent_sidereal_time(2_460_389.5, 2_460_389.500_8)
  );
  ```

  ```text
  Ok(3.10699347304339)
  ```

- **Method:** It adds the equation of the equinoxes (the effect of the nutation) to the mean sidereal time.

### `angular_separation`

- **In plain words:** Tells you how far apart two points on the sky are, as an angle. You need it to ask if two bodies are close.

- **Call:**

  ```rust
  pub fn angular_separation(
      ra1: f64,
      dec1: f64,
      ra2: f64,
      dec2: f64,
  ) -> Result<f64, Error>
  ```

- **Inputs:**

  - `ra1`, `ra2` (`f64`, unit radians): Right ascensions of the two points. Limits: Any finite number.
  - `dec1`, `dec2` (`f64`, unit radians): Declinations of the two points. Limits: -π/2 to π/2.

- **Result:** `f64`, in radians. The angle between the two points, from 0 to π.
- **Errors:** `InvalidInput`. An input is not a number, or a declination is outside -π/2 to π/2. Correct the input that the error names.
- **Example:**

  ```rust
  use ricemath_sky::angular_separation;
  println!("{:?}", angular_separation(0.0, 0.0, 0.5, 0.5));
  ```

  ```text
  Ok(0.6917182407210458)
  ```

- **Method:** It uses the Vincenty atan2 form of spherical trigonometry, which stays exact for very small angles.

### Positions

### `sun_position`

- **In plain words:** Tells you where the Sun is on the sky at a given time. You need it for sunrise, shadows and solar panels.

- **Call:**

  ```rust
  pub fn sun_position(jd_tt: f64) -> Result<SunPosition, Error>
  ```

- **Inputs:**

  - `jd_tt` (`f64`, unit days): Julian day in TT. Limits: Within 365250 days of J2000.0.

- **Result:** `SunPosition`. The error is about 0.01 degree. Fields:
  - `true_longitude`, `apparent_longitude` (`f64`, radians): ecliptic longitude without and with the correction for nutation and light travel time.
  - `right_ascension`, `declination` (`f64`, radians): equator and equinox of date.
  - `distance` (`f64`, astronomical units): distance from the Earth to the Sun.
- **Errors:** `InvalidInput`. `jd_tt` is not a number, or it is more than 365250 days from J2000.0. Give a date from about year 1000 to year 3000.
- **Example:**

  ```rust
  use ricemath_sky::sun_position;
  println!("{:?}", sun_position(2_460_389.5));
  ```

  ```text
  Ok(SunPosition { true_longitude: 6.2810891028978, apparent_longitude: 6.280965833375986, distance: 0.9958475672213462, right_ascension: 6.2811489685118, declination: -0.000882830602232973 })
  ```

- **Method:** It sums a short series for the orbit of the Earth (equation of the centre through sin 3M) and corrects the result for the wobble and for the speed of light.

### `moon_position`

- **In plain words:** Tells you where the Moon is on the sky at a given time, and how far away it is. You need it for moonrise, eclipses and tides.

- **Call:**

  ```rust
  pub fn moon_position(jd_tt: f64) -> Result<MoonPosition, Error>
  ```

- **Inputs:**

  - `jd_tt` (`f64`, unit days): Julian day in TT. Limits: Within 365250 days of J2000.0.

- **Result:** `MoonPosition`. The error is about 10 arcseconds. Fields:
  - `longitude`, `latitude`, `apparent_longitude` (`f64`, radians): ecliptic position of the Moon.
  - `right_ascension`, `declination` (`f64`, radians): equator and equinox of date.
  - `parallax` (`f64`, radians): horizontal parallax.
  - `distance` (`f64`, kilometres): distance from the centre of the Earth.
- **Errors:** `InvalidInput`. `jd_tt` is not a number, or it is more than 365250 days from J2000.0. Give a date from about year 1000 to year 3000.
- **Example:**

  ```rust
  use ricemath_sky::moon_position;
  println!("{:?}", moon_position(2_460_389.5));
  ```

  ```text
  Ok(MoonPosition { longitude: 2.133559785599358, latitude: 0.0881255329833626, distance: 400815.4589185867, parallax: 0.01591358084684848, apparent_longitude: 2.133537732389952, right_ascension: 2.194896483097543, declination: 0.4289038240889863 })
  ```

- **Method:** It sums the terms of a truncated lunar series: 60 terms for longitude and distance and 60 terms for latitude.

### Observer and atmosphere

### `geocentric_observer`

- **In plain words:** Tells you where an observer stands, as seen from the centre of the Earth. The Earth is a little flat, so this takes more than the latitude. You need it before `topocentric_equatorial`.

- **Call:**

  ```rust
  pub fn geocentric_observer(
      latitude: f64,
      height_m: f64,
  ) -> Result<ObserverPosition, Error>
  ```

- **Inputs:**

  - `latitude` (`f64`, unit radians): Geodetic latitude. Limits: -π/2 to π/2.
  - `height_m` (`f64`, unit metres): Height above the reference ellipsoid (about sea level). Limits: -10000 to 100000.

- **Result:** `ObserverPosition`. Fields: `rho_sin` and `rho_cos` (`f64`, in units of the equatorial radius of the Earth). They are the distances from the equator plane and from the polar axis.
- **Errors:** `InvalidInput`. An input is not a number, `latitude` is outside -π/2 to π/2, or `height_m` is outside -10000 to 100000. Correct the input that the error names.
- **Example:**

  ```rust
  use ricemath_sky::geocentric_observer;
  println!("{:?}", geocentric_observer(0.9, 100.0));
  ```

  ```text
  Ok(ObserverPosition { rho_sin: 0.7796982979620771, rho_cos: 0.6229003488268287 })
  ```

- **Method:** It uses the flattened shape of the Earth (an ellipsoid) to find the components relative to the equator plane and the polar axis.

### `topocentric_equatorial`

- **In plain words:** Tells you where a near body, such as the Moon, appears from your place, and not from the centre of the Earth. You need it when a body is close enough that your position matters.

- **Call:**

  ```rust
  pub fn topocentric_equatorial(
      right_ascension: f64,
      declination: f64,
      distance_km: f64,
      latitude: f64,
      height_m: f64,
      local_sidereal_time: f64,
  ) -> Result<Equatorial, Error>
  ```

- **Inputs:**

  - `right_ascension` (`f64`, unit radians): Right ascension seen from the centre of the Earth. Limits: Finite.
  - `declination` (`f64`, unit radians): Declination seen from the centre of the Earth. Limits: -π/2 to π/2.
  - `distance_km` (`f64`, unit kilometres): Distance of the body. Limits: At least 10000.
  - `latitude` (`f64`, unit radians): Geodetic latitude of the observer. Limits: -π/2 to π/2.
  - `height_m` (`f64`, unit metres): Height of the observer. Limits: -10000 to 100000.
  - `local_sidereal_time` (`f64`, unit radians): Sidereal time at the observer. Limits: Finite.

- **Result:** `Equatorial` (see `ecliptic_to_equatorial`). The new `right_ascension` and `declination`, in radians.
- **Errors:** `InvalidInput`. An input is not a number or is outside its range. The error names the first input that fails. Correct that input.
- **Example:**

  ```rust
  use ricemath_sky::topocentric_equatorial;
  println!(
      "{:?}",
      topocentric_equatorial(1.0, 0.1, 384_400.0, 0.9, 100.0, 2.0)
  );
  ```

  ```text
  Ok(Equatorial { right_ascension: 0.9912102491948429, declination: 0.0875973736830641 })
  ```

- **Method:** It subtracts the vector of the observer from the vector of the body, which removes the parallax shift.

### `refraction_from_apparent`

- **In plain words:** Tells you how much the air lifts a body that you see at a given height. Use it to find the true height from the height that you see.

- **Call:**

  ```rust
  pub fn refraction_from_apparent(
      altitude: f64,
      pressure_hpa: f64,
      temperature_c: f64,
  ) -> Result<f64, Error>
  ```

- **Inputs:**

  - `altitude` (`f64`, unit radians): The height that you see above the horizon. Limits: -2 degrees to π/2.
  - `pressure_hpa` (`f64`, unit hectopascals): Air pressure. Limits: 0 or more.
  - `temperature_c` (`f64`, unit degrees Celsius): Air temperature. Limits: Above -273.

- **Result:** `f64`, in radians. The lift by the air. Subtract it from the apparent altitude to get the true altitude.
- **Errors:** `InvalidInput`. An input is not a number, `altitude` is outside its range, `pressure_hpa` is below 0, or `temperature_c` is not above -273. Correct the input that the error names.
- **Example:**

  ```rust
  use ricemath_sky::refraction_from_apparent;
  println!("{:?}", refraction_from_apparent(0.1, 1010.0, 10.0));
  ```

  ```text
  Ok(0.002572561103830051)
  ```

- **Method:** It uses the formula of Bennett (1982), scaled for pressure and temperature.

### `refraction_from_true`

- **In plain words:** Tells you how much the air lifts a body at a given true height. Use it to find the height that you will see from the true height.

- **Call:**

  ```rust
  pub fn refraction_from_true(
      altitude: f64,
      pressure_hpa: f64,
      temperature_c: f64,
  ) -> Result<f64, Error>
  ```

- **Inputs:**

  - `altitude` (`f64`, unit radians): The true height above the horizon. Limits: -2 degrees to π/2.
  - `pressure_hpa` (`f64`, unit hectopascals): Air pressure. Limits: 0 or more.
  - `temperature_c` (`f64`, unit degrees Celsius): Air temperature. Limits: Above -273.

- **Result:** `f64`, in radians. The lift by the air. Add it to the true altitude to get the apparent altitude.
- **Errors:** `InvalidInput`. An input is not a number, `altitude` is outside its range, `pressure_hpa` is below 0, or `temperature_c` is not above -273. Correct the input that the error names.
- **Example:**

  ```rust
  use ricemath_sky::refraction_from_true;
  println!("{:?}", refraction_from_true(0.1, 1010.0, 10.0));
  ```

  ```text
  Ok(0.0025334456864380224)
  ```

- **Method:** It uses the formula of Saemundsson (1986), scaled for pressure and temperature.

### Events

Event functions take 25 hourly samples across one UT1 day and bisect each crossing that they find.
They can miss two crossings within one hour.
An absent event is not an error: the result is `Ok(DayEvents { ... })` with `None` in that field, also for polar day or polar night.
The delta-T function of the crate is a fixed estimate. Give measured delta T to event functions when you have it.

### `rise_transit_set`

- **In plain words:** Finds when any body rises, crosses the meridian and sets in one day at one place. You need it for a body that the library has no ready function for. You give the body as a small function.

- **Call:**

  ```rust
  pub fn rise_transit_set<F>(
      jd_ut1_start: f64,
      delta_t: f64,
      latitude: f64,
      longitude: f64,
      body: F,
  ) -> Result<DayEvents, Error>
  where
      F: Fn(f64) -> Result<BodyState, Error>
  ```

- **Inputs:**

  - `jd_ut1_start` (`f64`, unit days): Start of the day, as a UT1 Julian day. Limits: Within 365250 days of J2000.0.
  - `delta_t` (`f64`, unit seconds): TT minus UT1. Limits: Magnitude at most 1000000.
  - `latitude` (`f64`, unit radians): Geodetic latitude. Limits: -π/2 to π/2.
  - `longitude` (`f64`, unit radians): Longitude. East is positive. Limits: Magnitude at most 2π.
  - `body` (`F`, no unit): A function from a TT Julian day to a `BodyState`. Limits: Must give finite values and a declination of at most π/2 in size.

  `BodyState` has these fields: `right_ascension` (`f64`, radians), `declination` (`f64`, radians) and `standard_altitude` (`f64`, radians; the altitude that counts as a rise or set).

- **Result:** `DayEvents`. Fields: `rise`, `transit` and `set` (each `Option<f64>`, a UT1 Julian day in days). A field is `None` when the event does not happen that day. `None` is not an error.
- **Errors:** `InvalidInput`: an input is not a number or is outside its range. Correct the input that the error names. `NoValue`: `body` gives a value that is not finite or a declination above π/2 in size. Correct the body function. An error from `body` passes through unchanged.
- **Example:**

  ```rust
  use ricemath_sky::{BodyState, rise_transit_set};
  let star = |_jd_tt: f64| {
      Ok(BodyState {
          right_ascension: 1.0,
          declination: 0.2,
          standard_altitude: 0.0,
      })
  };
  println!("{:?}", rise_transit_set(2_460_389.5, 69.2, 0.9, 0.0, star));
  ```

  ```text
  Ok(DayEvents { rise: Some(2460389.8725303444), transit: Some(2460390.162846751), set: Some(2460390.4531631605) })
  ```

- **Method:** It samples the height of the body through the day and bisects each crossing of the standard altitude.

### `sun_rise_set`

- **In plain words:** Tells you when the Sun rises, when it is highest and when it sets on a given day at a given place.

- **Call:**

  ```rust
  pub fn sun_rise_set(
      jd_ut1_start: f64,
      delta_t: f64,
      latitude: f64,
      longitude: f64,
  ) -> Result<DayEvents, Error>
  ```

- **Inputs:**

  - `jd_ut1_start` (`f64`, unit days): Start of the day, as a UT1 Julian day. Limits: Within 365250 days of J2000.0.
  - `delta_t` (`f64`, unit seconds): TT minus UT1. Limits: Magnitude at most 1000000.
  - `latitude` (`f64`, unit radians): Geodetic latitude. Limits: -π/2 to π/2.
  - `longitude` (`f64`, unit radians): Longitude. East is positive. Limits: Magnitude at most 2π.

- **Result:** `DayEvents` (see `rise_transit_set`). `rise`, `transit` and `set` are UT1 Julian days, in days. Near the poles, in polar day or night, `rise` and `set` can be `None`.
- **Errors:** `InvalidInput`: an input is not a number or is outside its range. Correct the input that the error names. `NoValue`: the Sun position has no value.
- **Example:**

  ```rust
  use ricemath_sky::sun_rise_set;
  println!("{:?}", sun_rise_set(2_460_389.5, 69.2, 0.9, 0.0));
  ```

  ```text
  Ok(DayEvents { rise: Some(2460389.7512371372), transit: Some(2460390.0050807055), set: Some(2460390.259627558) })
  ```

- **Method:** It calls `rise_transit_set` with the Sun and the standard solar altitude of −50 arcminutes.

### `twilight`

- **In plain words:** Tells you when the sky becomes light in the morning and dark in the evening. You choose how dark: civil, nautical or astronomical.

- **Call:**

  ```rust
  pub fn twilight(
      jd_ut1_start: f64,
      delta_t: f64,
      latitude: f64,
      longitude: f64,
      kind: Twilight,
  ) -> Result<DayEvents, Error>
  ```

- **Inputs:**

  - `jd_ut1_start` (`f64`, unit days): Start of the day, as a UT1 Julian day. Limits: Within 365250 days of J2000.0.
  - `delta_t` (`f64`, unit seconds): TT minus UT1. Limits: Magnitude at most 1000000.
  - `latitude` (`f64`, unit radians): Geodetic latitude. Limits: -π/2 to π/2.
  - `longitude` (`f64`, unit radians): Longitude. East is positive. Limits: Magnitude at most 2π.
  - `kind` (`Twilight`, no unit): `Civil` (Sun 6 degrees below the horizon), `Nautical` (12 degrees) or `Astronomical` (18 degrees). Limits: One of the three values.

- **Result:** `DayEvents`. `rise` is dawn, `transit` is solar noon and `set` is dusk, as UT1 Julian days. A missing event is `None`.
- **Errors:** `InvalidInput`: an input is not a number or is outside its range. Correct the input that the error names. `NoValue`: the Sun position has no value.
- **Example:**

  ```rust
  use ricemath_sky::{Twilight, twilight};
  println!(
      "{:?}",
      twilight(2_460_389.5, 69.2, 0.9, 0.0, Twilight::Civil)
  );
  ```

  ```text
  Ok(DayEvents { rise: Some(2460389.7281051413), transit: Some(2460390.0050807055), set: Some(2460390.2828351404) })
  ```

- **Method:** It calls `rise_transit_set` with the Sun, at the depression of −6°, −12° or −18° that you chose.

### `moon_rise_set`

- **In plain words:** Tells you when the Moon rises, when it is highest and when it sets on a given day at a given place. The Moon can rise late, so a day can have no moonrise.

- **Call:**

  ```rust
  pub fn moon_rise_set(
      jd_ut1_start: f64,
      delta_t: f64,
      latitude: f64,
      longitude: f64,
  ) -> Result<DayEvents, Error>
  ```

- **Inputs:**

  - `jd_ut1_start` (`f64`, unit days): Start of the day, as a UT1 Julian day. Limits: Within 365250 days of J2000.0.
  - `delta_t` (`f64`, unit seconds): TT minus UT1. Limits: Magnitude at most 1000000.
  - `latitude` (`f64`, unit radians): Geodetic latitude. Limits: -π/2 to π/2.
  - `longitude` (`f64`, unit radians): Longitude. East is positive. Limits: Magnitude at most 2π.

- **Result:** `DayEvents`. `rise`, `transit` and `set` are UT1 Julian days, in days. A missing event is `None`. The set can come before the rise.
- **Errors:** `InvalidInput`: an input is not a number or is outside its range. Correct the input that the error names. `NoValue`: the Moon state is not finite.
- **Example:**

  ```rust
  use ricemath_sky::moon_rise_set;
  println!("{:?}", moon_rise_set(2_460_389.5, 69.2, 0.9, 0.0));
  ```

  ```text
  Ok(DayEvents { rise: Some(2460390.033969023), transit: Some(2460390.3830207563), set: Some(2460389.7053469294) })
  ```

- **Method:** It calls `rise_transit_set` with the position of the Moon and a standard altitude that includes the lunar parallax.

### Illumination and phases

### `phase_angle`

- **In plain words:** Tells you the angle Sun-Moon-Earth, seen from the Moon. It is small when the Moon looks full and large when it looks new.

- **Call:**

  ```rust
  pub fn phase_angle(
      elongation: f64,
      sun_distance_km: f64,
      moon_distance_km: f64,
  ) -> Result<f64, Error>
  ```

- **Inputs:**

  - `elongation` (`f64`, unit radians): Angle between the Sun and the Moon in the sky. Limits: 0 to π.
  - `sun_distance_km` (`f64`, unit kilometres): Distance from the Earth to the Sun. Limits: Above 0.
  - `moon_distance_km` (`f64`, unit kilometres): Distance from the Earth to the Moon. Limits: Above 0.

- **Result:** `f64`, in radians. The phase angle, from 0 to π.
- **Errors:** `InvalidInput`. An input is not a number, `elongation` is outside 0 to π, or a distance is not above 0. Correct the input that the error names.
- **Example:**

  ```rust
  use ricemath_sky::phase_angle;
  println!("{:?}", phase_angle(2.0, 149_597_870.7, 384_400.0));
  ```

  ```text
  Ok(1.1392586635836106)
  ```

- **Method:** It solves the triangle Earth-Moon-Sun (geocentric illumination geometry).

### `illuminated_fraction`

- **In plain words:** Tells you how much of the Moon's face is lit, from 0 (dark) to 1 (fully lit). You need it to draw the Moon or to say how bright the night is.

- **Call:**

  ```rust
  pub fn illuminated_fraction(phase_angle: f64) -> Result<f64, Error>
  ```

- **Inputs:**

  - `phase_angle` (`f64`, unit radians): Phase angle. Limits: 0 to π.

- **Result:** `f64`, no unit. The lit fraction, from 0 (new Moon) to 1 (full Moon).
- **Errors:** `InvalidInput`. `phase_angle` is not a number, or it is outside 0 to π. Give an angle in that range.
- **Example:**

  ```rust
  use ricemath_sky::illuminated_fraction;
  println!("{:?}", illuminated_fraction(1.0));
  ```

  ```text
  Ok(0.7701511529340699)
  ```

- **Method:** It evaluates (1 + cos of the phase angle) divided by 2, which is the cosine squared of half the angle.

### `bright_limb_angle`

- **In plain words:** Tells you which way the lit edge of the Moon points in the sky. You need it to draw the Moon with the right tilt.

- **Call:**

  ```rust
  pub fn bright_limb_angle(
      sun_right_ascension: f64,
      sun_declination: f64,
      moon_right_ascension: f64,
      moon_declination: f64,
  ) -> Result<f64, Error>
  ```

- **Inputs:**

  - `sun_right_ascension` (`f64`, unit radians): Right ascension of the Sun. Limits: Finite.
  - `sun_declination` (`f64`, unit radians): Declination of the Sun. Limits: -π/2 to π/2.
  - `moon_right_ascension` (`f64`, unit radians): Right ascension of the Moon. Limits: Finite.
  - `moon_declination` (`f64`, unit radians): Declination of the Moon. Limits: -π/2 to π/2.

- **Result:** `f64`, in radians. The angle of the lit edge, measured from the north point of the Moon to the east, in `[0, 2π)`.
- **Errors:** `InvalidInput`. An input is not a number, or a declination is outside -π/2 to π/2. Correct the input that the error names.
- **Example:**

  ```rust
  use ricemath_sky::bright_limb_angle;
  println!("{:?}", bright_limb_angle(1.0, 0.1, 1.5, 0.2));
  ```

  ```text
  Ok(4.555145478516222)
  ```

- **Method:** It uses a formula of spherical trigonometry on the positions of the Sun and the Moon.

### `moon_illumination`

- **In plain words:** Tells you how lit the Moon is at a given time. It gives the elongation, the phase angle and the lit fraction in one call.

- **Call:**

  ```rust
  pub fn moon_illumination(jd_tt: f64) -> Result<MoonIllumination, Error>
  ```

- **Inputs:**

  - `jd_tt` (`f64`, unit days): Julian day in TT. Limits: Within 365250 days of J2000.0.

- **Result:** `MoonIllumination`. Fields: `elongation` (`f64`, radians), `phase_angle` (`f64`, radians) and `illuminated_fraction` (`f64`, from 0 to 1).
- **Errors:** `InvalidInput`. `jd_tt` is not a number, or it is more than 365250 days from J2000.0. Give a date from about year 1000 to year 3000.
- **Example:**

  ```rust
  use ricemath_sky::moon_illumination;
  println!("{:?}", moon_illumination(2_460_389.5));
  ```

  ```text
  Ok(MoonIllumination { elongation: 2.13329931250941, phase_angle: 1.0060206860007013, illuminated_fraction: 0.7676131556547616 })
  ```

- **Method:** It finds the apparent Sun and Moon with `sun_position` and `moon_position`, then it finds the phase from the angle between them.

### `next_moon_quarter`

- **In plain words:** Tells you the next new Moon, first quarter, full Moon or last quarter after a given time, and when it happens.

- **Call:**

  ```rust
  pub fn next_moon_quarter(jd_tt: f64) -> Result<MoonQuarter, Error>
  ```

- **Inputs:**

  - `jd_tt` (`f64`, unit days): Start of the search, as a TT Julian day. Limits: Within 365250 days of J2000.0. The search needs up to ten more days inside that range.

- **Result:** `MoonQuarter`. Fields: `quarter` (`Quarter`: `New`, `FirstQuarter`, `Full` or `LastQuarter`) and `jd_tt` (`f64`, days, the time of the event in TT).
- **Errors:** `InvalidInput`: `jd_tt` is not a number, or the search leaves the range. Give an earlier start. `NoConvergence`: the search finds no quarter in ten days. Try a start a little later.
- **Example:**

  ```rust
  use ricemath_sky::next_moon_quarter;
  println!("{:?}", next_moon_quarter(2_460_389.5));
  ```

  ```text
  Ok(MoonQuarter { quarter: Full, jd_tt: 2460394.7930732523 })
  ```

- **Method:** It steps forward in time and then bisects (halves the search window) until the Moon and Sun longitudes have the angle of the quarter.

## Errors

[`Error`](https://github.com/ricemath/ricemath-sky/blob/main/src/error.rs) is a non-exhaustive enum.
It implements `Display` and `core::error::Error`.
Numeric inputs must be finite.
The checks run in argument order and report the first invalid argument.

- `InvalidInput { name, reason }`: a function rejects a value outside its domain.
- `NoValue { reason }`: `rise_transit_set` rejects a non-finite body state or an out-of-range body declination.
  Its Sun and Moon wrappers pass on that error.
  An error from the body callback passes through unchanged.
- `NoConvergence { reason }`: `next_moon_quarter` cannot bracket a phase crossing within ten days.
  A search that leaves the model date range returns `InvalidInput`.

The input ranges are as follows. See [`spec/`](https://github.com/ricemath/ricemath-sky/tree/main/spec) for each domain.

- Calendar years are −9999 to 9999, and months are 1 to 12.
  A fractional day must exist in its month.
- Model dates are within 365250 days of J2000.0, approximately years 1000 to 3000.
  `tt_from_ut1` and `ut1_from_tt` only need finite dates.
- For conversion and event functions, the magnitude of delta T is at most 1e6 s.
  `delta_t` accepts decimal years in [−9999, 9999].
- Latitude and declination inputs are in [−π/2, π/2].
  Ecliptic conversion also limits obliquity to this range.
- The magnitude of event longitude is at most 2π.
- Observer height is [−10000, 100000] m.
  Topocentric distance is at least 10000 km.
- Refraction accepts altitude [−2°, 90°], pressure ≥ 0 hPa and temperature > −273°C.
- Illumination geometry needs positive distances, and elongation and phase angle in [0, π].

## Number types

The API uses `f64` only. The crate has no `f32` version, so one section documents each function.
Convert an `f32` input with `f64::from` before the call.
Near a Julian day of 2.46e6, the resolution of `f32` is only 0.25 day, which is too coarse for time.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-sky/blob/main/docs/validation-report.json) covers the 27 functions of the index.
It has 3484 test rows, with 262 error rows and 140 absent-event rows.

- Each result was compared with a high-precision reference calculation (mpmath, 40 digits).
  The largest absolute error divided by its row tolerance is 0.9229. The limit is 1.
- 1242 rows were compared with a second calculation in numpy `float64`.
- Other rows were compared with separate calculations of the test generator.
- Rust tests check properties, such as ranges and symmetry.
- The report records no test count for the separate calculations or for the property checks.

These checks show agreement with the stated models.
No one measured the accuracy against a real ephemeris.
No one compared the results with an independent astronomy package.
Sun position is correct to about 0.01 degree. Moon position is correct to about 10 arcseconds.

## Sources

The methods are short solar and truncated lunar series, the IAU 1980 obliquity, the IAU 1982 sidereal time, a four-term nutation, the refraction formulas of Bennett and Saemundsson, and the delta-T polynomials of Espenak and Meeus.
No one read the mathematical texts for this crate.
The coefficients and formulas come from memory, and the module documentation states them.
This page gives no page reference and no equation reference.
The code reads no source file of other libraries, and it copies no code.

The [bibliography](https://github.com/ricemath/ricemath-sky/blob/main/docs/pages/bibliography.md) names the source of each function.

For the list of sources, what was read and the licences, see [PROVENANCE.md](https://github.com/ricemath/ricemath-sky/blob/main/PROVENANCE.md).

## Numbers with an uncertainty

You can skip this section. Everything above works without it.

When you measured an input, give it a standard deviation and the result gets one too. The `Measured` type is shared by the ricemath libraries (it is the type of `ricemath-core`), so one value goes into the `_u` functions of each of them:

```rust
use ricemath_sky::time::{delta_t, delta_t_u};
use ricemath_sky::uncertain::Measured;
let plain = delta_t(2000.0).unwrap();
let year = Measured::new(2000.0, 0.1).unwrap();
let measured = delta_t_u(year).unwrap();
println!("{plain}");
println!("{} +/- {}", measured.value, measured.std_dev);
```

```text
63.86
63.86 +/- 0.03345
```

The value is the plain result, bit for bit. The plain call does not change. See the [guide](https://github.com/ricemath/ricemath-sky/blob/main/docs/guide/numbers-with-an-uncertainty.md) for warnings, corners and correlated inputs.

## Release notes

Newest first. The [full change log](https://github.com/ricemath/ricemath-sky/blob/main/CHANGELOG.md) has all releases for all languages.

### 0.1.2 (2026-12-14)

- This page has a section for each function, with plain words, inputs, result, errors, an example and the method.

### 0.1.1 (2026-12-08)

- The same 27 functions as 0.1.0.

### 0.1.0 (2026-12-08)

- First release on crates.io.
- Time: `julian_day`, `calendar_date`, `delta_t`, `tt_from_ut1`, `ut1_from_tt`.
- Frames: `mean_obliquity`, `nutation`, `ecliptic_to_equatorial`, `equatorial_to_horizontal`, `greenwich_mean_sidereal_time`, `greenwich_apparent_sidereal_time`, `angular_separation`.
- Positions: `sun_position`, `moon_position`.
- Observer and atmosphere: `geocentric_observer`, `topocentric_equatorial`, `refraction_from_apparent`, `refraction_from_true`.
- Events: `rise_transit_set`, `sun_rise_set`, `twilight`, `moon_rise_set`.
- Illumination and phases: `phase_angle`, `illuminated_fraction`, `bright_limb_angle`, `moon_illumination`, `next_moon_quarter`.
- All 27 functions are at the crate root. The crate uses `f64`, is `no_std`, allocates nothing and has no unsafe code. Its only dependency is `libm`.
- Accuracy: the Sun is correct to about 0.01 degree. The Moon is correct to about 10 arcseconds. The library does not read an ephemeris file.

## Help

Found a fault, or need help? Open a ticket on the [issues page](https://github.com/ricemath/ricemath-sky/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
