# Methods: sun (src/sun.rs)

Angles are radians in the results; the series below are in degrees. The `_u` and `_propagate` forms
are `same-as` entries of `sun_position`.

## sun_position

Calculates the geocentric position of the Sun at a TT Julian day: true and apparent longitude, distance in
astronomical units, and the apparent right ascension and declination.

Equations, with `T = (jd_tt - 2451545) / 36525`, in degrees:
`L0 = 280.46646 + 36000.76983 T + 0.0003032 T^2`; `M = 357.52911 + 35999.05029 T - 0.0001537 T^2`;
`e = 0.016708634 - 0.000042037 T - 0.0000001267 T^2`;
`C = (1.914602 - 0.004817 T - 0.000014 T^2) sin M + (0.019993 - 0.000101 T) sin 2M + 0.000289 sin 3M`;
true longitude `= fmod(L0, 360) + C`; `v = M + C`; distance `= 1.000001018 (1 - e^2) / (1 + e cos v)`;
`Omega = 125.04 - 1934.136 T`; apparent longitude `= true longitude - 0.00569 - 0.00478 sin Omega`;
obliquity `= mean obliquity + 0.00256 cos Omega` (degrees). The apparent longitude and the obliquity give
the right ascension and the declination by the ecliptic-to-equatorial rotation. Range: `jd_tt` finite
and within 365250 days of J2000.0. Source: the short solar series of the textbook named in the spec
(Meeus); not read. The coefficients are fitted.

## equation_of_time

Calculates the equation of time (apparent minus mean solar time), radians in `(-pi, pi]`. Equation:
`L0 - 0.0057183 degrees - alpha + delta_psi cos(epsilon)`, with `L0` the mean longitude polynomial of
`sun_position`, `alpha` the right ascension, `delta_psi` the nutation in longitude and `epsilon` the true
obliquity. The result is reduced to `(-pi, pi]`. Source: the textbook relation (Meeus, named in the
spec); not read.

## sun_hour_angle

Calculates the local apparent hour angle of the Sun, westward in `[0, 2 pi)` radians, from `jd_ut1`,
`delta_t` and the east longitude: the Greenwich apparent sidereal time plus the longitude minus the
apparent right ascension of `sun_position` at `jd_ut1 + delta_t / 86400`. Range and errors: see the
rustdoc. No source is named by the spec for this composition.

## sun_horizontal

Calculates the geocentric azimuth (north through east) and altitude of the Sun: the apparent place of
`sun_position`, turned with `equatorial_to_horizontal` at the hour angle of `sun_hour_angle`. Range and
errors: see the rustdoc. No source is named by the spec for this composition.
