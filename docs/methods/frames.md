# Methods: frames (src/frames.rs)

Each section says what the function calculates, the equations, the steps of the code, the range and
the source or derivation. Angles are radians. Errors are `Error::InvalidInput` with the input name;
the exact order is in the `# Errors` part of the rustdoc of each function. A section that starts
with `Derivation:` or `Definition:` is complete by itself; the others rest on a work that no one has
read yet (see `docs/missing-citations.txt`).

## mean_obliquity

Calculates the mean tilt of the ecliptic against the equator at a TT Julian day, in radians.

Equation, with `T = (jd_tt - 2451545) / 36525` (Julian centuries of TT from J2000.0), in arcseconds:
`84381.448 - 46.8150 T - 0.00059 T^2 + 0.001813 T^3`. The code evaluates this polynomial and
converts it to radians. Valid range: the finite Julian days that the shared input check accepts
(`jd_tt` within 365250 days of J2000.0). Source: the IAU 1980 polynomial of Lieske et al. (1977), as
the spec names it; the coefficients were written in the seed session and the work was not read.
The coefficients are fitted and cannot be derived here.

## nutation

Calculates the nutation in longitude and in obliquity at a TT Julian day, in radians.

Steps of the code: `T` as above; `Omega = 125.04452 - 1934.136261 T + 0.0020708 T^2 + T^3 / 450000`,
`L = 280.4665 + 36000.7698 T`, `L' = 218.3165 + 481267.8813 T` (degrees); then
`dpsi = -17.20 sin(Omega) - 1.32 sin(2L) - 0.23 sin(2L') + 0.21 sin(2 Omega)` and
`deps = 9.20 cos(Omega) + 0.57 cos(2L) + 0.10 cos(2L') - 0.09 cos(2 Omega)` (arcseconds), converted to
radians. The series is a truncation: about 0.5 arcsecond in longitude and 0.1 arcsecond in obliquity.
Source: the practical-astronomy textbook series named in the spec (Meeus); not read.

## ecliptic_to_equatorial

Calculates the right ascension and the declination of a direction given by ecliptic longitude `l` and
latitude `b`, for the obliquity `e`.

Derivation: start from the unit vector of the direction in the ecliptic frame,
`v = (cos b cos l, cos b sin l, sin b)`. The equatorial frame has the same x axis (the equinox
direction) and its z axis (the celestial pole) is the ecliptic pole tilted by the angle `e` about
x. A change of frame by a rotation about x gives `x' = x`, `y' = y cos e - z sin e`,
`z' = y sin e + z cos e`. With the components of `v` this is
`y' = cos b sin l cos e - sin b sin e` and `z' = sin b cos e + cos b sin e sin l`, which are the
`y` and `z` of the code. A direction in the equatorial frame has `x' = cos d cos a`,
`y' = cos d sin a`, `z' = sin d`, so `a = atan2(y', x')` reduced to `[0, 2 pi)` and
`d = atan2(z', hypot(x', y'))`. Range: finite angles, `|b| <= pi/2`.

## equatorial_to_ecliptic

Calculates the ecliptic longitude and latitude of a direction given by right ascension and declination.

Derivation: the inverse of the rotation of `ecliptic_to_equatorial` is the rotation about x by `-e`:
for `v' = (cos d cos a, cos d sin a, sin d)` the ecliptic vector is `x = x'`,
`y = y' cos e + z' sin e`, `z = -y' sin e + z' cos e`. Then longitude `= atan2(y, x)` in
`[0, 2 pi)` and latitude `= atan2(z, hypot(x, y))`. Range: right ascension finite; declination and
obliquity finite and in `[-pi/2, pi/2]`.

## equatorial_to_horizontal

Calculates the azimuth (from the north towards the east) and the altitude of a direction, from the
local hour angle `H` (positive to the west), the declination `d` and the geodetic latitude `p`.

Derivation: in the hour-angle frame the direction is `(cos d cos H, cos d sin H, sin d)`, with the
axes towards the meeting point of the meridian and the equator, towards the west and towards the
north celestial pole. The local frame turns about the west axis by `pi/2 - p`, so that the pole is
at the altitude `p`. The components along north, east and up are
`north = sin d cos p - cos d sin p cos H`, `east = -cos d sin H` (the west axis reversed) and
`up = sin p sin d + cos p cos d cos H`; these are `x`, `y`, `z` of the code. Then
`azimuth = atan2(east, north)` in `[0, 2 pi)` and `altitude = atan2(up, hypot(north, east))`. At the
zenith the azimuth has no meaning and the code gives the `atan2` of the rounded parts.

## horizontal_to_equatorial

Calculates the local hour angle and the declination from an azimuth (north through east) and an altitude.

Derivation: the local vector is `north = cos(alt) cos(az)`, `east = cos(alt) sin(az)`,
`up = sin(alt)`. The rotation of `equatorial_to_horizontal` is inverted (turn about the west axis by
`-(pi/2 - p)`). With `u = cos d cos H`, `w = cos d sin H` (west) and `s = sin d`, the forward
rotation is `north = s cos p - u sin p` and `up = s sin p + u cos p`, so the inverse is
`s = north cos p + up sin p` and `u = up cos p - north sin p`, and `w = -east`. Then
`hour angle = atan2(-east, u)` reduced to `[0, 2 pi)` and `declination = atan2(s, hypot(east, u))`.
Range: azimuth finite; altitude and latitude finite and in `[-pi/2, pi/2]`.

## parallactic_angle

Calculates the parallactic angle `q` (the angle at the body between the direction to the celestial
pole and the direction to the zenith) from the hour angle `H`, the declination `d` and the latitude `p`.

Steps of the code: `q = atan2(sin H cos p, sin p cos d - cos p sin d cos H)`. This form has no
tangent of the latitude and stays defined at the pole. Range: hour angle finite; declination and
latitude finite and in `[-pi/2, pi/2]`. Source: the textbook spherical-astronomy formula (Meeus,
named in the spec); not read, so no derivation is claimed here.

## greenwich_mean_sidereal_time

Calculates the Greenwich mean sidereal time at a UT1 Julian day, radians in `[0, 2 pi)`.

Equation, with `d = jd_ut1 - 2451545` and `T = d / 36525`, in degrees:
`280.46061837 + 360.98564736629 d + 0.000387933 T^2 - T^3 / 38710000`. Steps of the code: `360 d` is
split into `360 floor(d)` (a whole number of turns, dropped) and `360 (d - floor(d))`, so the sum
stays small; the result is reduced to one turn and converted to radians. Source: the IAU 1982
expression (Aoki et al. 1982) as the spec names it; not read. The coefficients are fitted.

## greenwich_apparent_sidereal_time

Calculates the Greenwich apparent sidereal time, radians in `[0, 2 pi)`.

Equation: `GMST(jd_ut1) + dpsi cos(eps0 + deps)`, where `dpsi` and `deps` come from `nutation(jd_tt)`
and `eps0` from `mean_obliquity(jd_tt)`. The second term is the equation of the equinoxes. Source:
the textbook relation (Meeus, named in the spec); not read.

## angular_separation

Calculates the angle between two directions given by longitudes `a1`, `a2` and latitudes `d1`, `d2`,
radians in `[0, pi]`.

Derivation: the unit vectors are `u = (cos d1 cos a1, cos d1 sin a1, sin d1)` and the same for `v`.
The angle `theta` between them has `cos theta = u.v` and `sin theta = |u x v|`, so
`theta = atan2(|u x v|, u.v)`. Turn both vectors about z by `-a1`, so that `u = (cos d1, 0, sin d1)`
and `v = (cos d2 cos D, cos d2 sin D, sin d2)` with `D = a2 - a1`. Then
`u.v = sin d1 sin d2 + cos d1 cos d2 cos D`. The part of `v` that is perpendicular to `u` has the
components `cos d2 sin D` (along y) and `cos d1 sin d2 - sin d1 cos d2 cos D` (along the unit
vector `(-sin d1, 0, cos d1)`), and its length is `|u x v|`. This gives the `atan2(hypot(...), ...)`
form of the code, which keeps its accuracy for small angles and for angles near `pi`.

## precess_equatorial

Calculates the equatorial direction at the epoch `jd_tt_to` of a direction given at the epoch `jd_tt_from`.

Equations (arcseconds; `T` the centuries of TT from J2000.0 to the start epoch, `t` the centuries
from the start to the end epoch):
`zeta = (2306.2181 + 1.39656 T - 0.000139 T^2) t + (0.30188 - 0.000344 T) t^2 + 0.017998 t^3`,
`z = (2306.2181 + 1.39656 T - 0.000139 T^2) t + (1.09468 + 0.000066 T) t^2 + 0.018203 t^3`,
`theta = (2004.3109 - 0.85330 T - 0.000217 T^2) t - (0.42665 + 0.000217 T) t^2 - 0.041833 t^3`.
The unit vector is rotated by `R3(-z) R2(theta) R3(-zeta)`; the declination is
`atan2(z, hypot(x, y))`. Source: the IAU 1976 angles (Lieske et al. 1977), as the spec names it; not
read. The coefficients are fitted.

## equatorial_to_galactic

Calculates the galactic longitude and latitude of a J2000.0 equatorial direction.

Constants (IAU 1958 system as the spec states it): the north galactic pole at right ascension
192.85948 degrees and declination 27.12825 degrees; the north celestial pole at galactic longitude
122.93192 degrees. With `ap`, `dp` the pole and `da = a - ap`:
`sin b = sin d sin dp + cos d cos dp cos da` and
`l = 122.93192 deg - atan2(cos d sin da, sin d cos dp - cos d sin dp cos da)`, done on unit vectors
as a rotation, with `b = atan2(z, hypot(x, y))`. Source: the system definition; not read.

## galactic_to_equatorial

Calculates the J2000.0 equatorial direction of a galactic direction: the inverse rotation of
`equatorial_to_galactic` with the same constants. Range: longitude finite, latitude finite and in
`[-pi/2, pi/2]`. Source: the system definition; not read.
