# Methods: phases (src/phases.rs)

The `_u` and `_propagate` forms are `same-as` entries of the plain functions. `jd_tt` is a finite TT
Julian day within 365250 days of J2000.0; the search must stay in that range. Errors: see the rustdoc.

## moon_illumination

Calculates the lunar elongation `psi`, the phase angle `i` and the illuminated fraction at `jd_tt`.
Steps: the elongation is the angular separation of the apparent ecliptic positions of the Sun and the
Moon; `i = atan2(R sin psi, Delta - R cos psi)` and `k = cos(i / 2)^2` with the distances in kilometres
(the same relations as `phase_angle` and `illuminated_fraction`). Source: none named beyond the textbook
relations (Meeus, see-also); not read.

## next_moon_quarter

Finds the next new Moon, first quarter, full Moon or last quarter after `jd_tt`. Steps: count the
thresholds `pi/2`, `pi`, `3 pi/2` in the apparent longitude difference Moon minus Sun to select the next
multiple of `pi/2`; bracket the wrapped residual in at most ten one-day steps; bisect while the bracket
exceeds `2^-30` day; return the midpoint. Source: the elongation method of the textbook (Meeus,
see-also); not read.

## next_moon_apsis

Finds the next lunar perigee or apogee after `jd_tt`. Steps: scan `d(t + 2^-7) - d(t - 2^-7)` of the
Moon distance in 80 quarter-day steps for a sign change; bisect to `2^-30` day. No source is named.

## next_moon_node

Finds the next ascending or descending lunar node after `jd_tt`. Steps: scan the ecliptic latitude of the
Moon in 16 one-day steps for a sign change; bisect to `2^-30` day. No source is named.

## lunar_shadow_radii

Calculates the angular umbral and penumbral radii of the Earth's shadow at the lunar distance, radians.
Equation: `1.02 (p_m + p_s -/+ s_s)` with `p_m` the lunar parallax, `p_s` the solar parallax and `s_s` the
solar semidiameter `959.63 / r_au` arcseconds (`r_au` the Sun distance in astronomical units). The 1.02
enlargement is the stated Chauvenet model; no source text was read.

## next_lunar_eclipse

Finds the next lunar eclipse among at most eight subsequent full Moons. Steps: minimise the antisolar
separation within full Moon +/- 0.25 day by bisecting `sep(t + 2^-7) - sep(t - 2^-7)` to `2^-30` day;
compare with the shadow radii of `lunar_shadow_radii`; the magnitudes use the lunar disk diameter. No
source is named.

## next_solar_eclipse

Finds the next solar eclipse among at most eight subsequent new Moons. Steps: geocentric Sun and Moon
vectors, a spherical Earth of the equatorial radius of `src/constants.rs`, the Sun radius 695700 km and the
Moon radius 1737.4 km. The axis distance is minimised within new Moon +/- 0.25 day by bisecting
`f(t + 2^-7) - f(t - 2^-7)` to `2^-30` day. An eclipse needs the axis distance times the Earth radius
below the Earth radius plus the penumbral radius at the plane through the geocentre. No source is named.

## local_solar_eclipse

Calculates the contact times and the magnitude of a solar eclipse for one observer. Steps: the Sun and the
Moon of `sun_position` and `moon_position` are moved to the observer on the Earth ellipsoid (parallax of
both bodies). The maximum is the least separation of the disk centres within `jd_tt` +/- 0.25 day. The
contacts are the times where the separation equals the sum (first and fourth) or the difference (second and
third) of the semidiameters, with the Sun radius 695700 km and the Moon radius 1737.4 km. The Moon limb is
a circle. No source is named.

## local_solar_eclipse_u

Uses the plain local eclipse model for central values and checked central differences for
independent measured inputs. The variance is the sum of squared slope times input standard
deviation. Both sides and two step widths must agree; a domain edge uses a checked one-sided
slope. Eclipse class and contact presence must match the central result at each sample.
Absent inner contacts remain absent. Exact inputs are not varied.

Precision: first-order input propagation; the model's truncation error is not included.
Unstable slopes return `Unavailable`. A two-standard-deviation sample outside the domain or
central eclipse class raises a `NearLimit` warning. Central values retain the plain result bits.

Derivation: let `f_j(x)` be one real output of the existing local eclipse model, with
`x = (jd_tt, delta_t, latitude, longitude, height_m)` and independent zero-mean input
errors `epsilon_i` with variances `u_i^2`. At a differentiable point, the linear term is
`delta f_j = sum_i (partial_i f_j) epsilon_i`. Taking its squared expectation removes
cross terms by independence, giving `var(f_j) = sum_i (partial_i f_j * u_i)^2`.
The implementation accumulates the square root by `hypot` to avoid intermediate overflow.
The plain model is a stated starting function, not a derivation of its astronomy coefficients.

For a smooth scalar output `g`, Taylor expansion gives the symmetric quotient
`D(h) = (g(x+h)-g(x-h))/(2h) = g'(x) + h^2 g'''(x)/6 + O(h^4)`.
Thus `(4 D(h/2)-D(h))/3` cancels the quadratic term. The two second-order one-sided
quotients check that both sides approach the same slope. At a domain endpoint the analogous
one-sided extrapolation uses `h`, `h/2` and `h/4`. Numerical agreement checks are conservative
heuristics, not a proof of differentiability. Exact inputs contribute zero variance.
