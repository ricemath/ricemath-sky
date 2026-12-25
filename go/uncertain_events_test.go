package sky

import "testing"

func TestUncertainEventsStartOnly(t *testing.T) {
	const start = 2451545.0
	a := mustVal(NextMoonApsis(start))
	r, err := NextMoonApsisU(Exact(start))
	if err != nil || r.JdTt.Value != a.JdTt || r.JdTt.StdDev != 0 || r.Distance.Value != a.Distance {
		t.Fatalf("%v %v", r, err)
	}
	p, err := NextMoonApsisPropagate([]float64{start}, []float64{1e-3}, nil)
	if err != nil || p.Output.Value != a.JdTt || p.Gradient[0] != 0 {
		t.Fatalf("%v %v", p, err)
	}
	if _, err := NextMoonNodeU(Measured{Value: start, StdDev: 1e-3}); err != nil {
		t.Fatal(err)
	}
	if _, err := NextLunarEclipseU(Exact(start)); err != nil {
		t.Fatal(err)
	}
	if _, err := NextSolarEclipseU(Exact(start)); err != nil {
		t.Fatal(err)
	}
	q := mustVal(NextMoonQuarter(start))
	r2, err := NextMoonQuarterU(Exact(start))
	if err != nil || r2.JdTt.Value != q.JdTt {
		t.Fatalf("%v %v", r2, err)
	}
	// the event is within 2 standard deviations of the start day
	if _, err := NextMoonQuarterU(Measured{Value: q.JdTt - 1, StdDev: 2}); err == nil {
		t.Fatal("want unavailable")
	}
}
