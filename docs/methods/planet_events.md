# Methods: planet_events (src/planet_events.rs)

## next_apsis_kepler

Calculates the first apsis at or after `jd_tt` of a two-body (Kepler) orbit. Steps: the mean anomaly is
`M0 + n (t - t0)`; the perihelion is where it is 0 (mod `2 pi`) and the aphelion where it is `pi`; the
distance is `a (1 - e)` or `a (1 + e)`. No source is named by the spec.

## next_apsis_search

Calculates the first apsis at or after `jd_tt` as an extremum of a heliocentric distance function
`distance_au(t)`. Steps: sample every `step_days` until three samples bracket an extremum, then refine
with a golden-section search. No source is named by the spec.

## planet_transit_search

Calculates the geocentric transit of a planet across the Sun in a time window. Steps: `sun` and `planet`
give the geocentric places at a TT Julian day in the same frame; the window is sampled 400 times; the least
separation is refined by golden-section search; the contacts are found by bisection where the separation
equals the sum (exterior) or the difference (interior) of the semi-diameters `asin(radius / distance)`.
No source is named by the spec.

## OrbitU::new_u

Definition: the function builds the five measured elements of an orbit (epoch, mean anomaly, mean motion, semi-major axis, eccentricity) from a plain `Orbit` and one standard deviation for each field, in that order. For each field it calls `Measured::new(value, std_dev)`, so the value is copied with no change and the first negative, infinite or NaN standard deviation gives an `UncertainError` (the function returns at that field). The value is not range checked here.
