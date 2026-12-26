# Uncertainty scope

Which functions have a `_u` and a `_propagate` form, and where the formula has a seam.

## Part 2 (parallax, refraction, time)

| Function | In scope | Seam or limit |
|---|---|---|
| `geocentric_observer` | yes | none (smooth); `latitude` and `height_m` have ranges (near_limit) |
| `topocentric_equatorial` | yes | none (smooth); ranges of `declination`, `distance_km`, `latitude`, `height_m` |
| `refraction_from_apparent`, `refraction_from_true` | yes | CORNER where the raw refraction crosses 0 (the clamp `max(raw, 0)`, near the zenith); the step is 0 |
| `julian_day` | yes (`day` only; year and month stay plain) | range of `day` |
| `delta_t` | yes | the pieces meet at 1900, 1920, 1941, 1961, 1986, 2005, 2050, 2150: CORNER when the step is at most 0.01 u, else JUMP (the one output gives an error) |
| `tt_from_ut1`, `ut1_from_tt`, `jd_from_unix`, `unix_from_jd` | yes | none (linear) |
| `calendar_date` | no | integer year and month; the day number jumps at each midnight |
| `day_of_week` | no | the output is an integer |

## Part 2 (planet_events, moon)

| Function | In scope | Seam or limit |
|---|---|---|
| `next_apsis_kepler` | yes | none; the implicit derivative of the apsis condition; ranges of the orbit elements |
| `moon_position` | yes | none (smooth); the wrap of an angle to `[0, 2 pi)` changes a value by a whole turn and no derivative; range of `jd_tt` |
| `sun_position`, `equation_of_time`, `sun_hour_angle`, `sun_horizontal` | yes (part 3) | none (smooth); the wrap of an angle changes a value by a whole turn and no derivative; ranges of `jd_tt`, `jd_ut1`, `delta_t`, `latitude`; the azimuth has no slope at the zenith |
| `moon_rise_set`, `sun_rise_set`, `twilight` | yes (part 3) | root search: implicit derivative `-f_p/f_t` of the altitude (or hour angle) equation; the start day has slope 0; JUMP (output unavailable) when the event is within 2 standard deviations of the edge of the day; ranges of `jd_ut1_start`, `delta_t`, `latitude`, `longitude` |
| `next_solar_longitude`, `next_moon_quarter` | yes (part 3) | implicit derivative `1/L'`; JUMP (error) within 2 standard deviations of the start day |
| `moon_illumination`, `lunar_shadow_radii` | yes (part 3) | none (smooth); range of `jd_tt`; the elongation has no slope at a lunar latitude of 0 with equal longitudes |
| `next_moon_apsis`, `next_moon_node`, `next_lunar_eclipse`, `next_solar_eclipse` | yes (part 3) | the only real input is the start day `jd_tt`, which only selects the event: every slope is 0 and std_dev is 0; JUMP (error) when the event is within 2 standard deviations of the start day; range of `jd_tt` |
| `local_solar_eclipse` | no | not written: its observer inputs (`delta_t`, `latitude`, `longitude`, `height_m`) move the time of greatest eclipse, which needs the implicit derivative of a minimum search of the disk separation; a later row writes it |
| `sun_times` | no | not in scope for the C forms: the result is a record, and each part has its own form for uncertain numbers (`sun_rise_set` and `twilight`); the Rust function `sun_times_u` takes a measured latitude and longitude |
| `moon_topocentric`, `moon_horizontal` | yes | none; ranges of `jd_ut1`, `delta_t`, `latitude`, `height_m`; the azimuth has no slope at the zenith (output unavailable when the input has std_dev > 0) |

## Excel (add-in and XLL)

Every function above that the add-in or the XLL already has gets a `_U` function with the same inputs, then one standard deviation for each real input (see `docs/excel.md` and `docs/excel-xll.md`). The functions marked `no`, the root searches (`moon_rise_set`, `sun_rise_set`, `twilight`, `next_*`) and `local_solar_eclipse` have no `_U` function in Excel. The XLL has no `equation_of_time`, `sun_hour_angle`, `sun_horizontal`, `moon_topocentric`, `moon_horizontal`, `lunar_shadow_radii`, `next_solar_longitude`, `jd_from_unix` or `unix_from_jd`, so it has no `_U` form of them.

## Java

The Java package has a `Measured` overload for every in-scope function that has a C `_propagate` form (the first group of the C header). The functions that the C header does not yet cover have no Java overload. The seams and limits are those of the C functions.

## Ada

The Ada package has a `Measured` overload for the first functions of the C header (the first group plus `moon_illumination`, `moon_topocentric`, `moon_horizontal`, `geocentric_observer`, `topocentric_equatorial`, `equation_of_time`, `sun_hour_angle`, `sun_horizontal`, `moon_position`). The nine functions of part 1 use a numeric gradient of the plain call. Part 2 adds `next_moon_quarter` and `next_solar_longitude` (the start day only selects the event, slope 0; the longitude has the implicit slope 1/L'; unavailable when the event is within 2 standard deviations of the start day). Part 2 also adds `lunar_shadow_radii`, `next_moon_apsis`, `next_moon_node`, `next_lunar_eclipse`, `next_solar_eclipse` (start day only selects the event: slope 0; unavailable when the event changes within 2 standard deviations of the start day) and `next_apsis_kepler`. Every function of the C header with a `_u` or `_propagate` form has a `Measured` overload in Ada; no function needs a stated exclusion. The seams and limits are those of the C functions.

Part 3: the test `tests/ada_uncertainty_coverage.rs` runs in the gate. It reads the C header and `ada/src/*.ads` and fails when a function with a `_u` or `_propagate` form has no `Measured` overload of the same name, unless the function is in the short reasoned list of the test (empty today). `docs/pages/ada-uncertainty.md` is made by `tools/gen_ada_uncertainty_docs.py`.

## Go

The Go package (native, no cgo) has `U` and `Propagate` forms for the functions of the C header that appear in the `_propagate` group, in this order. Done in part 1 (first half of the missing list): `illuminated_fraction`, `angular_separation`, `mean_obliquity`, `nutation`, `ecliptic_to_equatorial`, `equatorial_to_ecliptic`, `equatorial_to_horizontal`, `horizontal_to_equatorial`, `parallactic_angle`. Done in part 2: `greenwich_mean_sidereal_time`, `greenwich_apparent_sidereal_time`, `precess_equatorial`, `equatorial_to_galactic`, `galactic_to_equatorial`, `phase_angle`, `bright_limb_angle`, `next_apsis_kepler`. Every function of the C header has a Go form; none is left out for a reason. `next_apsis_kepler` has the seam of the Rust core: the time is unavailable where it jumps by one period within 2 standard deviations of the apsis. The seams and limits are those of the C functions: all of the part 1 functions are smooth; the azimuth and the hour angle have no slope at the zenith (output unavailable).

Part 3: the test `tests/go_uncertainty_coverage.rs` runs in the gate. It reads the C header and `go/` and fails when a function with a `_u` or `_propagate` form has no exported `U` and `Propagate` form in `go/`, unless the function is in the short reasoned list of the test (empty today). `docs/pages/go-uncertainty.md` is made by `tools/gen_go_uncertainty_docs.py`.

## C#

The C# package has a `Measured` overload and a method with the ending `Propagate` for every function that has a C `_propagate` form. The seams and limits are those of the C functions.
