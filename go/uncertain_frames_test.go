package sky

import (
	"math"
	"strconv"
	"strings"
	"testing"
)

var framesSpecs = map[string]struct {
	spec callSpec
	x    []float64
}{
	"illuminated_fraction":     {illuminatedFractionSpec, []float64{1.1}},
	"angular_separation":       {angularSeparationSpec, []float64{1.0, 0.2, 1.3, 0.4}},
	"mean_obliquity":           {meanObliquitySpec, []float64{2451545.3}},
	"nutation":                 {nutationSpec, []float64{2451545.3}},
	"ecliptic_to_equatorial":   {eclipticToEquatorialSpec, []float64{1.0, 0.2, 0.409}},
	"equatorial_to_ecliptic":   {equatorialToEclipticSpec, []float64{1.0, 0.2, 0.409}},
	"equatorial_to_horizontal": {equatorialToHorizontalSpec, []float64{1.0, 0.2, 0.8}},
	"horizontal_to_equatorial": {horizontalToEquatorialSpec, []float64{1.0, 0.5, 0.8}},
	"parallactic_angle":        {parallacticAngleSpec, []float64{1.0, 0.2, 0.8}},
}

// Given each new spec, when its gradient is compared with central differences of the plain call, then they agree.
func TestUncertainFramesGradientsMatchDifferences(t *testing.T) {
	for name, c := range framesSpecs {
		u := make([]float64, len(c.x))
		gs, _, un := c.spec.grads(c.x, u, nil)
		if un != nil {
			t.Fatalf("%s: %v", name, un)
		}
		plain := func(x []float64) []float64 { return mustVal(c.spec.plain(x)) }
		for k := range gs {
			fd := fdGrad(c.x, k, plain)
			for i := range fd {
				if !closeTo(gs[k][i], fd[i], 1e-4) {
					t.Errorf("%s out %d in %d: %v vs %v", name, k, i, gs[k][i], fd[i])
				}
			}
		}
	}
}

// Given tests/data/uncertain_reference.tsv, when the new forms run on its rows, then gradient and std_dev agree.
func TestUncertainFramesReferenceRows(t *testing.T) {
	const sd = 1e-6
	rows := 0
	for _, line := range strings.Split(string(repoFile(t, "tests/data/uncertain_reference.tsv")), "\n") {
		if line == "" || line[0] == '#' || strings.HasPrefix(line, "function") {
			continue
		}
		c := strings.Split(line, "\t")
		cs, ok := framesSpecs[c[0]]
		if !ok {
			continue
		}
		out := mustVal(strconv.Atoi(c[1]))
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
		if err != nil || f[out].Err != nil {
			t.Fatalf("%s: %v %v", c[0], err, f[out].Err)
		}
		v := 0.0
		for i := range g {
			if !closeTo(f[out].Gradient[i], g[i], 1e-9) {
				t.Errorf("%s %v in %d: %v vs %v", c[0], x, i, f[out].Gradient[i], g[i])
			}
			v += g[i] * g[i]
		}
		if !closeTo(f[out].Output.StdDev, math.Sqrt(v)*sd, 1e-9) {
			t.Errorf("%s std_dev", c[0])
		}
		rows++
	}
	if rows < 12 {
		t.Fatalf("rows %d", rows)
	}
}

func measuredOf(x, u []float64) []Measured {
	m := mustVal(measuredFrom(x, u, len(x)))
	return m
}

// Given the same inputs, when the U and Propagate forms run, then each value has the bits of the plain result.
func TestUncertainFramesValueBits(t *testing.T) {
	m := func(v float64) Measured { return Measured{v, 1e-6} }
	f := mustVal(IlluminatedFractionU(m(1.1)))
	pf := mustVal(IlluminatedFraction(1.1))
	s := mustVal(AngularSeparationU(m(1), m(.2), m(1.3), m(.4)))
	ps := mustVal(AngularSeparation(1, .2, 1.3, .4))
	o := mustVal(MeanObliquityU(m(2451545.3)))
	po := mustVal(MeanObliquity(2451545.3))
	n := mustVal(NewNutationU(m(2451545.3)))
	pn := mustVal(NewNutation(2451545.3))
	e := mustVal(EclipticToEquatorialU(m(1), m(.2), m(.409)))
	pe := mustVal(EclipticToEquatorial(1, .2, .409))
	c := mustVal(EquatorialToEclipticU(m(1), m(.2), m(.409)))
	pc := mustVal(EquatorialToEcliptic(1, .2, .409))
	h := mustVal(EquatorialToHorizontalU(m(1), m(.2), m(.8)))
	ph := mustVal(EquatorialToHorizontal(1, .2, .8))
	q := mustVal(HorizontalToEquatorialU(m(1), m(.5), m(.8)))
	pq := mustVal(HorizontalToEquatorial(1, .5, .8))
	a := mustVal(ParallacticAngleU(m(1), m(.2), m(.8)))
	pa := mustVal(ParallacticAngle(1, .2, .8))
	pairs := [][2]float64{
		{f.Value, pf},
		{s.Value, ps},
		{o.Value, po},
		{n.Longitude.Output.Value, pn.Longitude},
		{n.Obliquity.Output.Value, pn.Obliquity},
		{e.RightAscension.Output.Value, pe.RightAscension},
		{e.Declination.Output.Value, pe.Declination},
		{c.Longitude.Output.Value, pc.Longitude},
		{c.Latitude.Output.Value, pc.Latitude},
		{h.Azimuth.Output.Value, ph.Azimuth},
		{h.Altitude.Output.Value, ph.Altitude},
		{q.HourAngle.Output.Value, pq.HourAngle},
		{q.Declination.Output.Value, pq.Declination},
		{a.Value, pa},
	}
	for i, p := range pairs {
		if math.Float64bits(p[0]) != math.Float64bits(p[1]) {
			t.Errorf("pair %d: %v vs %v", i, p[0], p[1])
		}
	}
	pp, err := ParallacticAnglePropagate([]float64{1, .2, .8}, []float64{1e-6, 1e-6, 1e-6}, nil)
	if err != nil || math.Float64bits(pp.Output.Value) != math.Float64bits(pa) {
		t.Fatalf("propagate: %v %v", pp, err)
	}
}

// Given a correlation matrix that is not the identity, when a new form runs, then the variance is g^T C g.
func TestUncertainFramesCorrelation(t *testing.T) {
	x, u := []float64{1.0, 0.2, 1.3, 0.4}, []float64{1e-3, 2e-3, 1e-3, 3e-3}
	corr := [][]float64{{1, .5, 0, 0}, {.5, 1, 0, -.25}, {0, 0, 1, 0}, {0, -.25, 0, 1}}
	p, err := AngularSeparationPropagate(x, u, corr)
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
	q := mustVal(AngularSeparationPropagate(x, u, nil))
	if q.Output.StdDev == p.Output.StdDev {
		t.Fatal("correlation had no effect")
	}
	if _, err := AngularSeparationPropagate(x, u, [][]float64{{1}}); err == nil {
		t.Fatal("bad matrix")
	}
}

// Given an input near its limit, when a form runs, then near_limit is set; at the zenith the azimuth is unavailable.
func TestUncertainFramesNearLimitAndZenith(t *testing.T) {
	r, err := IlluminatedFractionU(Measured{0.001, 0.01})
	if err != nil || r.Warning == nil || r.Warning.Kind != NearLimit {
		t.Fatalf("near limit: %+v %v", r, err)
	}
	if r := mustVal(IlluminatedFractionU(Measured{1, 0.01})); r.Warning != nil {
		t.Fatal("far from limit")
	}
	// Zenith: declination = latitude, hour angle 0.
	h, err := EquatorialToHorizontalU(Measured{0, 1e-3}, Measured{0.5, 1e-3}, Measured{0.5, 1e-3})
	// The altitude has no single slope there either (hypot of 0, 0), as in the Rust core.
	if err == nil || h.Azimuth.Err == nil {
		t.Fatalf("zenith: %+v %v", h, err)
	}
	if e := mustVal(EquatorialToHorizontalU(Exact(0), Exact(0.5), Exact(0.5))); e.Azimuth.Err != nil {
		t.Fatal("exact zenith input is available")
	}
	if _, err := MeanObliquityU(Measured{1e12, 0}); err == nil {
		t.Fatal("range")
	}
}
