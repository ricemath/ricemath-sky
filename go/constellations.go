package sky

import "math"

// ConstellationBoundary is one boundary row in the B1875.0 frame. It holds the directions with RaLow <= right ascension < RaHigh and declination >= DecLow, radians. Abbreviation is returned as given.
type ConstellationBoundary struct {
	RaLow, RaHigh, DecLow float64
	Abbreviation          [3]byte
}

// JdB1875 is the TT Julian day of the Besselian epoch B1875.0, 2415020.31352 + (1875 - 1900) * 365.242198781.
var JdB1875 = func() float64 {
	base, years, length := 2_415_020.313_52, -25.0, 365.242_198_781
	return base + float64(years*length)
}()

func checkBoundaries(rows []ConstellationBoundary) error {
	previous := math.Pi / 2
	for _, row := range rows {
		if !(row.RaLow >= 0 && row.RaLow < row.RaHigh && row.RaHigh <= 2*math.Pi) {
			return &InvalidInputError{"boundaries", "each row needs 0 <= ra_low < ra_high <= 2 pi"}
		}
		if !(row.DecLow >= -math.Pi/2 && row.DecLow <= previous) {
			return &InvalidInputError{"boundaries", "dec_low must be in [-pi/2, pi/2] and must not increase"}
		}
		previous = row.DecLow
	}
	return nil
}

// ConstellationAtB1875 (angles in radians) returns the label of the first row that holds a direction of the B1875.0 mean equatorial frame, or nil when no row holds it. No precession is applied. Example: one row 0..2 pi from -pi/2 gives that row for any place. InvalidInputError checks, in order: rightAscension (finite), declination (finite, [-pi/2, pi/2]), boundaries (row ranges, non-increasing DecLow).
func ConstellationAtB1875(rightAscension, declination float64, boundaries []ConstellationBoundary) (*[3]byte, error) {
	if err := firstError(checkFinite("right_ascension", rightAscension), checkLatitude("declination", declination), checkBoundaries(boundaries)); err != nil {
		return nil, err
	}
	rightAscension = wrapTau(rightAscension)
	for _, row := range boundaries {
		if declination >= row.DecLow && rightAscension >= row.RaLow && rightAscension < row.RaHigh {
			label := row.Abbreviation
			return &label, nil
		}
	}
	return nil, nil
}

// ConstellationAt precesses a direction of the mean equinox of jdTt to B1875.0 with PrecessEquatorial (IAU 1976) and looks it up as ConstellationAtB1875. Proper motion is not applied. Example: one row 0..2 pi from -pi/2 gives that row for any place. InvalidInputError checks, in order: rightAscension (finite), declination (finite, [-pi/2, pi/2]), jdTt (finite, within JDSpan of J2000), boundaries.
func ConstellationAt(rightAscension, declination, jdTt float64, boundaries []ConstellationBoundary) (*[3]byte, error) {
	if err := firstError(checkFinite("right_ascension", rightAscension), checkLatitude("declination", declination), checkJd("jd_tt", jdTt)); err != nil {
		return nil, err
	}
	place, err := PrecessEquatorial(rightAscension, declination, jdTt, JdB1875)
	if err != nil {
		return nil, err
	}
	return ConstellationAtB1875(place.RightAscension, place.Declination, boundaries)
}
