package sky

import "testing"

func TestUncertainSolarLongitudeGradient(t *testing.T) {
	const start = 2451545.0
	want, err := NextSolarLongitude(start, 1.0)
	if err != nil {
		t.Fatal(err)
	}
	p, err := NextSolarLongitudePropagate([]float64{start, 1.0}, []float64{1e-3, 1e-4}, nil)
	if err != nil || p.Output.Value != want || p.Gradient[0] != 0 {
		t.Fatalf("%v %v", p, err)
	}
	h := 1e-6
	a := mustVal(NextSolarLongitude(start, 1.0+h))
	b := mustVal(NextSolarLongitude(start, 1.0-h))
	if fd := (a - b) / (2 * h); !closeTo(p.Gradient[1], fd, 1e-4) {
		t.Fatalf("%v vs %v", p.Gradient[1], fd)
	}
	u, err := NextSolarLongitudeU(Exact(start), Exact(1.0))
	if err != nil || u.Value != want || u.StdDev != 0 {
		t.Fatalf("%v %v", u, err)
	}
}
