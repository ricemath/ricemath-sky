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
func TestSunHorizontalEquationOfTimeReplay(t *testing.T) {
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

// Given dates of 2024, when the Sun is computed, then distance, daily longitude change and declination stay within the model bounds.
func TestNewSunPositionProperties(t *testing.T) {
	for d := uint32(0); d < 20; d++ {
		jd := must(JulianDay(2024, d/2+1, float64(d%2*15+1)))
		s := must(NewSunPosition(jd))
		next := must(NewSunPosition(jd + 1))
		step := wrapTau(next.ApparentLongitude-s.ApparentLongitude) * 180 / math.Pi
		checkPort(t, s.Distance >= 0.983 && s.Distance <= 1.017, jd, s)
		checkPort(t, step >= 0.95 && step <= 1.02, jd, step)
		checkPort(t, math.Abs(s.Declination) <= must(MeanObliquity(jd))+1e-4, jd, s)
	}
	jd := must(JulianDay(2024, 3, 20+3.0/24))
	lon := must(NewSunPosition(jd)).ApparentLongitude
	checkPort(t, math.Min(lon, 2*math.Pi-lon) < 0.02, lon)
}

// Given a full year, when equation of time is sampled daily, then its bounds and annual mean hold.
func TestEquationOfTimeAnnualBoundsAndMean(t *testing.T) {
	var sum float64
	start := must(JulianDay(2026, 1, 1))
	for day := 0; day < 365; day++ {
		e := must(EquationOfTime(start + float64(day)))
		checkPort(t, math.Abs(e) < 0.0745, day, e)
		sum += e
	}
	checkPort(t, math.Abs(sum/365) < 0.0002, sum)
}

// Given meridian longitudes including model endpoints, when shifted by one turn, then solar horizontal coordinates agree.
func TestSunHorizontalMeridianAndLongitudePeriodicity(t *testing.T) {
	for _, jd := range []float64{J2000, must(JulianDay(2026, 1, 1)), J2000 - 365250, J2000 + 365250} {
		h := must(SunHourAngle(jd, 0, 0))
		for _, lat := range []float64{-math.Pi / 2, -0.7, 0, 0.7, math.Pi / 2} {
			q := must(SunHorizontal(jd, 0, lat, -h))
			r := must(SunHorizontal(jd, 0, lat, 2*math.Pi-h))
			checkPort(t, math.Abs(math.Sin(q.Azimuth)) < 1e-12, jd, lat, q)
			checkPort(t, math.Abs(math.Remainder(q.Azimuth-r.Azimuth, 2*math.Pi)) < 1e-12 && math.Abs(q.Altitude-r.Altitude) < 1e-12, jd, lat, q, r)
		}
		checkPort(t, !math.IsNaN(must(SunHourAngle(jd, 0, 1e300))), jd)
	}
}
