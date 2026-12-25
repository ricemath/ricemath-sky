package sky

import (
	"math"
	"strconv"
	"strings"
	"testing"
)

var frames2Specs = map[string]struct {
	spec callSpec
	x    []float64
}{
	"greenwich_mean_sidereal_time":     {gmstSpec, []float64{2451545.3}},
	"greenwich_apparent_sidereal_time": {gastSpec, []float64{2451545.3, 2451545.31}},
	"precess_equatorial":               {precessSpec, []float64{1.0, 0.2, 2451545.0, 2460000.0}},
	"equatorial_to_galactic":           {equatorialToGalacticSpec, []float64{1.0, 0.2}},
	"galactic_to_equatorial":           {galacticToEquatorialSpec, []float64{1.0, 0.2}},
	"phase_angle":                      {phaseAngleSpec, []float64{1.0, 149597870.7, 384400.0}},
	"bright_limb_angle":                {brightLimbSpec, []float64{1.0, 0.2, 1.3, 0.1}},
}

// Given each new spec, when its gradient is compared with central differences of the plain call, then they agree.
func TestUncertainFrames2GradientsMatchDifferences(t *testing.T) {
	for name, c := range frames2Specs {
		gs, _, un := c.spec.grads(c.x, make([]float64, len(c.x)), nil)
		if un != nil {
			t.Fatalf("%s: %v", name, un)
		}
		plain := func(x []float64) []float64 { return mustVal(c.spec.plain(x)) }
		for k := range gs {
			fd := fdGrad(c.x, k, plain)
			for i := range fd {
				tol := 1e-4
				if name == "phase_angle" && i > 0 {
					tol = 1e-9 // the slope per km is tiny
				}
				if !closeTo(gs[k][i], fd[i], tol) {
					t.Errorf("%s out %d in %d: %v vs %v", name, k, i, gs[k][i], fd[i])
				}
			}
		}
	}
}

// Given tests/data/uncertain_reference.tsv, when the phase_angle rows run, then gradient and std_dev agree.
func TestUncertainFrames2ReferenceRows(t *testing.T) {
	const sd = 1e-6
	rows := 0
	for _, line := range strings.Split(string(repoFile(t, "tests/data/uncertain_reference.tsv")), "\n") {
		c := strings.Split(line, "\t")
		cs, ok := frames2Specs[c[0]]
		if line == "" || line[0] == '#' || !ok {
			continue
		}
		var x, g []float64
		for i := 2; i < 6; i++ {
			if v, err := strconv.ParseFloat(c[i], 64); err == nil {
				x = append(x, v)
				w := mustVal(strconv.ParseFloat(c[i+4], 64))
				g = append(g, w)
			}
		}
		u := make([]float64, len(x))
		for i := range u {
			u[i] = sd
		}
		f, err := runCall(cs.spec, measuredOf(x, u), nil, true)
		if err != nil || f[0].Err != nil {
			t.Fatalf("%s: %v %v", c[0], err, f[0].Err)
		}
		v := 0.0
		for i := range g {
			if !closeTo(f[0].Gradient[i], g[i], 1e-9) {
				t.Errorf("%s in %d: %v vs %v", c[0], i, f[0].Gradient[i], g[i])
			}
			v += g[i] * g[i]
		}
		if !closeTo(f[0].Output.StdDev, math.Sqrt(v)*sd, 1e-9) {
			t.Errorf("%s std_dev", c[0])
		}
		rows++
	}
	if rows < 2 {
		t.Fatalf("rows %d", rows)
	}
}

// Given the same inputs, when the U and Propagate forms run, then each value has the bits of the plain result.
func TestUncertainFrames2ValueBits(t *testing.T) {
	m := func(v float64) Measured { return Measured{v, 1e-6} }
	g := mustVal(GreenwichMeanSiderealTimeU(m(2451545.3)))
	pg := mustVal(GreenwichMeanSiderealTime(2451545.3))
	a := mustVal(GreenwichApparentSiderealTimeU(m(2451545.3), m(2451545.31)))
	pa := mustVal(GreenwichApparentSiderealTime(2451545.3, 2451545.31))
	p := mustVal(PrecessEquatorialU(m(1), m(.2), m(2451545), m(2460000)))
	pp := mustVal(PrecessEquatorial(1, .2, 2451545, 2460000))
	e := mustVal(EquatorialToGalacticU(m(1), m(.2)))
	pe := mustVal(EquatorialToGalactic(1, .2))
	q := mustVal(GalacticToEquatorialU(m(1), m(.2)))
	pq := mustVal(GalacticToEquatorial(1, .2))
	ph := mustVal(PhaseAngleU(m(1), m(149597870.7), m(384400)))
	pph := mustVal(PhaseAngle(1, 149597870.7, 384400))
	b := mustVal(BrightLimbAngleU(m(1), m(.2), m(1.3), m(.1)))
	pb := mustVal(BrightLimbAngle(1, .2, 1.3, .1))
	ap := mustVal(NextApsisKeplerU(m(2451545), Perihelion, OrbitU{m(2451545), m(1), m(0.017), m(1), m(0.0167)}))
	pap := mustVal(NextApsisKepler(2451545, Perihelion, Orbit{2451545, 1, 0.017, 1, 0.0167}))
	pairs := [][2]float64{
		{g.Value, pg},
		{a.Value, pa},
		{p.RightAscension.Output.Value, pp.RightAscension},
		{p.Declination.Output.Value, pp.Declination},
		{e.Longitude.Output.Value, pe.Longitude},
		{e.Latitude.Output.Value, pe.Latitude},
		{q.RightAscension.Output.Value, pq.RightAscension},
		{q.Declination.Output.Value, pq.Declination},
		{ph.Value, pph},
		{b.Value, pb},
		{ap.JdTt.Output.Value, pap.JdTt},
		{ap.Distance.Output.Value, pap.Distance},
	}
	for i, pr := range pairs {
		if math.Float64bits(pr[0]) != math.Float64bits(pr[1]) {
			t.Errorf("pair %d: %v vs %v", i, pr[0], pr[1])
		}
	}
	pr, err := PhaseAnglePropagate([]float64{1, 149597870.7, 384400}, []float64{1e-6, 1, 1}, nil)
	if err != nil || math.Float64bits(pr.Output.Value) != math.Float64bits(pph) {
		t.Fatalf("propagate: %v %v", pr, err)
	}
}

// Given a correlation matrix that is not the identity, when a new form runs, then the variance is g^T C g.
func TestUncertainFrames2Correlation(t *testing.T) {
	x, u := []float64{1.0, 0.2, 1.3, 0.1}, []float64{1e-3, 2e-3, 1e-3, 3e-3}
	corr := [][]float64{{1, .5, 0, 0}, {.5, 1, 0, -.25}, {0, 0, 1, 0}, {0, -.25, 0, 1}}
	p, err := BrightLimbAnglePropagate(x, u, corr)
	if err != nil {
		t.Fatal(err)
	}
	v := 0.0
	for i := range x {
		for j := range x {
			v += p.Gradient[i] * u[i] * p.Gradient[j] * u[j] * corr[i][j]
		}
	}
	if !closeTo(p.Output.StdDev, math.Sqrt(v), 1e-12) {
		t.Fatalf("%v vs %v", p.Output.StdDev, math.Sqrt(v))
	}
	if q := mustVal(BrightLimbAnglePropagate(x, u, nil)); q.Output.StdDev == p.Output.StdDev {
		t.Fatal("correlation had no effect")
	}
	// A linked pair in the apsis form: the epoch and the mean anomaly.
	ax, au := []float64{2451545, 2451545, 1, 0.017, 1, 0.0167}, []float64{1e-3, 1e-3, 1e-4, 1e-6, 0, 0}
	c := make([][]float64, 6)
	for i := range c {
		c[i] = make([]float64, 6)
		c[i][i] = 1
	}
	c[1][2], c[2][1] = 0.9, 0.9
	r, err := NextApsisKeplerPropagate(Perihelion, ax, au, c)
	r0 := mustVal(NextApsisKeplerPropagate(Perihelion, ax, au, nil))
	if err != nil || r.JdTt.Err != nil || r.JdTt.Output.StdDev == r0.JdTt.Output.StdDev {
		t.Fatalf("apsis correlation: %+v %v", r, err)
	}
	if _, err := PhaseAnglePropagate(x[:3], u[:3], [][]float64{{1}}); err == nil {
		t.Fatal("bad matrix")
	}
}

// Given an input near its limit and an apsis at the seam, when a form runs, then near_limit is set and the time is unavailable.
func TestUncertainFrames2NearLimitAndSeam(t *testing.T) {
	r, err := PhaseAngleU(Measured{0.001, 0.01}, Exact(149597870.7), Exact(384400))
	if err != nil || r.Warning == nil || r.Warning.Kind != NearLimit {
		t.Fatalf("near limit: %+v %v", r, err)
	}
	if r := mustVal(PhaseAngleU(Measured{1, 0.01}, Exact(149597870.7), Exact(384400))); r.Warning != nil {
		t.Fatal("far from limit")
	}
	m := func(v, s float64) Measured { return Measured{v, s} }
	// Mean anomaly 0 at the epoch: the start is on the perihelion, a jump of one period.
	o := OrbitU{m(2451545, 0), m(0, 1e-3), m(0.017, 0), m(1, 0), m(0.0167, 0)}
	s, err := NextApsisKeplerU(Exact(2451545), Perihelion, o)
	if err != nil || s.JdTt.Err == nil || s.Distance.Err != nil {
		t.Fatalf("seam: %+v %v", s, err)
	}
	// Far from the seam: available, no slope on the exact time.
	o.MeanAnomaly = m(1, 1e-3)
	if s := mustVal(NextApsisKeplerU(Exact(2451545), Perihelion, o)); s.JdTt.Err != nil || s.JdTt.Output.StdDev <= 0 {
		t.Fatalf("no seam: %+v", s)
	}
	if _, err := NextApsisKeplerU(Exact(1e12), Perihelion, o); err == nil {
		t.Fatal("range")
	}
}
