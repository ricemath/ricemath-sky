# Methods: moon (src/moon.rs)

Angles are radians; distances are kilometres. The `_u` and `_propagate` forms are in the register as
`same-as` of the plain function. Errors are in the `# Errors` part of each rustdoc.

## moon_position

Calculates the geocentric position of the Moon at a TT Julian day: mean and apparent ecliptic
longitude, latitude, distance, parallax, and the apparent right ascension and declination.

Steps of the code: `T = (jd_tt - 2451545) / 36525`. The arguments `L'`, `D`, `M`, `M'`, `F` (polynomials
in `T`, degrees) and the three additive arguments `A1`, `A2`, `A3` are each reduced with `fmod(x, 360)`
before a term is formed. The code sums the truncated longitude and distance series (60 terms) and
latitude series (60 terms) of `src/moon.rs`, each term a coefficient times a sine or cosine of a
multiple of the arguments, plus the additive terms of `A1`, `A2`, `A3`, to get `Sl`, `Sb`, `Sr`. Then
`longitude = fmod(L', 360) + Sl / 1e6`, `latitude = Sb / 1e6`, `distance = 385000.56 + Sr / 1000`,
`parallax = asin(6378.14 / distance)`, `apparent longitude = longitude + nutation in longitude`. Both
longitudes are reduced to `[0, 2 pi)`. The apparent right ascension and declination come from the
ecliptic-to-equatorial rotation of the apparent longitude and the latitude at the obliquity
`mean obliquity + nutation in obliquity`. Range: `jd_tt` finite and at most 365250 days from J2000.0,
else `InvalidInput("jd_tt")`. Source: the truncated lunar series of the textbook named in the spec
(Meeus); not read. The coefficients are fitted and cannot be derived.

## moon_topocentric

Calculates the apparent topocentric right ascension and declination of the Moon for an observer
(latitude, longitude, height). Steps: the Moon of `moon_position`, the sidereal time of the observer,
and the parallax correction `topocentric_equatorial` with the observer of `geocentric_observer` at the
geocentric distance of the Moon. Range and errors: see the rustdoc. No source is named by the spec for
this composition.

## moon_horizontal

Calculates the topocentric azimuth (north through east) and altitude of the Moon: the result of
`moon_topocentric` turned to the horizontal frame with `equatorial_to_horizontal` at the local hour
angle. Range and errors: see the rustdoc. No source is named by the spec for this composition.
