# ricemath-sky, for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-sky/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-sky/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-sky/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-sky/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-sky/blob/main/docs/c-api.md) | [COBOL](https://github.com/ricemath/ricemath-sky/blob/main/cobol/README.md) | [R](https://github.com/ricemath/ricemath-sky/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-sky/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-sky/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-sky/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-sky/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-sky/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-sky/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-sky/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-sky/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-sky/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-sky/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-sky/blob/main/vb/README.md)

`ricemath-sky` is a library of astronomy math. It finds Sun and Moon positions, rise and set times,
twilight, Moon phases, eclipses, and calendar dates. It needs no network or ephemeris file. The Sun
model is accurate to about 0.01 degree; the Moon model to about 10 arcseconds.

The package is `ricemath/sky`, namespace `RiceMath\Sky`. It uses the FFI extension of PHP to call the
C library of this project. It needs PHP 8.2 or newer with `ext-ffi`, and no other package. It runs on
PHP 8.2 to 8.5 with `error_reporting(E_ALL)` and gives no message.

## Install

The package is not on Packagist. Build it from the source. Run the commands from the root of the
repository:

```sh
cargo build --release -p ricemath-sky-capi
```

This makes the C library in `target/release`: `libricemath_sky_capi.so` on Linux,
`libricemath_sky_capi.dylib` on macOS, `ricemath_sky_capi.dll` on Windows.

Copy the `php/` folder into your project, for example to `libs/ricemath-sky`. Use a Composer path
repository in the `composer.json` of your project:

```json
{
    "repositories": [{ "type": "path", "url": "libs/ricemath-sky" }],
    "require": { "ricemath/sky": "*@dev" }
}
```

Then run `composer update ricemath/sky`. Without Composer, use `require 'libs/ricemath-sky/src/autoload.php';`.

The loader looks for the C library in this order: the file named by the environment variable
`RICEMATH_SKY_LIB`, the file in `php/lib/`, and the system search of the operating system. When none
loads, the exception names each place that it tried.

### FFI and a web server

The FFI extension must be on. For the command line, run `php -d ffi.enable=1 program.php`. The default
value of `ffi.enable` is `preload`: then FFI works only in the command line and in a preloaded script.
For a web server (PHP-FPM or Apache), set `ffi.enable=1` in `php.ini`, or use a preload script:

```ini
ffi.enable=preload
opcache.preload=/path/to/libs/ricemath-sky/src/autoload.php
```

With preloading, the package loads one time when the server starts. Set `RICEMATH_SKY_LIB` in the
environment of the server process. A shared library file must be readable by the server user.

## Example

Save this complete program as `example.php`:

```php
<?php

declare(strict_types=1);

require 'vendor/autoload.php';

use RiceMath\Sky\Sky;

$jd = Sky::julianDay(2024, 6, 21.0);
$deltaT = Sky::deltaT(2024.5);
printf("JD UT1: %.9f\nDelta T: %.9f s\nJD TT: %.9f\n", $jd, $deltaT, Sky::ttFromUt1($jd, $deltaT));
```

Run it with `RICEMATH_SKY_LIB=/absolute/path/libricemath_sky_capi.so php -d ffi.enable=1 example.php`.
Output:

```text
JD UT1: 2460482.500000000
Delta T: 74.167962250 s
JD TT: 2460482.500858426
```

## Errors

A failed call throws `RiceMath\Sky\SkyException`. No method returns a status number. The exception
copies the fields of the C error detail: `kind` is the enum `SkyErrorKind`, `field` names the input,
`reason` explains the failure, and `errorCode` is the C status code. `set` shows which of the extra
fields are present: 1 for `expected`, 2 for `found`, 4 for `index`, 8 for `expectedValue`, 16 for
`foundValue`. A failure to load the library has the kind `Load`.

```php
try {
    Sky::julianDay(2024, 13, 1.0);
} catch (\RiceMath\Sky\SkyException $error) {
    echo $error->getMessage(), "\n";
}
```

Output:

```text
invalid_input: month: must be in 1 ..= 12
```

## Results with a standard deviation

A plain call gives a plain number or a result object. Each function that has an uncertain form also
has the calls with the suffix `Propagate` (type `float` of PHP, C `double`) and `PropagateF32` (C `float`).
They take a list of values and a list of standard deviations, one for each input that is not a whole
number (whole-number inputs come first, as in the plain call). Pass a correlation list of n * n numbers
in the third argument for inputs that are not independent, or `null`. Pass `true` in the last argument
to get the gradient.

```php
$result = Sky::deltaTPropagate([2000.0], [0.1], null, true);
echo $result->values[0], ' ', $result->stdDevs[0], ' ', $result->notes[0], "\n";
```

The result is an `Uncertain` object. `values` and `stdDevs` hold one number for each output. `notes`
holds one note for each output: 0 means no note. A note is `kind + 256 * (input position + 1)`. Kind 1
is `near_limit`: the input is near a corner or a limit. Kind 2 is `unavailable`: the value and the
standard deviation are NaN. `Sky::noteText($note)` gives the text of a note. `gradient[k][i]` is the
change of output k for a change of input i. The value is the same as the plain call, bit for bit.

For warnings, corners, unavailable outputs and correlated inputs, see the
[guide to numbers with an uncertainty](https://github.com/ricemath/ricemath-sky/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Functions

Use static methods on `Sky`. Angles are radians. Julian days use the scale in the name (UT1 or TT);
delta T is seconds. Moon and observer distances are km, Sun distances are au, height is metres,
pressure is hPa, and temperature is degrees Celsius. Right ascension and azimuth run from 0 to 2 pi.
Latitude and declination run from -pi/2 to pi/2. Longitude is positive east. Results with several
fields are `readonly` classes, with the names of the C fields in lower camel case. A flag such as
`hasRise` is 0 or 1. An absent event has a zero flag and a NaN time. The float and uncertain forms
share the line of the plain call. The package has no `bulk` or `batch` call, because the C library has none.

<!-- functions: begin (made by tools/gen_php.py) -->
| Call | Inputs, with units | Result, with units |
|---|---|---|
| `Sky::calendarDate(float $jd)` | jd (days) | year (whole years), month (number), day (days) |
| `Sky::deltaT(float $year)`<br>`Sky::deltaTPropagate` and `...F32` | year (whole years) | result (s) |
| `Sky::ttFromUt1(float $jdUt1, float $deltaT)`<br>`Sky::ttFromUt1Propagate` and `...F32` | jd ut1 (days), delta t (s) | result (days) |
| `Sky::ut1FromTt(float $jdTt, float $deltaT)`<br>`Sky::ut1FromTtPropagate` and `...F32` | jd tt (days), delta t (s) | result (days) |
| `Sky::meanObliquity(float $jdTt)`<br>`Sky::meanObliquityPropagate` and `...F32` | jd tt (days) | result (rad) |
| `Sky::nutation(float $jdTt)`<br>`Sky::nutationPropagate` and `...F32` | jd tt (days) | longitude (rad), obliquity (rad) |
| `Sky::eclipticToEquatorial(float $longitude, float $latitude, float $obliquity)`<br>`Sky::eclipticToEquatorialPropagate` and `...F32` | longitude (rad), latitude (rad), obliquity (rad) | right ascension (rad), declination (rad) |
| `Sky::equatorialToHorizontal(float $hourAngle, float $declination, float $latitude)`<br>`Sky::equatorialToHorizontalPropagate` and `...F32` | hour angle (rad), declination (rad), latitude (rad) | azimuth (rad), altitude (rad) |
| `Sky::greenwichMeanSiderealTime(float $jdUt1)`<br>`Sky::greenwichMeanSiderealTimePropagate` and `...F32` | jd ut1 (days) | result (rad) |
| `Sky::greenwichApparentSiderealTime(float $jdUt1, float $jdTt)`<br>`Sky::greenwichApparentSiderealTimePropagate` and `...F32` | jd ut1 (days), jd tt (days) | result (rad) |
| `Sky::angularSeparation(float $ra1, float $dec1, float $ra2, float $dec2)`<br>`Sky::angularSeparationPropagate` and `...F32` | ra1 (rad), dec1 (rad), ra2 (rad), dec2 (rad) | result (rad) |
| `Sky::sunPosition(float $jdTt)`<br>`Sky::sunPositionPropagate` and `...F32` | jd tt (days) | true longitude (rad), apparent longitude (rad), distance (km, au for the Sun), right ascension (rad), declination (rad) |
| `Sky::moonPosition(float $jdTt)`<br>`Sky::moonPositionPropagate` and `...F32` | jd tt (days) | longitude (rad), latitude (rad), distance (km, au for the Sun), parallax (rad), apparent longitude (rad), right ascension (rad), declination (rad) |
| `Sky::geocentricObserver(float $latitude, float $heightM)`<br>`Sky::geocentricObserverPropagate` and `...F32` | latitude (rad), height m (m) | rho sin (equatorial radii), rho cos (equatorial radii) |
| `Sky::topocentricEquatorial(float $rightAscension, float $declination, float $distanceKm, float $latitude, float $heightM, float $localSiderealTime)`<br>`Sky::topocentricEquatorialPropagate` and `...F32` | right ascension (rad), declination (rad), distance km (km), latitude (rad), height m (m), local sidereal time (rad) | right ascension (rad), declination (rad) |
| `Sky::refractionFromApparent(float $altitude, float $pressureHpa, float $temperatureC)`<br>`Sky::refractionFromApparentPropagate` and `...F32` | altitude (rad), pressure hpa (hPa), temperature c (deg C) | result (rad) |
| `Sky::phaseAngle(float $elongation, float $sunDistanceKm, float $moonDistanceKm)`<br>`Sky::phaseAnglePropagate` and `...F32` | elongation (rad), sun distance km (km), moon distance km (km) | result (rad) |
| `Sky::illuminatedFraction(float $phaseAngle)`<br>`Sky::illuminatedFractionPropagate` and `...F32` | phase angle (rad) | result (0 to 1) |
| `Sky::brightLimbAngle(float $sunRightAscension, float $sunDeclination, float $moonRightAscension, float $moonDeclination)`<br>`Sky::brightLimbAnglePropagate` and `...F32` | sun right ascension (rad), sun declination (rad), moon right ascension (rad), moon declination (rad) | result (rad) |
| `Sky::moonIllumination(float $jdTt)`<br>`Sky::moonIlluminationPropagate` and `...F32` | jd tt (days) | elongation (rad), phase angle (rad), illuminated fraction (0 to 1) |
| `Sky::nextMoonQuarter(float $jdTt)`<br>`Sky::nextMoonQuarterPropagate` and `...F32` | jd tt (days) | quarter (code), jd tt (days) |
| `Sky::sunRiseSet(float $jdUt1Start, float $deltaT, float $latitude, float $longitude)` | jd ut1 start (days), delta t (s), latitude (rad), longitude (rad) | rise (days), transit (days), set (days), has rise (flag 0 or 1), has transit (flag 0 or 1), has set (flag 0 or 1) |
| `Sky::moonRiseSet(float $jdUt1Start, float $deltaT, float $latitude, float $longitude)` | jd ut1 start (days), delta t (s), latitude (rad), longitude (rad) | rise (days), transit (days), set (days), has rise (flag 0 or 1), has transit (flag 0 or 1), has set (flag 0 or 1) |
| `Sky::twilight(float $jdUt1Start, float $deltaT, float $latitude, float $longitude, int $kind)` | jd ut1 start (days), delta t (s), latitude (rad), longitude (rad), kind (code) | rise (days), transit (days), set (days), has rise (flag 0 or 1), has transit (flag 0 or 1), has set (flag 0 or 1) |
| `Sky::sunTimes(int $year, int $month, int $day, float $utcOffsetHours, float $latitudeDeg, float $longitudeDeg)` | year (whole years), month (number), day (days), utc offset hours (h), latitude deg (deg), longitude deg (deg) | sunrise (days), noon (days), sunset (days), civil dawn (days), civil dusk (days), nautical dawn (days), nautical dusk (days), astronomical dawn (days), astronomical dusk (days), has sunrise (flag 0 or 1), has noon (flag 0 or 1), has sunset (flag 0 or 1), has civil dawn (flag 0 or 1), has civil dusk (flag 0 or 1), has nautical dawn (flag 0 or 1), has nautical dusk (flag 0 or 1), has astronomical dawn (flag 0 or 1), has astronomical dusk (flag 0 or 1), day length (days), kind (code), delta t (s) |
| `Sky::localSolarEclipse(float $jdTt, float $deltaT, float $latitude, float $longitude, float $heightM)` | jd tt (days), delta t (s), latitude (rad), longitude (rad), height m (m) | has eclipse (flag 0 or 1), has second contact (flag 0 or 1), has third contact (flag 0 or 1), kind (code), maximum jd tt (days), maximum sun altitude (rad), magnitude (number), moon sun ratio (number), first contact jd tt (days), first contact sun altitude (rad), second contact jd tt (days), second contact sun altitude (rad), third contact jd tt (days), third contact sun altitude (rad), fourth contact jd tt (days), fourth contact sun altitude (rad) |
| `Sky::nextApsisKepler(float $jdTt, int $apsis, float $epochJdTt, float $meanAnomaly, float $meanMotion, float $semiMajorAxis, float $eccentricity)`<br>`Sky::nextApsisKeplerPropagate` and `...F32` | jd tt (days), apsis (code), epoch jd tt (days), mean anomaly (rad), mean motion (orbit element), semi major axis (orbit element), eccentricity (number) | jd tt (days), distance (km, au for the Sun) |
| `Sky::julianDay(int $year, int $month, float $day)`<br>`Sky::julianDayPropagate` and `...F32` | year (whole years), month (number), day (days) | result (days) |
| `Sky::dayOfYear(int $year, int $month, int $day)` | year (whole years), month (number), day (days) | result (number) |
| `Sky::gregorianEaster(int $year)` | year (whole years) | month (number), day (days) |
| `Sky::dayOfWeek(float $jd)` | jd (days) | result (number) |
| `Sky::jdFromUnix(float $seconds)`<br>`Sky::jdFromUnixPropagate` and `...F32` | seconds (s) | result (days) |
| `Sky::moonTopocentric(float $jdUt1, float $deltaT, float $latitude, float $longitude, float $heightM)`<br>`Sky::moonTopocentricPropagate` and `...F32` | jd ut1 (days), delta t (s), latitude (rad), longitude (rad), height m (m) | right ascension (rad), declination (rad) |
| `Sky::equationOfTime(float $jdTt)`<br>`Sky::equationOfTimePropagate` and `...F32` | jd tt (days) | result (rad) |
| `Sky::sunHourAngle(float $jdUt1, float $deltaT, float $longitude)`<br>`Sky::sunHourAnglePropagate` and `...F32` | jd ut1 (days), delta t (s), longitude (rad) | result (rad) |
| `Sky::sunHorizontal(float $jdUt1, float $deltaT, float $latitude, float $longitude)`<br>`Sky::sunHorizontalPropagate` and `...F32` | jd ut1 (days), delta t (s), latitude (rad), longitude (rad) | azimuth (rad), altitude (rad) |
| `Sky::nextMoonApsis(float $jdTt)`<br>`Sky::nextMoonApsisPropagate` and `...F32` | jd tt (days) | perigee (flag 0 or 1), jd tt (days), distance (km, au for the Sun) |
| `Sky::nextMoonNode(float $jdTt)`<br>`Sky::nextMoonNodePropagate` and `...F32` | jd tt (days) | ascending (flag 0 or 1), jd tt (days) |
| `Sky::nextLunarEclipse(float $jdTt)`<br>`Sky::nextLunarEclipsePropagate` and `...F32` | jd tt (days) | kind (code), jd tt (days), separation (number), umbral magnitude (number), penumbral magnitude (number) |
| `Sky::nextSolarEclipse(float $jdTt)`<br>`Sky::nextSolarEclipsePropagate` and `...F32` | jd tt (days) | kind (code), jd tt (days), axis distance (km, au for the Sun) |
| `Sky::nextSolarLongitude(float $jdTt, float $longitude)`<br>`Sky::nextSolarLongitudePropagate` and `...F32` | jd tt (days), longitude (rad) | result (rad) |
| `Sky::equinoxSolstice(int $year, int $k)` | year (whole years), k (code) | result (rad) |
| `Sky::lunarShadowRadii(float $jdTt)`<br>`Sky::lunarShadowRadiiPropagate` and `...F32` | jd tt (days) | umbra (rad), penumbra (rad) |
| `Sky::errorKind(int $code)` | code (rad) | a number or a text |
| `Sky::errorKindName(int $code)` | code (rad) | a number or a text |
| `Sky::version()` | none | a number or a text |
| `Sky::parallacticAngle(float $hourAngle, float $declination, float $latitude)`<br>`Sky::parallacticAnglePropagate` and `...F32` | hour angle (rad), declination (rad), latitude (rad) | result (rad) |
| `Sky::unixFromJd(float $jd)`<br>`Sky::unixFromJdPropagate` and `...F32` | jd (days) | result (s) |
| `Sky::moonHorizontal(float $jdUt1, float $deltaT, float $latitude, float $longitude, float $heightM)`<br>`Sky::moonHorizontalPropagate` and `...F32` | jd ut1 (days), delta t (s), latitude (rad), longitude (rad), height m (m) | azimuth (rad), altitude (rad) |
| `Sky::refractionFromTrue(float $altitude, float $pressureHpa, float $temperatureC)`<br>`Sky::refractionFromTruePropagate` and `...F32` | altitude (rad), pressure hpa (hPa), temperature c (deg C) | result (rad) |
| `Sky::equatorialToEcliptic(float $rightAscension, float $declination, float $obliquity)`<br>`Sky::equatorialToEclipticPropagate` and `...F32` | right ascension (rad), declination (rad), obliquity (rad) | longitude (rad), latitude (rad) |
| `Sky::horizontalToEquatorial(float $azimuth, float $altitude, float $latitude)`<br>`Sky::horizontalToEquatorialPropagate` and `...F32` | azimuth (rad), altitude (rad), latitude (rad) | hour angle (rad), declination (rad) |
| `Sky::precessEquatorial(float $rightAscension, float $declination, float $jdTtFrom, float $jdTtTo)`<br>`Sky::precessEquatorialPropagate` and `...F32` | right ascension (rad), declination (rad), jd tt from (days), jd tt to (days) | right ascension (rad), declination (rad) |
| `Sky::equatorialToGalactic(float $rightAscension, float $declination)`<br>`Sky::equatorialToGalacticPropagate` and `...F32` | right ascension (rad), declination (rad) | longitude (rad), latitude (rad) |
| `Sky::galacticToEquatorial(float $longitude, float $latitude)`<br>`Sky::galacticToEquatorialPropagate` and `...F32` | longitude (rad), latitude (rad) | right ascension (rad), declination (rad) |
| `Sky::noteText(int $note)` | note (rad) | a number or a text |
<!-- functions: end -->

These C functions have no PHP call. Call them with the FFI object from `Library::ffi()` (the C
declarations are in `src/declarations.h`):

<!-- absent: begin (made by tools/gen_php.py) -->
| C function | Why it has no PHP call |
|---|---|
| `rm_sky_rise_transit_set` | needs a C callback; call the C library with the FFI object |
| `rm_sky_constellation_at` | needs a row array; call the C library with the FFI object |
| `rm_sky_constellation_at_b1875` | needs a row array; call the C library with the FFI object |
| `rm_sky_next_apsis_search` | needs a C callback; call the C library with the FFI object |
| `rm_sky_planet_transit_search` | needs a C callback; call the C library with the FFI object |
| `rm_sky_mean_obliquity_f32` | the forms of this language come with its own task |
| `rm_sky_mean_obliquity_ratio` | the forms of this language come with its own task |
| `rm_sky_mean_obliquity_i64` | the forms of this language come with its own task |
| `rm_sky_nutation_f32` | the forms of this language come with its own task |
| `rm_sky_nutation_ratio` | the forms of this language come with its own task |
| `rm_sky_nutation_i64` | the forms of this language come with its own task |
| `rm_sky_ecliptic_to_equatorial_f32` | the forms of this language come with its own task |
| `rm_sky_ecliptic_to_equatorial_ratio` | the forms of this language come with its own task |
| `rm_sky_ecliptic_to_equatorial_i64` | the forms of this language come with its own task |
| `rm_sky_equatorial_to_ecliptic_f32` | the forms of this language come with its own task |
| `rm_sky_equatorial_to_ecliptic_ratio` | the forms of this language come with its own task |
| `rm_sky_equatorial_to_ecliptic_i64` | the forms of this language come with its own task |
| `rm_sky_equatorial_to_horizontal_f32` | the forms of this language come with its own task |
| `rm_sky_equatorial_to_horizontal_ratio` | the forms of this language come with its own task |
| `rm_sky_equatorial_to_horizontal_i64` | the forms of this language come with its own task |
| `rm_sky_horizontal_to_equatorial_f32` | the forms of this language come with its own task |
| `rm_sky_horizontal_to_equatorial_ratio` | the forms of this language come with its own task |
| `rm_sky_horizontal_to_equatorial_i64` | the forms of this language come with its own task |
| `rm_sky_parallactic_angle_f32` | the forms of this language come with its own task |
| `rm_sky_parallactic_angle_ratio` | the forms of this language come with its own task |
| `rm_sky_parallactic_angle_i64` | the forms of this language come with its own task |
| `rm_sky_greenwich_mean_sidereal_time_f32` | the forms of this language come with its own task |
| `rm_sky_greenwich_mean_sidereal_time_ratio` | the forms of this language come with its own task |
| `rm_sky_greenwich_mean_sidereal_time_i64` | the forms of this language come with its own task |
| `rm_sky_greenwich_apparent_sidereal_time_f32` | the forms of this language come with its own task |
| `rm_sky_greenwich_apparent_sidereal_time_ratio` | the forms of this language come with its own task |
| `rm_sky_greenwich_apparent_sidereal_time_i64` | the forms of this language come with its own task |
| `rm_sky_angular_separation_f32` | the forms of this language come with its own task |
| `rm_sky_angular_separation_ratio` | the forms of this language come with its own task |
| `rm_sky_angular_separation_i64` | the forms of this language come with its own task |
| `rm_sky_precess_equatorial_f32` | the forms of this language come with its own task |
| `rm_sky_precess_equatorial_ratio` | the forms of this language come with its own task |
| `rm_sky_precess_equatorial_i64` | the forms of this language come with its own task |
| `rm_sky_equatorial_to_galactic_f32` | the forms of this language come with its own task |
| `rm_sky_equatorial_to_galactic_ratio` | the forms of this language come with its own task |
| `rm_sky_equatorial_to_galactic_i64` | the forms of this language come with its own task |
| `rm_sky_galactic_to_equatorial_f32` | the forms of this language come with its own task |
| `rm_sky_galactic_to_equatorial_ratio` | the forms of this language come with its own task |
| `rm_sky_galactic_to_equatorial_i64` | the forms of this language come with its own task |
| `rm_sky_phase_angle_f32` | the forms of this language come with its own task |
| `rm_sky_phase_angle_ratio` | the forms of this language come with its own task |
| `rm_sky_phase_angle_i64` | the forms of this language come with its own task |
| `rm_sky_illuminated_fraction_f32` | the forms of this language come with its own task |
| `rm_sky_illuminated_fraction_ratio` | the forms of this language come with its own task |
| `rm_sky_illuminated_fraction_i64` | the forms of this language come with its own task |
| `rm_sky_bright_limb_angle_f32` | the forms of this language come with its own task |
| `rm_sky_bright_limb_angle_ratio` | the forms of this language come with its own task |
| `rm_sky_bright_limb_angle_i64` | the forms of this language come with its own task |
| `rm_sky_moon_position_f32` | the forms of this language come with its own task |
| `rm_sky_moon_position_ratio` | the forms of this language come with its own task |
| `rm_sky_moon_position_i64` | the forms of this language come with its own task |
| `rm_sky_moon_topocentric_f32` | the forms of this language come with its own task |
| `rm_sky_moon_topocentric_ratio` | the forms of this language come with its own task |
| `rm_sky_moon_topocentric_i64` | the forms of this language come with its own task |
| `rm_sky_moon_horizontal_f32` | the forms of this language come with its own task |
| `rm_sky_moon_horizontal_ratio` | the forms of this language come with its own task |
| `rm_sky_moon_horizontal_i64` | the forms of this language come with its own task |
| `rm_sky_moon_rise_set_f32` | the forms of this language come with its own task |
| `rm_sky_moon_rise_set_ratio` | the forms of this language come with its own task |
| `rm_sky_moon_rise_set_i64` | the forms of this language come with its own task |
| `rm_sky_geocentric_observer_f32` | the forms of this language come with its own task |
| `rm_sky_geocentric_observer_ratio` | the forms of this language come with its own task |
| `rm_sky_geocentric_observer_i64` | the forms of this language come with its own task |
| `rm_sky_topocentric_equatorial_f32` | the forms of this language come with its own task |
| `rm_sky_topocentric_equatorial_ratio` | the forms of this language come with its own task |
| `rm_sky_topocentric_equatorial_i64` | the forms of this language come with its own task |
| `rm_sky_moon_illumination_f32` | the forms of this language come with its own task |
| `rm_sky_moon_illumination_ratio` | the forms of this language come with its own task |
| `rm_sky_moon_illumination_i64` | the forms of this language come with its own task |
| `rm_sky_next_moon_quarter_f32` | the forms of this language come with its own task |
| `rm_sky_next_moon_quarter_ratio` | the forms of this language come with its own task |
| `rm_sky_next_moon_quarter_i64` | the forms of this language come with its own task |
| `rm_sky_next_moon_apsis_f32` | the forms of this language come with its own task |
| `rm_sky_next_moon_apsis_ratio` | the forms of this language come with its own task |
| `rm_sky_next_moon_apsis_i64` | the forms of this language come with its own task |
| `rm_sky_next_moon_node_f32` | the forms of this language come with its own task |
| `rm_sky_next_moon_node_ratio` | the forms of this language come with its own task |
| `rm_sky_next_moon_node_i64` | the forms of this language come with its own task |
| `rm_sky_lunar_shadow_radii_f32` | the forms of this language come with its own task |
| `rm_sky_lunar_shadow_radii_ratio` | the forms of this language come with its own task |
| `rm_sky_lunar_shadow_radii_i64` | the forms of this language come with its own task |
| `rm_sky_next_lunar_eclipse_f32` | the forms of this language come with its own task |
| `rm_sky_next_lunar_eclipse_ratio` | the forms of this language come with its own task |
| `rm_sky_next_lunar_eclipse_i64` | the forms of this language come with its own task |
| `rm_sky_next_solar_eclipse_f32` | the forms of this language come with its own task |
| `rm_sky_next_solar_eclipse_ratio` | the forms of this language come with its own task |
| `rm_sky_next_solar_eclipse_i64` | the forms of this language come with its own task |
| `rm_sky_local_solar_eclipse_f32` | the forms of this language come with its own task |
| `rm_sky_local_solar_eclipse_ratio` | the forms of this language come with its own task |
| `rm_sky_local_solar_eclipse_i64` | the forms of this language come with its own task |
| `rm_sky_next_apsis_kepler_f32` | the forms of this language come with its own task |
| `rm_sky_next_apsis_kepler_ratio` | the forms of this language come with its own task |
| `rm_sky_next_apsis_kepler_i64` | the forms of this language come with its own task |
| `rm_sky_refraction_from_apparent_f32` | the forms of this language come with its own task |
| `rm_sky_refraction_from_apparent_ratio` | the forms of this language come with its own task |
| `rm_sky_refraction_from_apparent_i64` | the forms of this language come with its own task |
| `rm_sky_refraction_from_true_f32` | the forms of this language come with its own task |
| `rm_sky_refraction_from_true_ratio` | the forms of this language come with its own task |
| `rm_sky_refraction_from_true_i64` | the forms of this language come with its own task |
| `rm_sky_sun_position_f32` | the forms of this language come with its own task |
| `rm_sky_sun_position_ratio` | the forms of this language come with its own task |
| `rm_sky_sun_position_i64` | the forms of this language come with its own task |
| `rm_sky_equation_of_time_f32` | the forms of this language come with its own task |
| `rm_sky_equation_of_time_ratio` | the forms of this language come with its own task |
| `rm_sky_equation_of_time_i64` | the forms of this language come with its own task |
| `rm_sky_sun_hour_angle_f32` | the forms of this language come with its own task |
| `rm_sky_sun_hour_angle_ratio` | the forms of this language come with its own task |
| `rm_sky_sun_hour_angle_i64` | the forms of this language come with its own task |
| `rm_sky_sun_horizontal_f32` | the forms of this language come with its own task |
| `rm_sky_sun_horizontal_ratio` | the forms of this language come with its own task |
| `rm_sky_sun_horizontal_i64` | the forms of this language come with its own task |
| `rm_sky_sun_rise_set_f32` | the forms of this language come with its own task |
| `rm_sky_sun_rise_set_ratio` | the forms of this language come with its own task |
| `rm_sky_sun_rise_set_i64` | the forms of this language come with its own task |
| `rm_sky_twilight_f32` | the forms of this language come with its own task |
| `rm_sky_twilight_ratio` | the forms of this language come with its own task |
| `rm_sky_twilight_i64` | the forms of this language come with its own task |
| `rm_sky_next_solar_longitude_f32` | the forms of this language come with its own task |
| `rm_sky_next_solar_longitude_ratio` | the forms of this language come with its own task |
| `rm_sky_next_solar_longitude_i64` | the forms of this language come with its own task |
| `rm_sky_equinox_solstice_f32` | the forms of this language come with its own task |
| `rm_sky_julian_day_f32` | the forms of this language come with its own task |
| `rm_sky_julian_day_ratio` | the forms of this language come with its own task |
| `rm_sky_julian_day_i64` | the forms of this language come with its own task |
| `rm_sky_calendar_date_f32` | the forms of this language come with its own task |
| `rm_sky_calendar_date_ratio` | the forms of this language come with its own task |
| `rm_sky_calendar_date_i64` | the forms of this language come with its own task |
| `rm_sky_delta_t_f32` | the forms of this language come with its own task |
| `rm_sky_delta_t_ratio` | the forms of this language come with its own task |
| `rm_sky_delta_t_i64` | the forms of this language come with its own task |
| `rm_sky_tt_from_ut1_f32` | the forms of this language come with its own task |
| `rm_sky_tt_from_ut1_ratio` | the forms of this language come with its own task |
| `rm_sky_tt_from_ut1_i64` | the forms of this language come with its own task |
| `rm_sky_ut1_from_tt_f32` | the forms of this language come with its own task |
| `rm_sky_ut1_from_tt_ratio` | the forms of this language come with its own task |
| `rm_sky_ut1_from_tt_i64` | the forms of this language come with its own task |
| `rm_sky_day_of_week_f32` | the forms of this language come with its own task |
| `rm_sky_day_of_week_ratio` | the forms of this language come with its own task |
| `rm_sky_day_of_week_i64` | the forms of this language come with its own task |
| `rm_sky_jd_from_unix_f32` | the forms of this language come with its own task |
| `rm_sky_jd_from_unix_ratio` | the forms of this language come with its own task |
| `rm_sky_jd_from_unix_i64` | the forms of this language come with its own task |
| `rm_sky_unix_from_jd_f32` | the forms of this language come with its own task |
| `rm_sky_unix_from_jd_ratio` | the forms of this language come with its own task |
| `rm_sky_unix_from_jd_i64` | the forms of this language come with its own task |
| `rm_sky_sun_times_f32` | the forms of this language come with its own task |
| `rm_sky_sun_times_ratio` | the forms of this language come with its own task |
| `rm_sky_sun_times_i64` | the forms of this language come with its own task |
<!-- absent: end -->

The C calls with the end `_u` take a measured struct by value. Use the `Propagate` calls instead.

<!-- sections: begin (made by tools/gen_php.py) -->
### `calendarDate`

`Sky::calendarDate(float $jd)`

**In plain words:** Turns a Julian day number back into a calendar date. You need it to show a result to a person.

**Inputs:** jd (days).

**Result:** a `CalendarDateValues`: year (whole years), month (number), day (days).

**It fails when:** the C library refuses an input. The call throws `SkyException`.

**Method:** The call runs the C function `rm_sky_calendar_date`.

### `deltaT`

`Sky::deltaT(float $year)`

**In plain words:** Tells you how much the Earth's turning differs from a perfect clock in a given year. You need it for the time functions and for sunrise and moonrise.

**Inputs:** year (whole years).

**Result:** result (s).

**It fails when:** the C library refuses an input. The call throws `SkyException`.

**Method:** The call runs the C function `rm_sky_delta_t`.

### `ttFromUt1`

`Sky::ttFromUt1(float $jdUt1, float $deltaT)`

**In plain words:** Changes a time on the Earth-turning scale (UT1) to the smooth scale (TT). You need it when you have a clock time and a function asks for TT.

**Inputs:** jd ut1 (days), delta t (s).

**Result:** result (days).

**It fails when:** the C library refuses an input. The call throws `SkyException`.

**Method:** The call runs the C function `rm_sky_tt_from_ut1`.

### `ut1FromTt`

`Sky::ut1FromTt(float $jdTt, float $deltaT)`

**In plain words:** Changes a time on the smooth scale (TT) to the Earth-turning scale (UT1). You need it to go back from an astronomy time to a clock time.

**Inputs:** jd tt (days), delta t (s).

**Result:** result (days).

**It fails when:** the C library refuses an input. The call throws `SkyException`.

**Method:** The call runs the C function `rm_sky_ut1_from_tt`.

### `meanObliquity`

`Sky::meanObliquity(float $jdTt)`

**In plain words:** Tells you the tilt of the Earth's axis at a given time. You need it to change between ecliptic and equatorial coordinates.

**Inputs:** jd tt (days).

**Result:** result (rad).

**It fails when:** the C library refuses an input. The call throws `SkyException`.

**Method:** The call runs the C function `rm_sky_mean_obliquity`.

### `nutation`

`Sky::nutation(float $jdTt)`

**In plain words:** Tells you how much the Earth's axis wobbles at a given time. You need it when you want sky positions that are exact to a few arcseconds.

**Inputs:** jd tt (days).

**Result:** a `NutationValues`: longitude (rad), obliquity (rad).

**It fails when:** the C library refuses an input. The call throws `SkyException`.

**Method:** The call runs the C function `rm_sky_nutation`.

### `eclipticToEquatorial`

`Sky::eclipticToEquatorial(float $longitude, float $latitude, float $obliquity)`

**In plain words:** Changes a place on the sky from ecliptic coordinates to right ascension and declination. You need it when a position comes as a longitude along the Sun's path.

**Inputs:** longitude (rad), latitude (rad), obliquity (rad).

**Result:** a `Equatorial`: right ascension (rad), declination (rad).

**It fails when:** the C library refuses an input. The call throws `SkyException`.

**Method:** The call runs the C function `rm_sky_ecliptic_to_equatorial`.

### `equatorialToHorizontal`

`Sky::equatorialToHorizontal(float $hourAngle, float $declination, float $latitude)`

**In plain words:** Tells you where in your own sky a body is: its compass direction and its height above the horizon. You need it to point a telescope or to know if a body is up.

**Inputs:** hour angle (rad), declination (rad), latitude (rad).

**Result:** a `Horizontal`: azimuth (rad), altitude (rad).

**It fails when:** the C library refuses an input. The call throws `SkyException`.

**Method:** The call runs the C function `rm_sky_equatorial_to_horizontal`.

### `greenwichMeanSiderealTime`

`Sky::greenwichMeanSiderealTime(float $jdUt1)`

**In plain words:** Tells you which part of the sky is on the meridian at Greenwich, in star time. You need it to find the hour angle of a body.

**Inputs:** jd ut1 (days).

**Result:** result (rad).

**It fails when:** the C library refuses an input. The call throws `SkyException`.

**Method:** The call runs the C function `rm_sky_greenwich_mean_sidereal_time`.

### `greenwichApparentSiderealTime`

`Sky::greenwichApparentSiderealTime(float $jdUt1, float $jdTt)`

**In plain words:** Tells you the star time at Greenwich with the wobble of the axis included. Use it when you need the most exact answer.

**Inputs:** jd ut1 (days), jd tt (days).

**Result:** result (rad).

**It fails when:** the C library refuses an input. The call throws `SkyException`.

**Method:** The call runs the C function `rm_sky_greenwich_apparent_sidereal_time`.

### `angularSeparation`

`Sky::angularSeparation(float $ra1, float $dec1, float $ra2, float $dec2)`

**In plain words:** Tells you how far apart two points on the sky are, as an angle. You need it to ask if two bodies are close.

**Inputs:** ra1 (rad), dec1 (rad), ra2 (rad), dec2 (rad).

**Result:** result (rad).

**It fails when:** the C library refuses an input. The call throws `SkyException`.

**Method:** The call runs the C function `rm_sky_angular_separation`.

### `sunPosition`

`Sky::sunPosition(float $jdTt)`

**In plain words:** Tells you where the Sun is on the sky at a given time. You need it for sunrise, shadows and solar panels.

**Inputs:** jd tt (days).

**Result:** a `SunPositionValues`: true longitude (rad), apparent longitude (rad), distance (km, au for the Sun), right ascension (rad), declination (rad).

**It fails when:** the C library refuses an input. The call throws `SkyException`.

**Method:** The call runs the C function `rm_sky_sun_position`.

### `moonPosition`

`Sky::moonPosition(float $jdTt)`

**In plain words:** Tells you where the Moon is on the sky at a given time, and how far away it is. You need it for moonrise, eclipses and tides.

**Inputs:** jd tt (days).

**Result:** a `MoonPositionValues`: longitude (rad), latitude (rad), distance (km, au for the Sun), parallax (rad), apparent longitude (rad), right ascension (rad), declination (rad).

**It fails when:** the C library refuses an input. The call throws `SkyException`.

**Method:** The call runs the C function `rm_sky_moon_position`.

### `geocentricObserver`

`Sky::geocentricObserver(float $latitude, float $heightM)`

**In plain words:** Tells you where an observer stands, as seen from the centre of the Earth. The Earth is a little flat, so this takes more than the latitude. You need it before `topocentric_equatorial`.

**Inputs:** latitude (rad), height m (m).

**Result:** a `ObserverPosition`: rho sin (equatorial radii), rho cos (equatorial radii).

**It fails when:** the C library refuses an input. The call throws `SkyException`.

**Method:** The call runs the C function `rm_sky_geocentric_observer`.

### `topocentricEquatorial`

`Sky::topocentricEquatorial(float $rightAscension, float $declination, float $distanceKm, float $latitude, float $heightM, float $localSiderealTime)`

**In plain words:** Tells you where a near body, such as the Moon, appears from your place, and not from the centre of the Earth. You need it when a body is close enough that your position matters.

**Inputs:** right ascension (rad), declination (rad), distance km (km), latitude (rad), height m (m), local sidereal time (rad).

**Result:** a `Equatorial`: right ascension (rad), declination (rad).

**It fails when:** the C library refuses an input. The call throws `SkyException`.

**Method:** The call runs the C function `rm_sky_topocentric_equatorial`.

### `refractionFromApparent`

`Sky::refractionFromApparent(float $altitude, float $pressureHpa, float $temperatureC)`

**In plain words:** Tells you how much the air lifts a body that you see at a given height. Use it to find the true height from the height that you see.

**Inputs:** altitude (rad), pressure hpa (hPa), temperature c (deg C).

**Result:** result (rad).

**It fails when:** the C library refuses an input. The call throws `SkyException`.

**Method:** The call runs the C function `rm_sky_refraction_from_apparent`.

### `phaseAngle`

`Sky::phaseAngle(float $elongation, float $sunDistanceKm, float $moonDistanceKm)`

**In plain words:** Tells you the angle Sun-Moon-Earth, seen from the Moon. It is small when the Moon looks full and large when it looks new.

**Inputs:** elongation (rad), sun distance km (km), moon distance km (km).

**Result:** result (rad).

**It fails when:** the C library refuses an input. The call throws `SkyException`.

**Method:** The call runs the C function `rm_sky_phase_angle`.

### `illuminatedFraction`

`Sky::illuminatedFraction(float $phaseAngle)`

**In plain words:** Tells you how much of the Moon's face is lit, from 0 (dark) to 1 (fully lit). You need it to draw the Moon or to say how bright the night is.

**Inputs:** phase angle (rad).

**Result:** result (0 to 1).

**It fails when:** the C library refuses an input. The call throws `SkyException`.

**Method:** The call runs the C function `rm_sky_illuminated_fraction`.

### `brightLimbAngle`

`Sky::brightLimbAngle(float $sunRightAscension, float $sunDeclination, float $moonRightAscension, float $moonDeclination)`

**In plain words:** Tells you which way the lit edge of the Moon points in the sky. You need it to draw the Moon with the right tilt.

**Inputs:** sun right ascension (rad), sun declination (rad), moon right ascension (rad), moon declination (rad).

**Result:** result (rad).

**It fails when:** the C library refuses an input. The call throws `SkyException`.

**Method:** The call runs the C function `rm_sky_bright_limb_angle`.

### `moonIllumination`

`Sky::moonIllumination(float $jdTt)`

**In plain words:** Tells you how lit the Moon is at a given time. It gives the elongation, the phase angle and the lit fraction in one call.

**Inputs:** jd tt (days).

**Result:** a `MoonIlluminationValues`: elongation (rad), phase angle (rad), illuminated fraction (0 to 1).

**It fails when:** the C library refuses an input. The call throws `SkyException`.

**Method:** The call runs the C function `rm_sky_moon_illumination`.

### `nextMoonQuarter`

`Sky::nextMoonQuarter(float $jdTt)`

**In plain words:** Tells you the next new Moon, first quarter, full Moon or last quarter after a given time, and when it happens.

**Inputs:** jd tt (days).

**Result:** a `MoonQuarter`: quarter (code), jd tt (days).

**It fails when:** the C library refuses an input. The call throws `SkyException`.

**Method:** The call runs the C function `rm_sky_next_moon_quarter`.

### `sunRiseSet`

`Sky::sunRiseSet(float $jdUt1Start, float $deltaT, float $latitude, float $longitude)`

**In plain words:** Tells you when the Sun rises, when it is highest and when it sets on a given day at a given place.

**Inputs:** jd ut1 start (days), delta t (s), latitude (rad), longitude (rad).

**Result:** a `DayEvents`: rise (days), transit (days), set (days), has rise (flag 0 or 1), has transit (flag 0 or 1), has set (flag 0 or 1).

**It fails when:** the C library refuses an input. The call throws `SkyException`.

**Method:** The call runs the C function `rm_sky_sun_rise_set`.

### `moonRiseSet`

`Sky::moonRiseSet(float $jdUt1Start, float $deltaT, float $latitude, float $longitude)`

**In plain words:** Tells you when the Moon rises, when it is highest and when it sets on a given day at a given place. The Moon can rise late, so a day can have no moonrise.

**Inputs:** jd ut1 start (days), delta t (s), latitude (rad), longitude (rad).

**Result:** a `DayEvents`: rise (days), transit (days), set (days), has rise (flag 0 or 1), has transit (flag 0 or 1), has set (flag 0 or 1).

**It fails when:** the C library refuses an input. The call throws `SkyException`.

**Method:** The call runs the C function `rm_sky_moon_rise_set`.

### `twilight`

`Sky::twilight(float $jdUt1Start, float $deltaT, float $latitude, float $longitude, int $kind)`

**In plain words:** Tells you when the sky becomes light in the morning and dark in the evening. You choose how dark: civil, nautical or astronomical.

**Inputs:** jd ut1 start (days), delta t (s), latitude (rad), longitude (rad), kind (code).

**Result:** a `DayEvents`: rise (days), transit (days), set (days), has rise (flag 0 or 1), has transit (flag 0 or 1), has set (flag 0 or 1).

**It fails when:** the C library refuses an input. The call throws `SkyException`.

**Method:** The call runs the C function `rm_sky_twilight`.

### `sunTimes`

`Sky::sunTimes(int $year, int $month, int $day, float $utcOffsetHours, float $latitudeDeg, float $longitudeDeg)`

**In plain words:** Gives sunrise, solar noon, sunset, the three kinds of dawn and dusk, and the length of the day for one date and place, in one record. In Rust it is `ricemath_sky::whole_task::sun_times`, not at the crate root. C, WebAssembly, Python, Go (`sky.SunTimes`), Perl (`sun_times`), R (`sun_times`) and MATLAB/Octave (`ricemath.sky.sun_times`) have it too. C, WebAssembly and Python take plain numbers: a caller with measured inputs uses `sun_rise_set_u` and `twilight_u`.

**Inputs:** year (whole years), month (number), day (days), utc offset hours (h), latitude deg (deg), longitude deg (deg).

**Result:** a `SunTimesValues`: sunrise (days), noon (days), sunset (days), civil dawn (days), civil dusk (days), nautical dawn (days), nautical dusk (days), astronomical dawn (days), astronomical dusk (days), has sunrise (flag 0 or 1), has noon (flag 0 or 1), has sunset (flag 0 or 1), has civil dawn (flag 0 or 1), has civil dusk (flag 0 or 1), has nautical dawn (flag 0 or 1), has nautical dusk (flag 0 or 1), has astronomical dawn (flag 0 or 1), has astronomical dusk (flag 0 or 1), day length (days), kind (code), delta t (s).

**It fails when:** the C library refuses an input. The call throws `SkyException`.

**Method:** The call runs the C function `rm_sky_sun_times`.

### `julianDay`

`Sky::julianDay(int $year, int $month, float $day)`

**In plain words:** Turns a calendar date into a Julian day number. You need it when you want to do math with dates. Use it first, before most other functions.

**Inputs:** year (whole years), month (number), day (days).

**Result:** result (days).

**It fails when:** the C library refuses an input. The call throws `SkyException`.

**Method:** The call runs the C function `rm_sky_julian_day`.

### `refractionFromTrue`

`Sky::refractionFromTrue(float $altitude, float $pressureHpa, float $temperatureC)`

**In plain words:** Tells you how much the air lifts a body at a given true height. Use it to find the height that you will see from the true height.

**Inputs:** altitude (rad), pressure hpa (hPa), temperature c (deg C).

**Result:** result (rad).

**It fails when:** the C library refuses an input. The call throws `SkyException`.

**Method:** The call runs the C function `rm_sky_refraction_from_true`.

Not in this language: rise_transit_set

<!-- sections: end -->

## Release notes

No release yet. The package is in the source tree only.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-sky/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
