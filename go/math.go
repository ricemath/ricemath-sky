package sky

import "math"

func checkFinite(name string, v float64) error {
	if !math.IsNaN(v) && !math.IsInf(v, 0) {
		return nil
	}
	return &InvalidInputError{name, "must be finite"}
}

func checkLatitude(name string, v float64) error {
	if v >= -math.Pi/2 && v <= math.Pi/2 {
		return nil
	}
	return &InvalidInputError{name, "must be finite and in [-pi/2, pi/2]"}
}

func checkJd(name string, v float64) error {
	if math.Abs(v-J2000) <= JDSpan {
		return nil
	}
	return &InvalidInputError{name, "must be finite and within 365250 days of J2000.0"}
}

func checkDeltaT(name string, v float64) error {
	if math.Abs(v) <= 1e6 {
		return nil
	}
	return &InvalidInputError{name, "must be finite and at most 1e6 seconds in magnitude"}
}
func degToRad(x float64) float64 { return math.Mod(x, 360) * (math.Pi / 180) }
func wrapTau(x float64) float64 {
	r := math.Mod(x, 2*math.Pi)
	if r < 0 {
		r += 2 * math.Pi
	}
	if r >= 2*math.Pi {
		return r - 2*math.Pi
	}
	return r
}

func checkDirection(angleName string, angle float64, latitudeName string, latitude float64) error {
	if err := checkFinite(angleName, angle); err != nil {
		return err
	}
	return checkLatitude(latitudeName, latitude)
}

func firstError(checks ...error) error {
	for _, err := range checks {
		if err != nil {
			return err
		}
	}
	return nil
}
