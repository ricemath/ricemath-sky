# Methods: illumination (src/illumination.rs)

Angles are radians. Errors are `Error::InvalidInput` with the input name (order in the rustdoc).

## phase_angle

Calculates the phase angle `i` of the Moon (the angle Sun-Moon-Earth at the Moon), radians in `[0, pi]`,
from the elongation `psi` (the angle at the Earth between the Sun and the Moon), the distance `R` of
the Sun and the distance `Delta` of the Moon (both in kilometres).

Derivation: put the Earth at the origin, the Moon at `(Delta, 0)` and the Sun at
`(R cos psi, R sin psi)`. The vector from the Moon to the Earth is `(-Delta, 0)`, the vector from the
Moon to the Sun is `(R cos psi - Delta, R sin psi)`. The angle between the direction `(-1, 0)` and the
second vector has `tan i = R sin psi / (Delta - R cos psi)`, and the `atan2` of the two parts puts it in
`[0, pi]` because `R sin psi >= 0`. So `i = atan2(R sin psi, Delta - R cos psi)`. Check: elongation 0 with
the Moon nearer than the Sun gives `pi` (new Moon); elongation `pi` gives a value near 0 (full Moon).

For comparable distances near conjunction the denominator is evaluated as
`(Delta - R) + 2 R sin(psi/2)^2`, by `1 - cos psi = 2 sin(psi/2)^2`.
This avoids losing the denominator when `cos psi` rounds to one. For equal distances
the triangle is isosceles, giving `i = (pi - psi)/2` for positive elongation.
Extreme distances are divided by their maximum before evaluation, using the scale
invariance of `atan2`; ordinary distances need no rescaling. These rearrangements
are derived here from the stated model and introduce no external source.
The 80-digit direct triangle oracle in `tools/sverif/conjunction_points.py` checks
nearby unequal distances and scale extremes at the existing `1e-14` rad bound.

## illuminated_fraction

Calculates the lit fraction `k` of the disc, from 0 to 1, from the phase angle `i`.

Derivation: seen from the Earth, the lit half of the Moon is bounded by the limb and by the terminator.
The terminator is a great circle that projects to a half ellipse with the same long axis as the disc
and the short half axis `r |cos i|`. The lit area is the half disc `pi r^2 / 2` plus (for `i < pi/2`) or
minus (for `i > pi/2`) the half ellipse `pi r^2 |cos i| / 2`, so `k = (1 + cos i) / 2`. The identity
`1 + cos i = 2 cos^2(i / 2)` gives `k = cos(i / 2)^2`, which is the form of the code: it keeps the
relative accuracy near `i = pi`, where `(1 + cos i) / 2` loses digits. Range: `i` finite and in `[0, pi]`.

## bright_limb_angle

Calculates the position angle `chi` of the bright limb of the Moon, radians in `[0, 2 pi)`, from the north
towards the east, from the equatorial place `(a0, d0)` of the Sun and `(a, d)` of the Moon.

Steps of the code: `chi = atan2(cos d0 sin(a0 - a), sin d0 cos d - cos d0 sin d cos(a0 - a))`, reduced to
`[0, 2 pi)`. Source: the textbook formula (Meeus, named in the spec); not read, so no derivation is claimed.

The distance difference is formed before common scaling. Subtracting separately
rounded normalized distances can discard the difference of adjacent input values.
For nearby positive distances this subtraction is exact by binary floating-point
cancellation, and scaling the difference preserves its information.
