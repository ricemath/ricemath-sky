package sky

import "math"

func checkZeroPi(name string, v float64) error {
	return inputCheck(name, v >= 0 && v <= math.Pi, "must be finite and in [0, pi]")
}

func checkPositiveDistance(name string, v float64) error {
	return inputCheck(name, v > 0 && !math.IsInf(v, 0), "must be finite and greater than 0")
}

// PhaseAngle returns atan2(R sin(psi), Delta - R cos(psi)) in radians in [0, pi].
// InvalidInputError checks, in order: elongation (finite radians in [0, pi]),
// sun_distance_km and moon_distance_km (finite, strictly positive kilometres).
func PhaseAngle(elongation float64, sunDistanceKm float64, moonDistanceKm float64) (float64, error) {
	if err := firstError(checkZeroPi("elongation", elongation), checkPositiveDistance("sun_distance_km", sunDistanceKm), checkPositiveDistance("moon_distance_km", moonDistanceKm)); err != nil {
		return 0, err
	}
	s, c := math.Sin(elongation), math.Cos(elongation)
	return math.Atan2(sunDistanceKm*s, moonDistanceKm-float64(sunDistanceKm*c)), nil
}

// IlluminatedFraction returns cos(phaseAngle/2)^2, a dimensionless disc fraction.
// InvalidInputError names phase_angle when it is not finite radians in [0, pi].
func IlluminatedFraction(phaseAngle float64) (float64, error) {
	if err := checkZeroPi("phase_angle", phaseAngle); err != nil {
		return 0, err
	}
	half := math.Cos(phaseAngle / 2)
	return half * half, nil
}

// BrightLimbAngle returns atan2(cos(d0) sin(a0-a), sin(d0) cos(d) - cos(d0) sin(d) cos(a0-a)),
// wrapped to [0, 2 pi) radians, measured north through east.
// InvalidInputError checks, in order: sun_right_ascension (finite radians),
// sun_declination (finite radians in [-pi/2, pi/2]), moon_right_ascension
// (finite radians), moon_declination (finite radians in [-pi/2, pi/2]).
func BrightLimbAngle(sunRightAscension float64, sunDeclination float64, moonRightAscension float64, moonDeclination float64) (float64, error) {
	if err := firstError(checkFinite("sun_right_ascension", sunRightAscension), checkLatitude("sun_declination", sunDeclination), checkFinite("moon_right_ascension", moonRightAscension), checkLatitude("moon_declination", moonDeclination)); err != nil {
		return 0, err
	}
	da := sunRightAscension - moonRightAscension
	s0, c0 := math.Sin(sunDeclination), math.Cos(sunDeclination)
	s, c := math.Sin(moonDeclination), math.Cos(moonDeclination)
	sa, ca := math.Sin(da), math.Cos(da)
	return wrapTau(math.Atan2(c0*sa, float64(s0*c)-float64(c0*s*ca))), nil
}
