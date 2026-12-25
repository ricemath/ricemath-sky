# Methods: constellations (src/constellations.rs)

No boundary table is in the repository; the caller gives the rows.

## constellation_at_b1875

Gives the label of the first row of a boundary table that holds a direction given in the B1875.0 frame,
or `None` when no row holds it. Steps: the right ascension is reduced to `[0, 2 pi)`; the rows are
checked to be in their ranges and ordered by non-increasing `dec_low`; the first row whose
declination, right ascension range and `dec_low` hold the direction is returned. No precession is
applied. Errors: see the rustdoc `# Errors`. Source: the first-row rule of Roman (1987) as the spec
names it (method only); not read.

## constellation_at

Gives the label for a direction in the mean equatorial frame of the epoch `jd_tt`: the direction is
precessed to B1875.0 with `precess_equatorial` (the IAU 1976 angles of that function) and looked up as in
`constellation_at_b1875`. `jd_tt` is within 365250 days of J2000.0. Proper motion, nutation and
aberration are not applied. Source: Roman (1987) for the lookup and Lieske et al. (1977) for the
precession; neither was read.
