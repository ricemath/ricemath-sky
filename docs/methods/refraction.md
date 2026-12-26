# Methods: refraction (src/refraction.rs)

Both functions take an altitude in radians (finite, in `[-2 degrees, pi/2]`), a pressure in hPa (finite,
at least 0) and a temperature in Celsius (finite, above -273). Errors: `InvalidInput` with the name.

## refraction_from_apparent

Calculates the atmospheric refraction, radians, for an apparent altitude. Steps: `h` is the altitude in
degrees (`altitude.to_degrees()`); `k = (pressure_hpa / 1010) (283 / (273 + temperature_c))`;
`R = max(0, 1 / tan(h + 7.31 / (h + 4.4))) k` arcminutes, where the argument of the tangent is that degree
sum turned to radians with `to_radians` (not `deg_to_rad`, which removes whole turns); the result is
`R / 60` degrees, in radians. The true altitude is the apparent altitude minus this result. Source:
Bennett (1982), the cotangent form with the constants 7.31 and 4.4, as the spec names it; the work was
not read. The constants are fitted.

## refraction_from_true

Calculates the atmospheric refraction, radians, for a true (airless) altitude. Steps as above with
`R = max(0, 1.02 / tan(h + 10.3 / (h + 5.11))) k` arcminutes. The apparent altitude is the true altitude
plus this result. Source: Saemundsson (1986), as the spec names it; the work was not read. The
constants 1.02, 10.3 and 5.11 are fitted.
