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

## Not done yet

`planet_events::next_apsis_kepler`, `moon_position`, `moon_topocentric` and `moon_horizontal` have
no `_u` form yet (a later row).
