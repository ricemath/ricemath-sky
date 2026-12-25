# Methods: moon_events (src/moon_events.rs)

## moon_rise_set

Calculates moonrise, upper transit and moonset in the UT1 day that starts at `jd_ut1_start`, at a place.

Steps of the code: `riseset::rise_transit_set` is called with the apparent Moon:
`moon = moon_position(t + delta_t / 86400)`, `(right ascension, declination)` of that position, and the
standard altitude `0.7275 parallax - 0.5667 pi / 180` (radians; `parallax` is the Moon's horizontal
parallax of `moon_position`, and 0.5667 degrees is the refraction at the horizon). `rise`, `transit`
and `set` are the first of each in the day, each a UT1 Julian day, or `None` when the event does not
happen. `set` can come before `rise` when the Moon is already up at the start of the day. The search
rules (hourly samples, bisection) are those of `rise_transit_set`. Range and errors: see the rustdoc.
Source: the practical-astronomy rise and set method of the textbook named in the spec (Meeus); not read.
