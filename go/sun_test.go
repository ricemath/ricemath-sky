package sky

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-sky-rust/go/internal/fixture"
)

func tauDiff(a, b float64) float64 { return diff(a, b, "tau") }

// Given values.tsv, when sun_position is replayed, then values and named errors match.
func TestNewSunPositionReplay(t *testing.T) {
	r, f := replay(must(fixture.Read("../tests/fixtures/values.tsv")), "sun_position", replayFunction(NewSunPosition))
	finish(t, f)
	t.Logf("sun_position: %+v", r)
	checkPort(t, r.rows == 220 && r.errorRows == 20 && r.absentRows == 0, r)
}

// Given 20 dates of 2024, when the Sun is computed, then distance, longitude step and declination hold.
func TestNewSunPositionProperties(t *testing.T) {
	forDays(t, []float64{1, 16}, func(jd float64, _ string) {
		s := must(NewSunPosition(jd))
		checkPort(t, s.Distance >= 0.983 && s.Distance <= 1.017, "distance", jd, s.Distance)
		step := wrapTau(must(NewSunPosition(jd+1)).ApparentLongitude-s.ApparentLongitude) * 180 / math.Pi
		checkPort(t, step >= 0.95 && step <= 1.02, "step", jd, step)
		checkPort(t, math.Abs(s.Declination) <= must(MeanObliquity(jd))+1e-4, "declination", jd)
	})
}

// Given 2024 March 20 at 3 h UT, when the Sun is computed, then the apparent longitude is near 0.
func TestNewSunPositionMarch2024Equinox(t *testing.T) {
	s := must(NewSunPosition(must(JulianDay(2024, 3, 20+3.0/24))))
	checkPort(t, math.Abs(tauDiff(s.ApparentLongitude, 0)) < 0.02, s.ApparentLongitude)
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

// Given one year, when the equation of time is sampled, then it is bounded and has a near-zero mean.
func TestEquationOfTimeAnnualBoundsAndMean(t *testing.T) {
	sum := 0.0
	for day := 0; day < 365; day++ {
		e := must(EquationOfTime(2_461_041.5 + float64(day)))
		checkPort(t, math.Abs(e) < 0.0745, day, e)
		sum += e
	}
	checkPort(t, math.Abs(sum/365) < 0.0002, sum/365)
}

// Given the meridian longitude and a full turn, when SunHorizontal runs, then azimuth and altitude agree.
func TestSunHorizontalMeridianAndLongitudePeriodicity(t *testing.T) {
	for _, jd := range []float64{J2000, 2_461_041.5, J2000 - JDSpan, J2000 + JDSpan} {
		h := must(SunHourAngle(jd, 0, 0))
		for _, lat := range []float64{-math.Pi / 2, -0.7, 0, 0.7, math.Pi / 2} {
			q := must(SunHorizontal(jd, 0, lat, -h))
			r := must(SunHorizontal(jd, 0, lat, 2*math.Pi-h))
			checkPort(t, math.Abs(math.Sin(q.Azimuth)) < 1e-12, "meridian", jd, lat)
			checkPort(t, math.Abs(tauDiff(q.Azimuth, r.Azimuth)) < 1e-12 && math.Abs(q.Altitude-r.Altitude) < 1e-12, "period", jd, lat)
		}
		checkPort(t, !math.IsNaN(must(SunHourAngle(jd, 0, 1e300))), "huge longitude")
	}
}
