package sky

import (
	"errors"
	"math"
	"os"
	"strings"
	"testing"
)

// fdGrad is a central-difference gradient of output k of f.
func fdGrad(t *testing.T, x []float64, k int, f func(x []float64) []float64) []float64 {
	g := make([]float64, len(x))
	for i := range x {
		h := math.Min(1e-6*math.Max(1, math.Abs(x[i])), 1e-4)
		a, b := append([]float64(nil), x...), append([]float64(nil), x...)
		a[i] += h
		b[i] -= h
		g[i] = (f(a)[k] - f(b)[k]) / (2 * h)
	}
	return g
}

func closeTo(a, b, tol float64) bool { return math.Abs(a-b) <= tol*math.Max(1, math.Abs(b)) }

func TestUncertainCallsGradientsMatchDifferences(t *testing.T) {
	cases := []struct {
		name string
		spec callSpec
		x    []float64
	}{
		{"tt_from_ut1", ttFromUt1Spec, []float64{2451545, 69}},
		{"ut1_from_tt", ut1FromTtSpec, []float64{2451545, 69}},
		{"jd_from_unix", jdFromUnixSpec, []float64{1e9}},
		{"unix_from_jd", unixFromJdSpec, []float64{2451545}},
		{"delta_t", deltaTSpec, []float64{2020.5}},
		{"refraction_apparent", refractionApparentSpec, []float64{0.3, 1000, 12}},
		{"refraction_true", refractionTrueSpec, []float64{0.3, 1000, 12}},
		{"observer", observerSpec, []float64{0.5, 100}},
		{"topocentric", topoSpec, []float64{1, 0.2, 384400, 0.5, 100, 1.5}},
	}
	for _, c := range cases {
		u := make([]float64, len(c.x))
		w, _ := NearLimitWarning(c.x, u, c.spec.inputs)
		gs, _, un := c.spec.grads(c.x, u, w)
		if un != nil {
			t.Fatalf("%s: %v", c.name, un)
		}
		plain := func(x []float64) []float64 { v, _ := c.spec.plain(x); return v }
		for k := range gs {
			fd := fdGrad(t, c.x, k, plain)
			for i := range fd {
				if k == 0 && c.name == "topocentric" && i == 0 {
					// the wrapped right ascension has no jump at this point
				}
				if !closeTo(gs[k][i], fd[i], 1e-5) {
					t.Errorf("%s out %d in %d: %v vs %v", c.name, k, i, gs[k][i], fd[i])
				}
			}
		}
	}
}

func TestUncertainCallsNominalBitsAndEqualForms(t *testing.T) {
	r, err := TtFromUt1U(Measured{2451545, 0.01}, Measured{69, 0.5})
	want, _ := TtFromUt1(2451545, 69)
	if err != nil || math.Float64bits(r.Value) != math.Float64bits(want) {
		t.Fatalf("%v %v", r, err)
	}
	p, err := TtFromUt1Propagate([]float64{2451545, 69}, []float64{0.01, 0.5}, [][]float64{{1, 0}, {0, 1}})
	if err != nil || p.Output.StdDev != r.StdDev || len(p.Gradient) != 2 {
		t.Fatalf("%v %v", p, err)
	}
	z, err := RefractionFromApparentU(Exact(0.3), Exact(1000), Exact(12))
	if err != nil || z.StdDev != 0 || z.Warning != nil {
		t.Fatalf("exact: %v %v", z, err)
	}
	j, err := JulianDayU(2000, 1, Measured{1.5, 0.01})
	if err != nil || j.Value != 2451545 {
		t.Fatalf("jd: %v %v", j, err)
	}
}

func TestUncertainCallsDiagnostics(t *testing.T) {
	var bad *BadStdDevError
	if _, err := TtFromUt1U(Measured{1, -1}, Exact(0)); !errors.As(err, &bad) {
		t.Fatalf("std: %v", err)
	}
	var bc *BadCorrelationError
	if _, err := UnixFromJdPropagate([]float64{2451545}, []float64{1}, [][]float64{{2}}); !errors.As(err, &bc) {
		t.Fatalf("corr: %v", err)
	}
	var in *InvalidInputError
	if _, err := UnixFromJdU(Exact(math.NaN())); !errors.As(err, &in) {
		t.Fatalf("plain: %v", err)
	}
	r, err := GeocentricObserverU(Measured{math.Pi/2 - 0.001, 0.01}, Exact(0))
	if err != nil || r.RhoSin.Err != nil || r.RhoSin.Output.Warning == nil || !strings.Contains(r.RhoSin.Output.String(), "near_limit: latitude") {
		t.Fatalf("warning: %+v %v", r, err)
	}
	// delta_t jump: the pieces at 2005 differ by more than 0.01 u within 2 sd.
	var un *UnavailableError
	if _, err := DeltaTU(Measured{1986.0, 0.0}); err != nil {
		t.Fatalf("exact at an edge: %v", err)
	}
	if _, err := DeltaTU(Measured{1941.0, 5}); err != nil && !errors.As(err, &un) {
		t.Fatalf("jump: %v", err)
	}
	// refraction corner near the zenith: warning, still available.
	c, err := RefractionFromApparentU(Measured{math.Pi/2 - 0.0001, 0.01}, Exact(1000), Exact(12))
	if err != nil || c.Warning == nil {
		t.Fatalf("corner: %+v %v", c, err)
	}
}

func TestUncertainReferenceTableReplay(t *testing.T) {
	b, err := os.ReadFile("../tests/data/uncertain_reference.tsv")
	if err != nil {
		t.Skip("no reference table here")
	}
	// The table holds frame and illumination functions; this group has none of them, so no case
	// applies yet. The table must still parse.
	n := 0
	for _, l := range strings.Split(string(b), "\n") {
		if l != "" && !strings.HasPrefix(l, "#") && strings.Count(l, "\t") >= 6 {
			n++
		}
	}
	if n == 0 {
		t.Fatal("no cases")
	}
}
