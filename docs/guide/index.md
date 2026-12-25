# Find an astronomy calculation guide

Find Rust examples for Gregorian dates, Julian days, UT1 and TT, celestial coordinates, Sun and Moon positions, sunrise, sunset and lunar phases, with angles in radians and times in Julian days.

## Choose what to compute

These task groups follow [README.md](../../README.md). Each page gives a runnable example, input units and ranges, errors, validation limits and pitfalls.

- [Convert Gregorian dates, Julian days, UT1 and TT](gregorian-date-julian-day-and-time-scales.md): Convert calendar dates and time scales with the Espenak–Meeus delta-T rule.
- [Convert celestial coordinates and compute sidereal time](celestial-coordinates-and-sidereal-time.md): Rotate ecliptic, equatorial and horizontal directions with IAU 1980 obliquity and IAU 1982 sidereal time.
- [Compute Sun and Moon positions](sun-and-moon-positions.md): Find geocentric coordinates in radians and distances in au or kilometres.
- [Correct topocentric parallax and atmospheric refraction](topocentric-parallax-and-atmospheric-refraction.md): Correct an observer's direction using parallax and the Bennett or Saemundsson refraction formulas.
- [Compute sunrise, sunset, twilight and moonrise](sunrise-sunset-twilight-and-moonrise.md): Find optional daily rise, upper transit and set times for the Sun, Moon or a custom body.
- [Compute lunar illumination and the next Moon phase](lunar-illumination-and-next-moon-phase.md): Find the lit fraction, bright-limb orientation and the time of the next principal phase.
- [Use numbers with an uncertainty](numbers-with-an-uncertainty.md): Give a measured value and a standard deviation, and get a result with a standard deviation. The plain calls do not change.

## Which function do I need?

| Question or search term | Function | Guide |
|---|---|---|
| Calendar date to JD, Julian date, Gregorian conversion, fractional day? | `julian_day`, `calendar_date` | [Dates and time scales](gregorian-date-julian-day-and-time-scales.md) |
| Delta T, TT − UT1, Terrestrial Time, Espenak–Meeus? | `delta_t`, `tt_from_ut1`, `ut1_from_tt` | [Dates and time scales](gregorian-date-julian-day-and-time-scales.md) |
| Ecliptic to RA/Dec, right ascension, declination, obliquity, nutation? | `ecliptic_to_equatorial`, `mean_obliquity`, `nutation` | [Celestial coordinates](celestial-coordinates-and-sidereal-time.md) |
| GMST, GAST, local sidereal time, IAU 1982, altitude and azimuth, angular distance? | `greenwich_mean_sidereal_time`, `greenwich_apparent_sidereal_time`, `equatorial_to_horizontal`, `angular_separation` | [Celestial coordinates](celestial-coordinates-and-sidereal-time.md) |
| Solar coordinates, lunar coordinates, geocentric position, lunar distance? | `sun_position`, `moon_position` | [Sun and Moon positions](sun-and-moon-positions.md) |
| Observer on an ellipsoid, topocentric RA/Dec, lunar parallax? | `geocentric_observer`, `topocentric_equatorial` | [Parallax and refraction](topocentric-parallax-and-atmospheric-refraction.md) |
| Airless to apparent altitude, atmospheric bending, Bennett, Saemundsson? | `refraction_from_true`, `refraction_from_apparent` | [Parallax and refraction](topocentric-parallax-and-atmospheric-refraction.md) |
| Sunrise, sunset, solar noon, civil/nautical/astronomical dawn and dusk? | `sun_rise_set`, `twilight` | [Daily events](sunrise-sunset-twilight-and-moonrise.md) |
| Moonrise, moonset, upper transit, custom body, polar day or night? | `moon_rise_set`, `rise_transit_set` | [Daily events](sunrise-sunset-twilight-and-moonrise.md) |
| Percent lit, lunar elongation, phase angle, bright-limb position angle? | `moon_illumination`, `phase_angle`, `illuminated_fraction`, `bright_limb_angle` | [Lunar illumination](lunar-illumination-and-next-moon-phase.md) |
| Next new Moon, first quarter, full Moon or last quarter? | `next_moon_quarter` | [Lunar phases](lunar-illumination-and-next-moon-phase.md) |

All README task groups have pages. For validation routes and model limits, see [PLAN.md](../../PLAN.md) and the [validation report](../validation-report.json).
