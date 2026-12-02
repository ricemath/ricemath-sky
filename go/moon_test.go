package sky

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-sky-rust/go/internal/fixture"
)

// Given values.tsv, when moon_position is replayed, then values and named errors match.
func TestNewMoonPositionReplay(t *testing.T) {
	r, f := replay(must(fixture.Read("../tests/fixtures/values.tsv")), "moon_position", replayFunction(NewMoonPosition))
	finish(t, f)
	t.Logf("moon_position: %+v", r)
	checkPort(t, r.rows == 308 && r.errorRows == 28 && r.absentRows == 0, r)
}

// Given dates of 2024, when the Moon is computed, then distance, parallax and latitude hold.
func TestNewMoonPositionProperties(t *testing.T) {
	for d := 0.0; d < 300; d += 10 {
		jd := must(JulianDay(2024, 1, 1)) + d
		m := must(NewMoonPosition(jd))
		checkPort(t, m.Distance >= 356000 && m.Distance <= 407000 && math.Abs(m.Latitude) <= 5.4*math.Pi/180, jd, m)
		checkPort(t, math.Abs(m.Parallax-math.Asin(EarthEquatorialRadiusKm/m.Distance)) < 1e-15, jd)
	}
}

// Given a date 400000 days after J2000, when NewMoonPosition runs, then jd_tt is named.
func TestNewMoonPositionRejectsJdOutsideSpan(t *testing.T) {
	_, err := NewMoonPosition(J2000 + 400000)
	var invalid *InvalidInputError
	checkPort(t, errors.As(err, &invalid) && invalid.Name == "jd_tt", err)
}
