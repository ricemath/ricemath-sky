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
	if r.rows != 96 || r.errorRows != 24 || r.absentRows != 20 {
		t.Errorf("counts: %+v", r)
	}
}

func TestDayEventsEquatorAndNextDay(t *testing.T) {
	start := J2000
	ra := must(GreenwichApparentSiderealTime(start, start)) - 2.5
	today := must(RiseTransitSet(start, 0, 0, 0, fixedBody(ra, 0, 0)))
	tomorrow := must(RiseTransitSet(start+1, 0, 0, 0, fixedBody(ra, 0, 0)))
	if today.Rise == nil || today.Transit == nil || today.Set == nil || tomorrow.Rise == nil {
		t.Fatal("missing equatorial event")
	}
	if math.Abs(*today.Set-*today.Rise-0.5/1.00273790935) >= 1e-6 {
		t.Error("half sidereal day")
	}
	if !(*today.Rise < *today.Transit && *today.Transit < *today.Set) {
		t.Error("transit order")
	}
	if math.Abs(*tomorrow.Rise-*today.Rise-0.99727) >= 1e-6 {
		t.Error("next sidereal day")
	}
}

func TestDayEventsCircumpolarHasTransitOnly(t *testing.T) {
	e := must(RiseTransitSet(J2000, 0, 1, 0, fixedBody(0, 1.4, 0)))
	if e.Rise != nil || e.Set != nil || e.Transit == nil {
		t.Errorf("%+v", e)
	}
}

func TestBodyStateErrorsAndInputOrder(t *testing.T) {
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
		if !errors.As(e, &invalid) || invalid.Name != c.name {
			t.Errorf("%s: %v", c.name, e)
		}
	}
	for _, s := range []BodyState{{math.NaN(), 0, 0}, {0, math.Inf(1), 0}, {0, 0, math.NaN()}, {0, math.Pi, 0}} {
		_, e := RiseTransitSet(J2000, 0, 0, 0, fixedBody(s.RightAscension, s.Declination, s.StandardAltitude))
		var nv *NoValueError
		if !errors.As(e, &nv) {
			t.Errorf("state %+v: %v", s, e)
		}
	}
	want := &NoValueError{"body failed"}
	_, got := RiseTransitSet(J2000, 0, 0, 0, func(float64) (BodyState, error) { return BodyState{}, want })
	if !errors.Is(got, want) {
		t.Errorf("body error: %v", got)
	}
}

func TestBodyStateCallbackTTAndSampleErrors(t *testing.T) {
	calls := 0
	_, err := RiseTransitSet(J2000, 864, 0, 0, func(tt float64) (BodyState, error) {
		if calls == 0 && tt != J2000+0.01 {
			t.Errorf("TT: %.12f", tt)
		}
		calls++
		return BodyState{0, math.Pi / 2, 0}, nil
	})
	if err != nil || calls < 25 {
		t.Errorf("samples=%d: %v", calls, err)
	}
	for _, c := range []struct {
		start, dt float64
		name      string
	}{
		{J2000 + JDSpan, 0, "jd_ut1"}, {J2000 + JDSpan, 1, "jd_tt"},
	} {
		_, e := RiseTransitSet(c.start, c.dt, 0, 0, fixedBody(0, 0, 0))
		if !errorMatches(e, "InvalidInput:"+c.name) {
			t.Errorf("sample: %v", e)
		}
	}
	want := &NoConvergenceError{"callback failed during refinement"}
	ra := must(GreenwichApparentSiderealTime(J2000, J2000)) - 2.5
	_, err = RiseTransitSet(J2000, 0, 0, 0, func(tt float64) (BodyState, error) {
		hour := (tt - J2000) * 24
		if math.Abs(hour-math.Round(hour)) > 1e-6 {
			return BodyState{}, want
		}
		return BodyState{ra, 0, 0}, nil
	})
	if !errors.Is(err, want) {
		t.Errorf("bisection callback error: %v", err)
	}
}
