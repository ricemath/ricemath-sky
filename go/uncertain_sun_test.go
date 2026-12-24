package sky

import "testing"

func TestUncertainSunGradientsMatchDifferences(t *testing.T) {
	cases := []struct {
		name string
		spec callSpec
		x    []float64
	}{
		{"sun_position", sunPositionSpec, []float64{2451545.3}},
		{"equation_of_time", equationOfTimeSpec, []float64{2451545.3}},
		{"sun_hour_angle", sunHourAngleSpec, []float64{2451545.3, 64, 0.1}},
		{"sun_horizontal", sunHorizontalSpec, []float64{2451545.3, 64, 0.5, 0.1}},
		{"moon_illumination", moonIlluminationSpec, []float64{2451545.3}},
		{"lunar_shadow_radii", lunarShadowRadiiSpec, []float64{2451545.3}},
		{"moon_position", moonPositionSpec, []float64{2451545.3}},
		{"moon_topocentric", moonTopocentricSpec, []float64{2451545.3, 64, 0.5, 0.1, 100}},
		{"moon_horizontal", moonHorizontalSpec, []float64{2451545.3, 64, 0.5, 0.1, 100}},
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
				if !closeTo(gs[k][i], fd[i], 1e-4) {
					t.Errorf("%s out %d in %d: %v vs %v", c.name, k, i, gs[k][i], fd[i])
				}
			}
		}
	}
}

func TestUncertainSunUMatchesPropagateAndPlain(t *testing.T) {
	p, _ := NewSunPosition(2451545.3)
	r, err := NewSunPositionU(Measured{Value: 2451545.3, StdDev: 1e-4})
	if err != nil || r.Distance.Err != nil || r.Distance.Output.Value != p.Distance {
		t.Fatalf("%v %v", r, err)
	}
	q, err := NewSunPositionPropagate([]float64{2451545.3}, []float64{1e-4}, nil)
	if err != nil || q.Distance.Propagated.Output != r.Distance.Output {
		t.Fatalf("%v %v", q, err)
	}
	e, err := EquationOfTimeU(Exact(2451545.3))
	if err != nil || e.StdDev != 0 {
		t.Fatalf("%v %v", e, err)
	}
}
