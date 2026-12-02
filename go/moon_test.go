package sky

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-sky-rust/go/internal/fixture"
)

// forDays calls f for 30 dates of 2024 (days 1, 11, 21 of months 1 to 10).
func forDays(t *testing.T, days []float64, f func(jd float64, label string)) {
	t.Helper()
	for month := uint32(1); month <= 10; month++ {
		for _, day := range days {
			f(must(JulianDay(2024, month, day)), "month/day")
		}
	}
}

// Given values.tsv, when moon_position is replayed, then values and named errors match.
func TestNewMoonPositionReplay(t *testing.T) {
	r, f := replay(must(fixture.Read("../tests/fixtures/values.tsv")), "moon_position", replayFunction(NewMoonPosition))
	finish(t, f)
	t.Logf("moon_position: %+v", r)
	checkPort(t, r.rows == 308 && r.errorRows == 28 && r.absentRows == 0, r)
}

// Given 30 dates of 2024, when the Moon is computed, then distance, parallax and latitude hold.
func TestNewMoonPositionProperties(t *testing.T) {
	forDays(t, []float64{1, 11, 21}, func(jd float64, _ string) {
		m := must(NewMoonPosition(jd))
		checkPort(t, m.Distance >= 356000 && m.Distance <= 407000, "distance", jd, m.Distance)
		checkPort(t, math.Abs(m.Parallax-math.Asin(EarthEquatorialRadiusKm/m.Distance)) < 1e-15, "parallax", jd)
		checkPort(t, math.Abs(m.Latitude) <= 5.4*math.Pi/180, "latitude", jd, m.Latitude)
		next := must(NewMoonPosition(jd + 1))
		step := wrapTau(next.Longitude-m.Longitude) * 180 / math.Pi
		checkPort(t, step >= 10 && step <= 16, "longitude step", jd, step)
	})
}

// Given a date 400000 days after J2000, when NewMoonPosition runs, then jd_tt is named.
func TestNewMoonPositionRejectsJdOutsideSpan(t *testing.T) {
	for _, jd := range []float64{J2000 + 400000, math.NaN()} {
		_, err := NewMoonPosition(jd)
		var invalid *InvalidInputError
		checkPort(t, errors.As(err, &invalid) && invalid.Name == "jd_tt", jd, err)
	}
}

// Given bad observer inputs, when MoonTopocentric and MoonHorizontal run, then the first bad name is reported.
func TestMoonTopocentricAndHorizontalInputOrder(t *testing.T) {
	nan := math.NaN()
	for _, c := range []struct {
		jd, dt, lat, lon, h float64
		name                string
	}{
		{nan, nan, nan, nan, nan, "jd_ut1"},
		{J2000, nan, nan, nan, nan, "delta_t"},
		{J2000, 0, math.Pi, nan, nan, "latitude"},
		{J2000, 0, 0, math.Inf(1), nan, "longitude"},
		{J2000, 0, 0, 0, 200000, "height_m"},
		{J2000 + JDSpan, 1e5, 0, 0, 0, "jd_tt"},
	} {
		_, e1 := MoonTopocentric(c.jd, c.dt, c.lat, c.lon, c.h)
		_, e2 := MoonHorizontal(c.jd, c.dt, c.lat, c.lon, c.h)
		checkPort(t, errorMatches(e1, "InvalidInput:"+c.name) && errorMatches(e2, "InvalidInput:"+c.name), c.name, e1, e2)
	}
	q := must(MoonTopocentric(J2000, 64, 0.5, 0, 0))
	h := must(MoonHorizontal(J2000, 64, 0.5, 0, 0))
	checkPort(t, q.RightAscension >= 0 && q.RightAscension < 2*math.Pi && math.Abs(h.Altitude) <= math.Pi/2, q, h)
}
