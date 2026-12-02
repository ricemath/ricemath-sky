package sky

import "math"

func checkRefractionInputs(altitude, pressureHpa, temperatureC float64) error {
	return firstError(
		inputCheck("altitude", altitude >= -2*(float64(math.Pi)/180) && altitude <= math.Pi/2, "must be finite and in [-2 degrees, pi/2]"),
		inputCheck("pressure_hpa", pressureHpa >= 0 && !math.IsInf(pressureHpa, 0), "must be finite and at least 0"),
		inputCheck("temperature_c", temperatureC > -273 && !math.IsInf(temperatureC, 0), "must be finite and above -273"),
	)
}

func scaledRefractionRadians(rawArcmin, pressureHpa, temperatureC float64) float64 {
	arcmin := math.Max(rawArcmin, 0) * (pressureHpa / 1010) * (283 / (273 + temperatureC)) / 60
	return arcmin * (float64(math.Pi) / 180)
}

// RefractionFromApparent returns Bennett refraction: max(0, 1/tan(h+7.31/(h+4.4)))
// times (pressureHpa/1010)*(283/(273+temperatureC)), converted from arcminutes to radians.
// h is altitude in degrees; the tangent takes the degree sum converted to radians.
// Subtract the result from apparent altitude to obtain true altitude.
// InvalidInputError checks, in order: altitude (finite radians in [-2 degrees, pi/2]),
// pressure_hpa (finite hPa, at least 0), temperature_c (finite Celsius, above -273).
func RefractionFromApparent(altitude float64, pressureHpa float64, temperatureC float64) (float64, error) {
	if err := checkRefractionInputs(altitude, pressureHpa, temperatureC); err != nil {
		return 0, err
	}
	h := altitude * (180 / float64(math.Pi))
	bend := h + 7.31/(h+4.4)
	raw := 1 / math.Tan(bend*(float64(math.Pi)/180))
	return scaledRefractionRadians(raw, pressureHpa, temperatureC), nil
}

// RefractionFromTrue returns Saemundsson refraction: max(0, 1.02/tan(h+10.3/(h+5.11)))
// times (pressureHpa/1010)*(283/(273+temperatureC)), converted from arcminutes to radians.
// h is altitude in degrees; the tangent takes the degree sum converted to radians.
// Add the result to true altitude to obtain apparent altitude.
// InvalidInputError checks, in order: altitude (finite radians in [-2 degrees, pi/2]),
// pressure_hpa (finite hPa, at least 0), temperature_c (finite Celsius, above -273).
func RefractionFromTrue(altitude float64, pressureHpa float64, temperatureC float64) (float64, error) {
	if err := checkRefractionInputs(altitude, pressureHpa, temperatureC); err != nil {
		return 0, err
	}
	h := altitude * (180 / float64(math.Pi))
	bend := h + 10.3/(h+5.11)
	raw := 1.02 / math.Tan(bend*(float64(math.Pi)/180))
	return scaledRefractionRadians(raw, pressureHpa, temperatureC), nil
}
