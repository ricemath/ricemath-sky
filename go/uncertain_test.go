package sky

import (
	"errors"
	"math"
	"strings"
	"testing"
)

var testInputs = []Input{{"a", -10, 10}, {"b", -10, 10}}

func near(a, b float64) bool { return math.Abs(a-b) <= 1e-12*math.Max(1, math.Abs(b)) }

func TestUncertainPropagateIndependentAndCorrelated(t *testing.T) {
	g, u := []float64{2, 3}, []float64{0.5, 0.25}
	s, err := Sigma(g, u, nil, testInputs, false)
	if err != nil || !near(s, math.Sqrt(1+0.5625)) {
		t.Fatalf("identity: %v %v", s, err)
	}
	r := [][]float64{{1, 0.5}, {0.5, 1}}
	s = sigmaOrZero(g, u, r, testInputs, false)
	if !near(s, math.Sqrt(1+0.5625+2*2*3*0.5*0.25*0.5)) {
		t.Fatalf("correlated: %v", s)
	}
	s = sigmaOrZero(g, []float64{0, 0}, nil, testInputs, false)
	if s != 0 {
		t.Fatalf("exact: %v", s)
	}
	if CheckCorr([][]float64{{1, 1.5}, {1.5, 1}}) == nil || CheckCorr([][]float64{{1, 0.5}, {0.4, 1}}) == nil ||
		CheckCorr([][]float64{{2, 0}, {0, 1}}) == nil || CheckCorr(r) != nil {
		t.Fatal("correlation check")
	}
}

func TestUncertainRejectsBadStdDev(t *testing.T) {
	for _, u := range []float64{-1, math.Inf(1), math.NaN()} {
		_, err := NewMeasured(1, u)
		var e *BadStdDevError
		if !errors.As(err, &e) || !strings.Contains(err.Error(), "std_dev") {
			t.Fatalf("%v: %v", u, err)
		}
		err = CheckStd([]float64{0, u}, testInputs)
		if !errors.As(err, &e) || e.Input != "b" {
			t.Fatalf("%v: %v", u, err)
		}
	}
	if _, err := NewMeasured(1, 0); err != nil {
		t.Fatal(err)
	}
	if Exact(3).StdDev != 0 {
		t.Fatal("exact")
	}
}

func TestUncertainWarningNotError(t *testing.T) {
	w, err := NearLimitWarning([]float64{9, 0}, []float64{0.6, 0}, testInputs)
	if err != nil || w == nil || w.Kind != NearLimit || w.Input != "a" || !strings.Contains(w.String(), "near_limit: a") {
		t.Fatalf("%v %v", w, err)
	}
	if s := (Uncertain{1, 2, w}).String(); !strings.Contains(s, "near_limit") || !strings.Contains(s, "a") {
		t.Fatal(s)
	}
	w, err = NearLimitWarning([]float64{0, 0}, []float64{0.6, 0.6}, testInputs)
	if w != nil || err != nil {
		t.Fatal("inside")
	}
	_, err = NearLimitWarning([]float64{11, 0}, []float64{0, 0}, testInputs)
	if !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("%v", err)
	}
}

func TestUncertainCorners(t *testing.T) {
	in := testInputs
	u := []float64{1, 0}
	seam := Seam{"a", true, 0, [][]float64{{0, 0}, {3, 0}}}
	f := Propagate(5, []float64{3, 0}, u, nil, in, []Seam{seam}, nil, false)
	if f.Err != nil || !near(f.Output.StdDev, 3) || f.Output.Warning == nil || f.Output.Warning.Input != "a" {
		t.Fatalf("corner: %+v", f)
	}
	// With a step of 0.01 u the standard deviation is u + s and the gradient is scaled.
	seam.Step = 0.03
	f = Propagate(5, []float64{3, 0}, u, nil, in, []Seam{seam}, nil, false)
	if f.Err != nil || !near(f.Output.StdDev, 3.03) || !near(f.Gradient[0], 3.03) {
		t.Fatalf("step: %+v", f)
	}
	// Zero u: no division by zero.
	f = Propagate(5, []float64{3, 0}, []float64{0, 0}, nil, in, []Seam{{"a", true, 0, [][]float64{{3, 0}}}}, nil, false)
	if f.Err != nil || f.Output.StdDev != 0 || math.IsNaN(f.Gradient[0]) {
		t.Fatalf("zero u: %+v", f)
	}
	// Seam far away: plain output, no warning.
	seam.Near = false
	f = Propagate(5, []float64{3, 0}, u, nil, in, []Seam{seam}, nil, false)
	if f.Output.Warning != nil || !near(f.Output.StdDev, 3) {
		t.Fatalf("far: %+v", f)
	}
}

func TestUncertainJumpsAndUnavailable(t *testing.T) {
	in := testInputs
	seam := Seam{"a", true, 0.5, [][]float64{{1, 0}, {2, 0}}}
	f := Propagate(5, []float64{1, 0}, []float64{1, 0}, nil, in, []Seam{seam}, nil, false)
	var e *UnavailableError
	if !math.IsNaN(f.Output.Value) || !errors.As(f.Err, &e) || !strings.Contains(e.Reason, "jumps") {
		t.Fatalf("jump: %+v", f)
	}
	ok := Output(1, []float64{1, 0}, []float64{0.1, 0}, nil, in, nil, false)
	if FirstError(f, ok) != nil || ok.Err != nil {
		t.Fatal("one available")
	}
	if err := FirstError(f, f); !errors.As(err, &e) {
		t.Fatalf("none available: %v", err)
	}
	// Infinite slope: unavailable for an uncertain input, available for an exact one unless strict.
	g := []float64{math.Inf(1), 1}
	if o := Output(1, g, []float64{0, 1}, nil, in, nil, false); o.Err != nil {
		t.Fatal("exact input")
	}
	if o := Output(1, g, []float64{0, 1}, nil, in, nil, true); o.Err == nil {
		t.Fatal("strict")
	}
	if o := Output(1, g, []float64{1, 1}, nil, in, nil, false); o.Err == nil || !math.IsNaN(o.Output.StdDev) {
		t.Fatal("uncertain input")
	}
}
