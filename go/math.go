package sky

import "math"

func inputCheck(name string, valid bool, reason string) error {
	if valid {
		return nil
	}
	return &InvalidInputError{name, reason}
}

func checkFinite(name string, v float64) error {
	return inputCheck(name, !math.IsNaN(v) && !math.IsInf(v, 0), "must be finite")
}

func checkLatitude(name string, v float64) error {
	return inputCheck(name, v >= -math.Pi/2 && v <= math.Pi/2, "must be finite and in [-pi/2, pi/2]")
}

func checkJd(name string, v float64) error {
	return inputCheck(name, math.Abs(v-J2000) <= JDSpan, "must be finite and within 365250 days of J2000.0")
}

func checkDeltaT(name string, v float64) error {
	return inputCheck(name, math.Abs(v) <= 1e6, "must be finite and at most 1e6 seconds in magnitude")
}
func degToRad(x float64) float64 { return math.Mod(x, 360) * (float64(math.Pi) / 180) }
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

func firstError(checks ...error) error {
	for _, err := range checks {
		if err != nil {
			return err
		}
	}
	return nil
}
