# Methods: riseset (src/riseset.rs)

## rise_transit_set

Finds the first rise, upper transit and set of any body in the UT1 day that starts at `jd_ut1_start`,
for a place, a `delta_t` (TT - UT1, seconds) and a standard altitude. The body is a function that gives a
`BodyState` (right ascension, declination) for a TT Julian day.

Steps of the code: it samples `t_i = jd_ut1_start + i / 24` for `i = 0 ..= 24`. At each UT1 time `t` the
body function is called with `t + delta_t / 86400` (TT). The hour angle is
`H = longitude + gast(t, t + delta_t / 86400) - right_ascension`, reduced to `(-pi, pi]`, where `gast` is
the Greenwich apparent sidereal time. `g` is the altitude of that hour angle minus the standard altitude.
The first sample pair with `g(t_i) < 0 <= g(t_i+1)` is the rise, the first with `g(t_i) >= 0 > g(t_i+1)`
is the set, and the first sample pair where `H` crosses from negative to non-negative (with the
jump rule of the rustdoc, so that a wrap of the hour angle is not taken for a transit) is the upper
transit. Each bracket is halved until it is shorter than `2^-30` day and the middle of the last bracket is
the result. An event that does not happen in the day is `None`. Range and errors: see the rustdoc. No
source is named by the spec for this search.
