package sky

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-sky-rust/go/internal/fixture"
)

// Given values.tsv, when sun_position is replayed, then values and named errors match.
func TestNewSunPositionReplay(t *testing.T) {
	r, f := replay(must(fixture.Read("../tests/fixtures/values.tsv")), "sun_position", replayFunction(NewSunPosition))
	finish(t, f)
	t.Logf("sun_position: %+v", r)
	checkPort(t, r.rows == 220 && r.errorRows == 20 && r.absentRows == 0, r)
}

// Given a non-finite or far Julian day, when NewSunPosition runs, then jd_tt is named.
func TestNewSunPositionRejectsNonFiniteJd(t *testing.T) {
	for _, jd := range []float64{math.NaN(), J2000 + 400000} {
		_, err := NewSunPosition(jd)
		var invalid *InvalidInputError
		checkPort(t, errors.As(err, &invalid) && invalid.Name == "jd_tt", jd, err)
	}
}

// Given sun_local.tsv, when the three local functions are replayed, then values and named errors match.
func TestSunLocalReplay(t *testing.T) {
	table := must(fixture.Read("../tests/data/sun_local.tsv"))
	for _, c := range []struct {
		name string
		f    replayCall
		rows int
	}{
		{"equation_of_time", replayFunction(EquationOfTime), 64},
		{"sun_hour_angle", replayFunction(SunHourAngle), 52},
		{"sun_horizontal", replayFunction(SunHorizontal), 96},
	} {
		r, f := replay(table, c.name, c.f)
		finish(t, f)
		t.Logf("%s: %+v", c.name, r)
		checkPort(t, r.rows == c.rows, c.name, r)
	}
}
