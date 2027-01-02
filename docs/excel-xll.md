# Excel XLL

The main Excel page, with a plain-language section for every function, is
[docs/excel.md](https://github.com/ricemath/ricemath-sky/blob/main/docs/excel.md).
This page keeps the install steps and the technical text of the XLL.

## Install

The native add-in in `excel-xll/` supports **64-bit Excel for Windows only**.
It is not signed and not published. The XLL is never code-signed.
The build has no signing step or certificate placeholder.

### Build

Run from the repository root with mingw-w64 (`x86_64-w64-mingw32-gcc`), the Rust
`x86_64-pc-windows-gnu` target and wine installed.

Build the C static library with:

```sh
cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-sky-capi
cargo rustc --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-sky-capi --lib --crate-type staticlib -- --print native-static-libs
```

It uses the reported native libraries to link `excel-xll/src/xll.c` as a shared
library and `excel-xll/tests/harness.c` as an executable against
`target/x86_64-pc-windows-gnu/release/libricemath_sky_capi.a`.
The outputs are **`target/xll/ricemath_sky.xll`** and `target/xll/harness.exe`.
No Microsoft SDK is required.

### Add it to Excel

Do these steps by hand on your computer, on Windows:

1. Copy `ricemath_sky.xll` to a trusted folder that you control.
2. For a downloaded file, right-click the copied XLL, select **Properties**, tick
   **Unblock**, then select **Apply** and **OK** before adding it to Excel.
   Windows shows Unblock only when it has marked the file as downloaded.
3. In 64-bit Excel choose **File > Options > Add-ins**. At **Manage**, select
   **Excel Add-ins**, choose **Go > Browse**, and select the copied XLL. Enable
   its checkbox and select **OK**.
4. Enter a formula such as `=SKY.JULIAN_DAY(2024,6,21)`.

The add-in is never signed. **Windows SmartScreen or Excel may warn about
an unsigned add-in.** Unblock does not add a signature or override organizational
policy. Follow the local trust policy of your organization; do not disable global protections.
To stop loading it, clear its checkbox in Excel Add-ins. Close Excel before
replacing the XLL file.

## Which route

Use the [Office.js add-in](https://github.com/ricemath/ricemath-sky/blob/main/docs/excel.md) where it exists: Excel on the web, Mac and Windows.
It runs the WebAssembly wrapper in a hosted runtime page.
The XLL runs in Windows desktop Excel, needs no web server, and is the faster route
for large sheets because calls go directly to the native C library.
Both routes use the same names `SKY.<ID>`: **load only one** in a workbook.
The table below is the XLL's complete set; Office.js exposes additional functions.

## Functions

Constellation boundaries are four-column numeric ranges: `ra_low`, `ra_high`, `dec_low`,
`packed_label`, in radians and ordered north to south. Pack three ASCII label bytes as
`b0*65536+b1*256+b2`. Supply your own rows; no IAU boundary table is bundled. A nil or
missing range means no rows. The result is `[has_match, packed_label]`, both zero if absent.

All other inputs are Excel numbers passed as C `double`. Calendar year, month and twilight
kind must be whole numbers. Angles are radians; latitude and declination are in
[-pi/2, pi/2], longitude is positive east, and azimuth runs from north towards east.
`jd_tt` is a TT Julian day; `jd_ut1` and `jd_ut1_start` are UT1 Julian days.
`delta_t` is TT minus UT1 in seconds. These are not Excel date serial numbers or UTC.
Model dates must lie within 365250 days of 2451545 (approximately years 1000–3000).
Calendar years range from -9999 to 9999, including year zero.
Distances are km except the Sun position distance, which is au; heights are metres.
See [C input rules](c-api.md#names-types-and-units) and the
[Rust input limits](../README.md#handle-errors-and-inputs) for remaining domains.

`next_apsis_search`, `planet_transit_search` and `rise_transit_set` are not in the XLL: each needs a function as an input,
and a cell cannot hold a function. The 17 other functions of the C library that this XLL lacked (day of week and year, Easter, Unix time, equinox and solstice, equation of time, Sun hour angle, Sun and Moon horizontal and topocentric positions, lunar shadow radii, next solar longitude, Moon apsis and node, lunar and solar eclipse) are in the table below. Their `_U` forms are not written yet.

A result with several fields is one row in the order shown. Use a dynamic array
(spill) formula or `INDEX` to select a field. All fields in result rows, including flags and enum
codes, are numeric. `SKY.VERSION()` returns text. `SUN_TIMES` uses zero for an absent time and a presence flag of 0.
Other absent events have NaN for their time and a presence flag of 0;
a present event has flag 1. Check flags before using event times. Polar day and
night are successful results. Hourly sampling can miss two crossings within an hour.
The callback-based `rise_transit_set` is not exposed as a worksheet function.

| Excel name | Arguments (units, range) | Result | C function |
|---|---|---|---|
| `SKY.SUN_TIMES` | integer year, month, day; UTC offset hours [-14,14]; latitude degrees north [-90,90]; longitude degrees east [-180,180] | row: nine local hours, nine presence flags, day length hours, kind 0 normal/1 polar day/2 polar night, delta T seconds | `rm_sky_sun_times` |
| `SKY.VERSION` | none | linked library version text | `rm_sky_version` |
| `SKY.CONSTELLATION_AT` | right_ascension, declination (radians), jd_tt, boundaries (four-column numeric matrix) | row: has_match, packed_label | `rm_sky_constellation_at` |
| `SKY.CONSTELLATION_AT_B1875` | right_ascension, declination (B1875 radians), boundaries (four-column numeric matrix) | row: has_match, packed_label | `rm_sky_constellation_at_b1875` |
| `SKY.MEAN_OBLIQUITY` | jd_tt (TT Julian day, within 365250 days of 2451545) | obliquity, radians | `rm_sky_mean_obliquity` |
| `SKY.NUTATION` | jd_tt | row: longitude, obliquity (radians) | `rm_sky_nutation` |
| `SKY.ECLIPTIC_TO_EQUATORIAL` | longitude, latitude, obliquity (radians; latitude and obliquity in [-pi/2, pi/2]) | row: right_ascension, declination | `rm_sky_ecliptic_to_equatorial` |
| `SKY.EQUATORIAL_TO_ECLIPTIC` | right_ascension, declination, obliquity (radians) | row: longitude, latitude | `rm_sky_equatorial_to_ecliptic` |
| `SKY.EQUATORIAL_TO_HORIZONTAL` | hour_angle, declination, latitude (radians) | row: azimuth, altitude | `rm_sky_equatorial_to_horizontal` |
| `SKY.HORIZONTAL_TO_EQUATORIAL` | azimuth, altitude, latitude (radians) | row: hour_angle, declination | `rm_sky_horizontal_to_equatorial` |
| `SKY.PARALLACTIC_ANGLE` | hour_angle, declination, latitude (radians) | angle, radians | `rm_sky_parallactic_angle` |
| `SKY.GREENWICH_MEAN_SIDEREAL_TIME` | jd_ut1 (UT1 Julian day, within 365250 days of 2451545) | radians in [0, 2 pi) | `rm_sky_greenwich_mean_sidereal_time` |
| `SKY.GREENWICH_APPARENT_SIDEREAL_TIME` | jd_ut1, jd_tt | radians in [0, 2 pi) | `rm_sky_greenwich_apparent_sidereal_time` |
| `SKY.ANGULAR_SEPARATION` | ra1, dec1, ra2, dec2 (radians; declinations in [-pi/2, pi/2]) | radians in [0, pi] | `rm_sky_angular_separation` |
| `SKY.PRECESS_EQUATORIAL` | right_ascension, declination (radians), jd_tt_from, jd_tt_to (TT Julian days) | row: right_ascension, declination | `rm_sky_precess_equatorial` |
| `SKY.EQUATORIAL_TO_GALACTIC` | right_ascension, declination (radians) | row: longitude, latitude | `rm_sky_equatorial_to_galactic` |
| `SKY.GALACTIC_TO_EQUATORIAL` | longitude, latitude (radians) | row: right_ascension, declination | `rm_sky_galactic_to_equatorial` |
| `SKY.PHASE_ANGLE` | elongation (radians, [0, pi]), sun_distance_km, moon_distance_km (km, positive) | radians | `rm_sky_phase_angle` |
| `SKY.ILLUMINATED_FRACTION` | phase_angle (radians, [0, pi]) | fraction in [0, 1] | `rm_sky_illuminated_fraction` |
| `SKY.BRIGHT_LIMB_ANGLE` | sun_right_ascension, sun_declination, moon_right_ascension, moon_declination (radians) | radians | `rm_sky_bright_limb_angle` |
| `SKY.GEOCENTRIC_OBSERVER` | latitude (radians), height_m (metres) | row: rho_sin, rho_cos (Earth equatorial radii) | `rm_sky_geocentric_observer` |
| `SKY.TOPOCENTRIC_EQUATORIAL` | right_ascension, declination (radians), distance_km (km, positive), latitude (radians), height_m (metres), local_sidereal_time (radians) | row: right_ascension, declination | `rm_sky_topocentric_equatorial` |
| `SKY.REFRACTION_FROM_APPARENT` | altitude (radians), pressure_hpa (hPa, positive), temperature_c (degrees C) | radians | `rm_sky_refraction_from_apparent` |
| `SKY.REFRACTION_FROM_TRUE` | altitude (radians), pressure_hpa (hPa, positive), temperature_c (degrees C) | radians | `rm_sky_refraction_from_true` |
| `SKY.JULIAN_DAY` | year (whole, [-9999, 9999]), month (whole, [1, 12]), day (with fraction) | Julian day | `rm_sky_julian_day` |
| `SKY.CALENDAR_DATE` | jd (Julian day) | row: year, month, day (with fraction) | `rm_sky_calendar_date` |
| `SKY.DELTA_T` | year (decimal year) | seconds | `rm_sky_delta_t` |
| `SKY.TT_FROM_UT1` | jd_ut1, delta_t (seconds) | TT Julian day | `rm_sky_tt_from_ut1` |
| `SKY.UT1_FROM_TT` | jd_tt, delta_t (seconds) | UT1 Julian day | `rm_sky_ut1_from_tt` |
| `SKY.MOON_POSITION` | jd_tt | row: longitude, latitude, distance (km), parallax, apparent_longitude, right_ascension, declination | `rm_sky_moon_position` |
| `SKY.MOON_RISE_SET` | jd_ut1_start (UT1 Julian day of the day start), delta_t, latitude, longitude | row: rise, transit, set (UT1 Julian days), has_rise, has_transit, has_set (1 or 0) | `rm_sky_moon_rise_set` |
| `SKY.SUN_POSITION` | jd_tt | row: true_longitude, apparent_longitude, distance (au), right_ascension, declination | `rm_sky_sun_position` |
| `SKY.MOON_ILLUMINATION` | jd_tt | row: elongation, phase_angle (radians), illuminated_fraction | `rm_sky_moon_illumination` |
| `SKY.NEXT_MOON_QUARTER` | jd_tt | row: quarter (0 new, 1 first, 2 full, 3 last), jd_tt | `rm_sky_next_moon_quarter` |
| `SKY.NEXT_APSIS_KEPLER` | jd_tt, apsis (0 perihelion, 1 aphelion), epoch_jd_tt, mean_anomaly (radians), mean_motion (radians per day), semi_major_axis (au), eccentricity | row: jd_tt, distance (au) | `rm_sky_next_apsis_kepler` |
| `SKY.LOCAL_SOLAR_ECLIPSE` | jd_tt, delta_t, latitude, longitude, height_m | row of 16: has_eclipse, has_second, has_third, kind, maximum, magnitude, ratio, contacts 1 to 4 | `rm_sky_local_solar_eclipse` |
| `SKY.DAY_OF_WEEK` | jd (Julian day) | day of the week, 0 Sunday to 6 Saturday | `rm_sky_day_of_week` |
| `SKY.DAY_OF_YEAR` | year (whole), month (whole), day (whole) | day of the year, 1 to 366 | `rm_sky_day_of_year` |
| `SKY.GREGORIAN_EASTER` | year (whole, [-9999, 9999]) | row: month, day | `rm_sky_gregorian_easter` |
| `SKY.JD_FROM_UNIX` | seconds (Unix seconds) | Julian day | `rm_sky_jd_from_unix` |
| `SKY.UNIX_FROM_JD` | jd (Julian day) | Unix seconds | `rm_sky_unix_from_jd` |
| `SKY.EQUINOX_SOLSTICE` | year (whole), k (0 March equinox, 1 June solstice, 2 September equinox, 3 December solstice) | TT Julian day | `rm_sky_equinox_solstice` |
| `SKY.EQUATION_OF_TIME` | jd_tt | radians | `rm_sky_equation_of_time` |
| `SKY.SUN_HOUR_ANGLE` | jd_ut1, delta_t (seconds), longitude (radians, east positive) | radians | `rm_sky_sun_hour_angle` |
| `SKY.SUN_HORIZONTAL` | jd_ut1, delta_t, latitude, longitude (radians) | row: azimuth, altitude (radians) | `rm_sky_sun_horizontal` |
| `SKY.MOON_HORIZONTAL` | jd_ut1, delta_t, latitude, longitude (radians), height_m (metres) | row: azimuth, altitude (radians) | `rm_sky_moon_horizontal` |
| `SKY.MOON_TOPOCENTRIC` | jd_ut1, delta_t, latitude, longitude (radians), height_m (metres) | row: right_ascension, declination (radians) | `rm_sky_moon_topocentric` |
| `SKY.LUNAR_SHADOW_RADII` | jd_tt | row: umbra, penumbra (radians) | `rm_sky_lunar_shadow_radii` |
| `SKY.NEXT_SOLAR_LONGITUDE` | jd_tt, longitude (radians) | TT Julian day | `rm_sky_next_solar_longitude` |
| `SKY.NEXT_MOON_APSIS` | jd_tt | row: perigee (1 perigee, 0 apogee), jd_tt, distance (km) | `rm_sky_next_moon_apsis` |
| `SKY.NEXT_MOON_NODE` | jd_tt | row: ascending (1 ascending, 0 descending), jd_tt | `rm_sky_next_moon_node` |
| `SKY.NEXT_LUNAR_ECLIPSE` | jd_tt | row: kind (0 penumbral, 1 partial, 2 total), jd_tt, separation, umbral_magnitude, penumbral_magnitude | `rm_sky_next_lunar_eclipse` |
| `SKY.NEXT_SOLAR_ECLIPSE` | jd_tt | row: kind (0 partial, 1 annular, 2 total), jd_tt, axis_distance (Earth equatorial radii) | `rm_sky_next_solar_eclipse` |
| `SKY.SUN_RISE_SET` | jd_ut1_start, delta_t, latitude, longitude | row: rise, transit, set, has_rise, has_transit, has_set | `rm_sky_sun_rise_set` |
| `SKY.TWILIGHT` | jd_ut1_start, delta_t, latitude, longitude, kind (0 civil, 1 nautical, 2 astronomical) | row: rise, transit, set, has_rise, has_transit, has_set | `rm_sky_twilight` |
| `SKY.MEAN_OBLIQUITY_BATCH` | jd_tt (range) | rows: obliquity (radians), first invalid index, its error code | `rm_sky_mean_obliquity_batch` |
| `SKY.GREENWICH_MEAN_SIDEREAL_TIME_BATCH` | jd_ut1 (range) | rows: sidereal time (radians), first invalid index, its error code | `rm_sky_greenwich_mean_sidereal_time_batch` |
| `SKY.ILLUMINATED_FRACTION_BATCH` | phase_angle (range, radians) | rows: illuminated fraction, first invalid index, its error code | `rm_sky_illuminated_fraction_batch` |
| `SKY.TT_FROM_UT1_BATCH` | jd_ut1 (range), delta_t (range, seconds) | rows: TT Julian day, first invalid index, its error code | `rm_sky_tt_from_ut1_batch` |
| `SKY.UT1_FROM_TT_BATCH` | jd_tt (range), delta_t (range, seconds) | rows: UT1 Julian day, first invalid index, its error code | `rm_sky_ut1_from_tt_batch` |

Examples of the new functions (output of the C library, which the harness compares bit for bit):
`=SKY.GREGORIAN_EASTER(2024)` gives the row 3, 31; `=SKY.DAY_OF_WEEK(2460482.5)` gives 5 (Friday);
`=SKY.EQUINOX_SOLSTICE(2024,1)` gives 2460482.36769. An invalid input (year 10000, NaN) gives `#NUM!`.

The five `_BATCH` functions take ranges of numbers and make one call of the C batch function. The result has one row for each input row, with three cells: the value, the index of the first invalid input (-1 when none) and its error code (0 when none). An invalid input gives NaN in its row and the other rows are still computed. Ranges must have equal lengths, and an empty range cannot be passed from a sheet. Unequal lengths give `#VALUE!`.

Quarter codes: 0 new Moon, 1 first quarter, 2 full Moon, 3 last quarter.
Twilight kind: 0 civil (-6 degrees), 1 nautical (-12 degrees), 2 astronomical
(-18 degrees). Event rows contain rise, upper transit, set (UT1 Julian days), then
has_rise, has_transit, has_set. Moon position returns longitude, latitude, distance
(km), parallax, apparent longitude, right ascension, declination, in that order;
all its angular fields are radians. Sun position returns true longitude, apparent
longitude, distance (au), right ascension, declination.

## Uncertainty

Existing formulas do not change: every function above keeps its name, its arguments and its result. For a measured input there is a second function with `_U` at the end. The same name cannot work, because a cell holds one number.

| | Plain | With uncertainty |
|---|---|---|
| Formula | `=SKY.DELTA_T(2024.5)` | `=SKY.DELTA_T_U(2024.5, 0.001)` |
| Result | one number | one row of three cells: value, std_dev, note |

The arguments are the inputs in the same order as the plain function, then one standard deviation for each real input in the same order. The result has one row for each output: value, std_dev, note. An empty standard deviation cell counts as 0. A refused call (a negative, infinite or NaN std_dev, or an input out of range) shows `#NUM!`; an XLL cell cannot carry the reason text, so use the add-in (`docs/excel.md`) when you need it. The note cell is empty, or holds the `near_limit` warning as text. An output that is unavailable has `#N/A` in the first two cells and the reason in the note cell. Functions that this XLL does not have (`EQUATION_OF_TIME`, `SUN_HOUR_ANGLE`, `SUN_HORIZONTAL`, `MOON_TOPOCENTRIC`, `MOON_HORIZONTAL`, `LUNAR_SHADOW_RADII`, `NEXT_SOLAR_LONGITUDE`, `JD_FROM_UNIX`, `UNIX_FROM_JD`) have no `_U` function here.

| Excel name | Arguments | Result | C function |
|---|---|---|---|
| `SKY.JULIAN_DAY_U` | year, month, day, day_std | 1 row(s): value, std_dev, note | `rm_sky_julian_day_propagate` |
| `SKY.DELTA_T_U` | year, year_std | 1 row(s): value, std_dev, note | `rm_sky_delta_t_propagate` |
| `SKY.TT_FROM_UT1_U` | jd_ut1, delta_t, jd_ut1_std, delta_t_std | 1 row(s): value, std_dev, note | `rm_sky_tt_from_ut1_propagate` |
| `SKY.UT1_FROM_TT_U` | jd_tt, delta_t, jd_tt_std, delta_t_std | 1 row(s): value, std_dev, note | `rm_sky_ut1_from_tt_propagate` |
| `SKY.MEAN_OBLIQUITY_U` | jd_tt, jd_tt_std | 1 row(s): value, std_dev, note | `rm_sky_mean_obliquity_propagate` |
| `SKY.NUTATION_U` | jd_tt, jd_tt_std | 2 row(s): value, std_dev, note | `rm_sky_nutation_propagate` |
| `SKY.ECLIPTIC_TO_EQUATORIAL_U` | longitude, latitude, obliquity, longitude_std, latitude_std, obliquity_std | 2 row(s): value, std_dev, note | `rm_sky_ecliptic_to_equatorial_propagate` |
| `SKY.EQUATORIAL_TO_HORIZONTAL_U` | hour_angle, declination, latitude, hour_angle_std, declination_std, latitude_std | 2 row(s): value, std_dev, note | `rm_sky_equatorial_to_horizontal_propagate` |
| `SKY.HORIZONTAL_TO_EQUATORIAL_U` | azimuth, altitude, latitude, azimuth_std, altitude_std, latitude_std | 2 row(s): value, std_dev, note | `rm_sky_horizontal_to_equatorial_propagate` |
| `SKY.PARALLACTIC_ANGLE_U` | hour_angle, declination, latitude, hour_angle_std, declination_std, latitude_std | 1 row(s): value, std_dev, note | `rm_sky_parallactic_angle_propagate` |
| `SKY.GREENWICH_MEAN_SIDEREAL_TIME_U` | jd_ut1, jd_ut1_std | 1 row(s): value, std_dev, note | `rm_sky_greenwich_mean_sidereal_time_propagate` |
| `SKY.GREENWICH_APPARENT_SIDEREAL_TIME_U` | jd_ut1, jd_tt, jd_ut1_std, jd_tt_std | 1 row(s): value, std_dev, note | `rm_sky_greenwich_apparent_sidereal_time_propagate` |
| `SKY.ANGULAR_SEPARATION_U` | ra1, dec1, ra2, dec2, ra1_std, dec1_std, ra2_std, dec2_std | 1 row(s): value, std_dev, note | `rm_sky_angular_separation_propagate` |
| `SKY.PRECESS_EQUATORIAL_U` | right_ascension, declination, jd_tt_from, jd_tt_to, right_ascension_std, declination_std, jd_tt_from_std, jd_tt_to_std | 2 row(s): value, std_dev, note | `rm_sky_precess_equatorial_propagate` |
| `SKY.EQUATORIAL_TO_ECLIPTIC_U` | right_ascension, declination, obliquity, right_ascension_std, declination_std, obliquity_std | 2 row(s): value, std_dev, note | `rm_sky_equatorial_to_ecliptic_propagate` |
| `SKY.EQUATORIAL_TO_GALACTIC_U` | right_ascension, declination, right_ascension_std, declination_std | 2 row(s): value, std_dev, note | `rm_sky_equatorial_to_galactic_propagate` |
| `SKY.GALACTIC_TO_EQUATORIAL_U` | longitude, latitude, longitude_std, latitude_std | 2 row(s): value, std_dev, note | `rm_sky_galactic_to_equatorial_propagate` |
| `SKY.SUN_POSITION_U` | jd_tt, jd_tt_std | 5 row(s): value, std_dev, note | `rm_sky_sun_position_propagate` |
| `SKY.MOON_POSITION_U` | jd_tt, jd_tt_std | 7 row(s): value, std_dev, note | `rm_sky_moon_position_propagate` |
| `SKY.GEOCENTRIC_OBSERVER_U` | latitude, height_m, latitude_std, height_m_std | 2 row(s): value, std_dev, note | `rm_sky_geocentric_observer_propagate` |
| `SKY.TOPOCENTRIC_EQUATORIAL_U` | right_ascension, declination, distance_km, latitude, height_m, local_sidereal_time, right_ascension_std, declination_std, distance_km_std, latitude_std, height_m_std, local_sidereal_time_std | 2 row(s): value, std_dev, note | `rm_sky_topocentric_equatorial_propagate` |
| `SKY.REFRACTION_FROM_APPARENT_U` | altitude, pressure_hpa, temperature_c, altitude_std, pressure_hpa_std, temperature_c_std | 1 row(s): value, std_dev, note | `rm_sky_refraction_from_apparent_propagate` |
| `SKY.REFRACTION_FROM_TRUE_U` | altitude, pressure_hpa, temperature_c, altitude_std, pressure_hpa_std, temperature_c_std | 1 row(s): value, std_dev, note | `rm_sky_refraction_from_true_propagate` |
| `SKY.PHASE_ANGLE_U` | elongation, sun_distance_km, moon_distance_km, elongation_std, sun_distance_km_std, moon_distance_km_std | 1 row(s): value, std_dev, note | `rm_sky_phase_angle_propagate` |
| `SKY.ILLUMINATED_FRACTION_U` | phase_angle, phase_angle_std | 1 row(s): value, std_dev, note | `rm_sky_illuminated_fraction_propagate` |
| `SKY.BRIGHT_LIMB_ANGLE_U` | sun_right_ascension, sun_declination, moon_right_ascension, moon_declination, sun_right_ascension_std, sun_declination_std, moon_right_ascension_std, moon_declination_std | 1 row(s): value, std_dev, note | `rm_sky_bright_limb_angle_propagate` |
| `SKY.MOON_ILLUMINATION_U` | jd_tt, jd_tt_std | 3 row(s): value, std_dev, note | `rm_sky_moon_illumination_propagate` |
| `SKY.JD_FROM_UNIX_U` | seconds, seconds_std | 1 row(s): value, std_dev, note | `rm_sky_jd_from_unix_propagate` |
| `SKY.UNIX_FROM_JD_U` | jd, jd_std | 1 row(s): value, std_dev, note | `rm_sky_unix_from_jd_propagate` |
| `SKY.EQUATION_OF_TIME_U` | jd_tt, jd_tt_std | 1 row(s): value, std_dev, note | `rm_sky_equation_of_time_propagate` |
| `SKY.SUN_HOUR_ANGLE_U` | jd_ut1, delta_t, longitude, jd_ut1_std, delta_t_std, longitude_std | 1 row(s): value, std_dev, note | `rm_sky_sun_hour_angle_propagate` |
| `SKY.SUN_HORIZONTAL_U` | jd_ut1, delta_t, latitude, longitude, jd_ut1_std, delta_t_std, latitude_std, longitude_std | 2 row(s): value, std_dev, note | `rm_sky_sun_horizontal_propagate` |
| `SKY.MOON_TOPOCENTRIC_U` | jd_ut1, delta_t, latitude, longitude, height_m, jd_ut1_std, delta_t_std, latitude_std, longitude_std, height_m_std | 2 row(s): value, std_dev, note | `rm_sky_moon_topocentric_propagate` |
| `SKY.MOON_HORIZONTAL_U` | jd_ut1, delta_t, latitude, longitude, height_m, jd_ut1_std, delta_t_std, latitude_std, longitude_std, height_m_std | 2 row(s): value, std_dev, note | `rm_sky_moon_horizontal_propagate` |
| `SKY.LUNAR_SHADOW_RADII_U` | jd_tt, jd_tt_std | 2 row(s): value, std_dev, note | `rm_sky_lunar_shadow_radii_propagate` |
| `SKY.NEXT_SOLAR_LONGITUDE_U` | jd_tt, longitude, jd_tt_std, longitude_std | 1 row(s): value, std_dev, note | `rm_sky_next_solar_longitude_propagate` |

## Errors

| C result kind | Excel cell |
|---|---|
| Invalid input, including non-finite numbers and invalid integer arguments | `#NUM!` |
| No value | `#NUM!` |
| Other failures, including no convergence | `#VALUE!` |

Excel handles argument coercion for numeric arguments before entering a UDF.
The XLL does not expose the C error-detail struct to a cell.

## The declarations

`excel-xll/src/xll_abi.h` is the project's own declaration text from public Excel
C API interface facts. No Microsoft SDK file is in the tree, fetched by the build,
or needed to compile it. It declares only the parts this XLL uses, including
`XLOPER12`, counted UTF-16 strings and the `MdCallBack12` host callback.
The declarations are covered by the repository's **MIT OR Apache-2.0** licence;
no Microsoft SDK code or SDK licence is incorporated.
Compile-time size checks pin the x64 layout: 8-byte pointers, 2-byte `XCHAR`,
32-byte `XLOPER12`, and `xltype` at offset 24. The harness also checks the size
and type offset. These checks do not establish compatibility with 32-bit Excel.

## Example

`excel-xll/tests/docs.c` calls exported UDFs from three modules: frames,
illumination and time. It prints the following lines with 12 significant digits
and an invalid-month `#NUM!` case, then compares them with this block.
It checks every registered Excel id against the function table above. A missing
document, missing id or changed example fails the harness; for an example
mismatch it prints the first differing line with both values.

<!-- expected output of the XLL harness example -->
```text
SKY.MEAN_OBLIQUITY(2451545) = 0.409092804222
SKY.ILLUMINATED_FRACTION(1) = 0.770151152934
SKY.JULIAN_DAY(2024,6,21) = 2460482.5
SKY.JULIAN_DAY(2024,13,1) = #NUM!
```

## Technical notes

### Build with the gate

Run from the repository root with mingw-w64 (`x86_64-w64-mingw32-gcc`), the Rust
`x86_64-pc-windows-gnu` target and wine installed:

```sh
nice -n 10 tools/gate.sh
```

XLL steps report `SKIPPED` if their prerequisites
are missing; a skipped harness does not validate an XLL build.

### Lint and tests

The gate uses gcc with `-std=c11 -O2 -static-libgcc`, `-Werror`, include paths
`-Icapi/include -Iexcel-xll/src`, and these warning/analyzer flags:

```text
-Wall -Wextra -Wpedantic -Wconversion -Wsign-conversion -Wshadow
-Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align
-Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer
```

It runs `clang-tidy` with `excel-xll/.clang-tidy`, warnings as errors, the
`x86_64-w64-mingw32` target, C11 and mingw system headers. It runs `cppcheck`
with `--platform=win64 --enable=warning,style,performance,portability
--error-exitcode=1 --inline-suppr --std=c11` on the XLL sources and tests.
A lint exception must be local, name its check, and explain the reason:

```c
// NOLINT(<check>): <reason>
// cppcheck-suppress <id> ; <reason>
```

The fixed gate builds the harness as one translation unit: it includes `replay.c`
and `docs.c`. The stand-in Excel host checks registration, ABI layout, exported
functions, integer rejection, output shapes, error mapping and equality with C
results. It replays the generated fixtures under wine and compares numeric bits.
No Excel installation is needed for these checks; a real Excel install remains
a check that you can run.

The gate generates replay results and runs the harness from the repository root:

```sh
cargo run --offline --locked -j 2 --quiet -p ricemath-sky-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_sky.xll target/xll/fixture_results.tsv tests/fixtures
```

The wine prefix is `target/xll/wine`; the DLL overrides disable `mscoree` and
`mshtml` so the test does not request their installers. The full gate must exit 0
with last line `GATE GREEN`.

`local_solar_eclipse_u`: not exported; this Rust uncertainty form requires a separate excel-xll binding task.
