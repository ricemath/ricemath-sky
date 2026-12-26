# Methods: parallax (src/parallax.rs)

## geocentric_observer

Calculates the place of an observer as seen from the centre of the Earth, in equatorial radii:
`rho_sin` and `rho_cos`.

Equations: with the flattening `f` and the equatorial radius `a` of `src/constants.rs`,
`u = atan2((1 - f) sin(latitude), cos(latitude))`, `h = height_m / (1000 a)`,
`rho_sin = (1 - f) sin(u) + h sin(latitude)`, `rho_cos = cos(u) + h cos(latitude)`. `latitude` is
geodetic, finite and in `[-pi/2, pi/2]`; `height_m` is finite and in `[-10000, 100000]`. Source: the
textbook formulas for the Earth ellipsoid (Meeus, named in the spec); not read, so no derivation is claimed.

## topocentric_equatorial

Calculates the topocentric right ascension and declination of a body at a known geocentric distance.

Steps of the code: `s = a / distance_km`, `H = local_sidereal_time - right_ascension`; the body
vector (unit vector of the direction in the hour-angle frame) minus the observer vector
`s (rho_cos, 0, rho_sin)` of `geocentric_observer` gives the topocentric vector, from which the
new hour angle and the declination come with `atan2`; the right ascension is the local sidereal time
minus the new hour angle. Range and errors: see the rustdoc. Source: the textbook parallax method
(Meeus, named in the spec); not read.
