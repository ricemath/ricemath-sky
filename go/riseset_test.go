package sky

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-sky-rust/go/internal/fixture"
)

func fixedBody(ra, dec, alt float64) func(float64) (BodyState, error) {
	return func(float64) (BodyState, error) { return BodyState{ra, dec, alt}, nil }
}

// Given generated event rows, when searched, then values, absent events and named errors match.
func TestDayEventsReplayRiseTransitSet(t *testing.T) {
	r, f := replay(must(fixture.Read("../tests/fixtures/values.tsv")), "rise_transit_set", func(v string, a []float64) (*float64, error) {
		e, err := RiseTransitSet(a[0], a[1], a[2], a[3], fixedBody(a[4], a[5], a[6]))
		return map[string]*float64{"rise": e.Rise, "transit": e.Transit, "set": e.Set}[v], err
	})
	finish(t, f)
	t.Logf("rise_transit_set: %+v", r)
	checkPort(t, r.rows == 96 && r.errorRows == 24 && r.absentRows == 20, r)
}

func TestBodyStateErrorsAndInputOrder(t *testing.T) {
	checkPort(t, errorMatches(checkDeltaT("offset", math.NaN()), "InvalidInput:offset"), "named delta T check")
	for _, c := range []struct {
		start, dt, lat, lon float64
		name                string
	}{
		{math.NaN(), math.NaN(), math.NaN(), math.NaN(), "jd_ut1_start"},
		{J2000, math.Inf(1), math.NaN(), math.NaN(), "delta_t"},
		{J2000, 0, math.Pi, math.NaN(), "latitude"},
		{J2000, 0, 0, math.Inf(1), "longitude"},
	} {
		_, e := RiseTransitSet(c.start, c.dt, c.lat, c.lon, func(float64) (BodyState, error) { t.Error("body called before validation"); return BodyState{}, nil })
		var invalid *InvalidInputError
		checkPort(t, errors.As(e, &invalid) && invalid.Name == c.name, c.name, e)
	}
	for _, s := range []BodyState{{math.NaN(), 0, 0}, {0, math.Inf(1), 0}, {0, 0, math.NaN()}, {0, math.Pi, 0}} {
		_, e := RiseTransitSet(J2000, 0, 0, 0, fixedBody(s.RightAscension, s.Declination, s.StandardAltitude))
		var nv *NoValueError
		checkPort(t, errors.As(e, &nv), s, e)
	}
	want := &NoValueError{"body failed"}
	_, got := RiseTransitSet(J2000, 0, 0, 0, func(float64) (BodyState, error) { return BodyState{}, want })
	checkPort(t, errors.Is(got, want), got)
}
