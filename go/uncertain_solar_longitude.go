package sky

import "math"

var solarLongitudeIn = []Input{sunJdIn[0], {"longitude", math.Inf(-1), math.Inf(1)}}

// solarLongitudeRun returns the crossing day with its propagated output. The root of L(t) minus
// the target has dt/d(longitude) = 1/L'(t); the start day only selects the crossing.
func solarLongitudeRun(m []Measured, corr [][]float64, strict bool) (Propagated, error) {
	x, u := []float64{m[0].Value, m[1].Value}, []float64{m[0].StdDev, m[1].StdDev}
	if err := CheckStd(u, solarLongitudeIn); err != nil {
		return Propagated{}, err
	}
	if corr != nil {
		if len(corr) != 2 {
			return Propagated{}, &BadCorrelationError{"is not square"}
		}
		if err := CheckCorr(corr); err != nil {
			return Propagated{}, err
		}
	}
	t, err := NextSolarLongitude(x[0], x[1])
	if err != nil {
		return Propagated{}, err
	}
	slope := sunPositionDual(dualVar(t, 0, 1))[1].g[0]
	g := []float64{math.NaN(), math.NaN()}
	if slope > 0 && !math.IsInf(slope, 0) {
		g = []float64{0, 1 / slope}
	}
	w, _ := NearLimitWarning(x, u, solarLongitudeIn)
	f := Output(t, g, u, corr, solarLongitudeIn, w, strict)
	if f.Err != nil {
		return Propagated{}, f.Err
	}
	// The next crossing is the one a year later when the start passes the crossing.
	d := []float64{g[0] - 1, g[1]}
	if s, err := Sigma(d, u, corr, solarLongitudeIn, false); err == nil && s > 0 && t-x[0] < 2*s {
		return Propagated{}, &UnavailableError{"the crossing is within 2 standard deviations of the start day"}
	}
	return f.Propagated, nil
}

// NextSolarLongitudeU is NextSolarLongitude with a Measured start day (TT days) and longitude
// (radians).
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func NextSolarLongitudeU(jdTt, longitude Measured) (Uncertain, error) {
	p, err := solarLongitudeRun([]Measured{jdTt, longitude}, nil, false)
	return p.Output, err
}

// NextSolarLongitudePropagate is the slice form with a correlation matrix and the gradient.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func NextSolarLongitudePropagate(x, u []float64, corr [][]float64) (Propagated, error) {
	m, err := measuredFrom(x, u, 2)
	if err != nil {
		return Propagated{}, err
	}
	return solarLongitudeRun(m, corr, true)
}
