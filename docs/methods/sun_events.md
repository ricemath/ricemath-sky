# Methods: sun_events (src/sun_events.rs)

## sun_rise_set

Calculates sunrise, upper transit and sunset in the UT1 day that starts at `jd_ut1_start`. Steps:
`riseset::rise_transit_set` is called with the apparent Sun, `(right ascension, declination) =
sun_position(t + delta_t / 86400)`, and the standard altitude `-50` arcminutes. `rise` is the sunrise,
`transit` the solar noon and `set` the sunset; a polar day or night leaves the missing event `None`. The day
is 25 hourly samples and each bracket is halved to `2^-30` day; the result is the middle of the last
bracket. Range: `jd_ut1_start` within 365250 days of J2000.0, `delta_t` at most `1e6` s in magnitude,
latitude in `[-pi/2, pi/2]`. Source: the sunrise convention (-50 arcminutes) of the textbook named in the
spec (Meeus); not read.

## twilight

Calculates dawn, solar noon and dusk of one twilight. Steps: as `sun_rise_set`, with the standard altitude
of the depression of `Twilight`, `-6` (civil), `-12` (nautical) or `-18` (astronomical) degrees times
`pi / 180`. `rise` is the dawn, `set` the dusk. When the Sun stays above or below that depression the
missing event is `None`. Range as for `sun_rise_set`. No source is named by the spec for the depressions.

## next_solar_longitude

Calculates the first TT Julian day after `jd_tt` at which the apparent longitude of the Sun equals a
longitude, and returns it. Steps: daily samples (at most 370) of the wrapped residual of the apparent
longitude bracket the crossing; bisection stops at `2^-30` day. The longitude is reduced to `[0, 2 pi)`.
No source is named by the spec.

## equinox_solstice

Calculates the seasonal TT event of a year: `k = 0..=3` for March, June, September and December. Steps:
the search of `next_solar_longitude` from day 1 of month `3 + 3 k` for the apparent longitude `k pi / 2`.
No source is named by the spec.
