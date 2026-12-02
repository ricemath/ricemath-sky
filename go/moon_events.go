package sky

import "math"

func moonBody(jdTt float64) (BodyState, error) {
	m, err := NewMoonPosition(jdTt)
	if err != nil {
		return BodyState{}, err
	}
	return BodyState{m.RightAscension, m.Declination, float64(0.7275*m.Parallax) - float64(0.5667*(math.Pi/180.0))}, nil
}

// MoonRiseSet finds the first moonrise, upper transit and moonset in the UT1 day from
// jdUt1Start, as UT1 Julian days; nil means the event does not happen. It calls
// RiseTransitSet with the apparent Moon and standard altitude 0.7275 parallax - 0.5667 degree.
// deltaT is TT-UT1 seconds; latitude and longitude (east positive) are radians.
// InvalidInputError, in order: jd_ut1_start, delta_t, latitude, longitude; NoValueError
// for an invalid Moon state; errors of NewMoonPosition propagate.
func MoonRiseSet(jdUt1Start float64, deltaT float64, latitude float64, longitude float64) (DayEvents, error) {
	return RiseTransitSet(jdUt1Start, deltaT, latitude, longitude, moonBody)
}
