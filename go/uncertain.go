package sky

import (
	"fmt"
	"math"
)

// Measured is a value with a standard deviation in the unit of the value. StdDev 0 is exact.
type Measured struct{ Value, StdDev float64 }

// NewMeasured checks StdDev and returns a Measured. The value is not checked here.
//
// Units are those of the inputs (degree, meter, radian or day). Range: finite values, else an error.
// Example: see uncertain_test.go.
func NewMeasured(value, stdDev float64) (Measured, error) {
	if !(stdDev >= 0) || math.IsInf(stdDev, 0) {
		return Measured{}, &BadStdDevError{}
	}
	return Measured{value, stdDev}, nil
}

// Exact returns a Measured with StdDev 0.
//
// Units are those of the inputs (degree, meter, radian or day). Range: finite values, else an error.
// Example: see uncertain_test.go.
func Exact(value float64) Measured { return Measured{Value: value} }

// WarningKind is the kind of a Warning.
type WarningKind string

// NearLimit means the value plus or minus two standard deviations leaves a range or crosses a seam.
const NearLimit WarningKind = "near_limit"

// Warning names the input that caused it.
type Warning struct {
	Kind  WarningKind
	Input string
}

// String returns "near_limit: input".
func (w Warning) String() string { return string(w.Kind) + ": " + w.Input }

// Uncertain is a result with a standard deviation and an optional warning.
type Uncertain struct {
	Value, StdDev float64
	Warning       *Warning
}

// String returns "value +/- std_dev" with the warning, when there is one.
func (u Uncertain) String() string {
	s := fmt.Sprintf("%v +/- %v", u.Value, u.StdDev)
	if u.Warning != nil {
		s += " (warning: " + u.Warning.String() + ")"
	}
	return s
}

// Propagated is an output with the full gradient, one entry for each input.
type Propagated struct {
	Output   Uncertain
	Gradient []float64
}

// UnavailableError explains why an output has no correct standard deviation.
type UnavailableError struct{ Reason string }

// Error returns "unavailable: reason".
func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

// Field is one output of a function with more outputs. When Err is not nil the output is
// unavailable and its value and standard deviation are NaN.
type Field struct {
	Propagated
	Err *UnavailableError
}

// BadStdDevError reports a standard deviation that is negative, infinite or NaN.
type BadStdDevError struct{ Input string }

// Error names std_dev, and the input when known.
func (e *BadStdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return "std_dev of input " + e.Input + " is negative, infinite or NaN"
}

// BadCorrelationError reports a correlation matrix that is not valid.
type BadCorrelationError struct{ Reason string }

// Error returns the reason.
func (e *BadCorrelationError) Error() string { return "correlation matrix " + e.Reason }

// Input describes one input: its name and range.
type Input struct {
	Name   string
	Lo, Hi float64
}

func (in Input) reason() string { return "no single slope with respect to " + in.Name }

func notFinite(v float64) bool { return math.IsNaN(v) || math.IsInf(v, 0) }

// CheckStd checks every standard deviation.
//
// Units are those of the inputs (degree, meter, radian or day). Range: finite values, else an error.
// Example: see uncertain_test.go.
func CheckStd(std []float64, inputs []Input) error {
	for i, u := range std {
		if !(u >= 0) || math.IsInf(u, 0) {
			return &BadStdDevError{Input: inputs[i].Name}
		}
	}
	return nil
}

// CheckCorr checks a correlation matrix: finite, symmetric, diagonal 1, positive semidefinite.
//
// Units are those of the inputs (degree, meter, radian or day). Range: finite values, else an error.
// Example: see uncertain_test.go.
func CheckCorr(r [][]float64) error {
	n := len(r)
	bad := func(s string) error { return &BadCorrelationError{s} }
	for i := range r {
		if len(r[i]) != n {
			return bad("is not square")
		}
	}
	for i := 0; i < n; i++ {
		if r[i][i] != 1 {
			return bad("has a diagonal other than 1")
		}
		for j := 0; j < n; j++ {
			if notFinite(r[i][j]) || r[i][j] != r[j][i] {
				return bad("is not symmetric")
			}
		}
	}
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
	}
	for j := 0; j < n; j++ {
		s := r[j][j]
		for k := 0; k < j; k++ {
			s -= l[j][k] * l[j][k]
		}
		if s < -1e-10 {
			return bad("is not positive semidefinite")
		}
		d := 0.0
		if s > 0 {
			d = math.Sqrt(s)
		}
		l[j][j] = d
		for i := j + 1; i < n; i++ {
			t := r[i][j]
			for k := 0; k < j; k++ {
				t -= l[i][k] * l[j][k]
			}
			if d > 1e-12 {
				l[i][j] = t / d
			} else if math.Abs(t) > 1e-10 {
				return bad("is not positive semidefinite")
			}
		}
	}
	return nil
}

// NearLimitWarning returns a warning for the first input whose nominal value is in range and
// whose two-standard-deviation interval leaves the range. A nominal value outside the range
// returns the plain error.
//
// Units are those of the inputs (degree, meter, radian or day). Range: finite values, else an error.
// Example: see uncertain_test.go.
func NearLimitWarning(x, std []float64, inputs []Input) (*Warning, error) {
	for i, v := range x {
		if !(v >= inputs[i].Lo && v <= inputs[i].Hi) {
			return nil, &InvalidInputError{inputs[i].Name, "is outside its range"}
		}
	}
	for i, v := range x {
		if std[i] > 0 && (v-2*std[i] < inputs[i].Lo || v+2*std[i] > inputs[i].Hi) {
			return &Warning{NearLimit, inputs[i].Name}, nil
		}
	}
	return nil, nil
}

// Sigma returns the standard deviation of one output from its gradient. A nil corr is the
// identity. With strict, a non-finite gradient entry makes the output unavailable even for an
// exact input.
//
// Units are those of the inputs (degree, meter, radian or day). Range: finite values, else an error.
// Example: see uncertain_test.go.
func Sigma(grad, std []float64, corr [][]float64, inputs []Input, strict bool) (float64, *UnavailableError) {
	for i, g := range grad {
		if notFinite(g) && (strict || std[i] > 0) {
			return 0, &UnavailableError{inputs[i].reason()}
		}
	}
	term := func(i int) float64 {
		if std[i] > 0 {
			return grad[i] * std[i]
		}
		return 0
	}
	v := 0.0
	for i := range grad {
		for j := range grad {
			r := 0.0
			switch {
			case corr != nil:
				r = corr[i][j]
			case i == j:
				r = 1
			}
			if r != 0 {
				v += term(i) * term(j) * r
			}
		}
	}
	if !(v > 0) {
		v = 0
	}
	s := math.Sqrt(v)
	if notFinite(s) {
		return 0, &UnavailableError{"the standard deviation is not finite"}
	}
	return s, nil
}

func unavailable(grad []float64, w *Warning, e *UnavailableError) Field {
	return Field{Propagated{Uncertain{math.NaN(), math.NaN(), w}, grad}, e}
}

// Output builds one output with its gradient.
//
// Units are those of the inputs (degree, meter, radian or day). Range: finite values, else an error.
// Example: see uncertain_test.go.
func Output(value float64, grad, std []float64, corr [][]float64, inputs []Input, w *Warning, strict bool) Field {
	s, err := Sigma(grad, std, corr, inputs, strict)
	if err != nil {
		return unavailable(grad, w, err)
	}
	return Field{Propagated{Uncertain{value, s, w}, grad}, nil}
}

// FirstError returns the error of the first field when no field is available, else nil.
//
// Units are those of the inputs (degree, meter, radian or day). Range: finite values, else an error.
// Example: see uncertain_test.go.
func FirstError(fields ...Field) error {
	for _, f := range fields {
		if f.Err == nil {
			return nil
		}
	}
	if len(fields) == 0 {
		return &UnavailableError{"no output"}
	}
	return fields[0].Err
}

// Seam is a place where a formula changes branch. Sides holds the complete gradient of each
// branch. Near is true when the input is within two standard deviations of the branch
// quantity. Step is the runtime jump of the output across the seam (0 for a corner).
type Seam struct {
	Input string
	Near  bool
	Step  float64
	Sides [][]float64
}

// Propagate computes one output. For near seams it compares every combination of complete
// side gradients (one side from each near seam), takes the one with the largest standard
// deviation u, and returns u + s, where s is the largest step. A step above 0.01 u makes the
// output unavailable. With no near seam it is Output on grad.
//
// Units are those of the inputs (degree, meter, radian or day). Range: finite values, else an error.
// Example: see uncertain_test.go.
func Propagate(value float64, grad, std []float64, corr [][]float64, inputs []Input, seams []Seam, w *Warning, strict bool) Field {
	var near []Seam
	step := 0.0
	for _, s := range seams {
		if s.Near && len(s.Sides) > 0 {
			near = append(near, s)
			step = math.Max(step, s.Step)
		}
	}
	if len(near) == 0 {
		return Output(value, grad, std, corr, inputs, w, strict)
	}
	var best []float64
	bestU := -1.0
	var firstErr *UnavailableError
	idx := make([]int, len(near))
	for {
		g := make([]float64, len(grad))
		for k, s := range near {
			copy(g, s.Sides[idx[k]])
		}
		if u, err := Sigma(g, std, corr, inputs, strict); err != nil {
			if firstErr == nil {
				firstErr = err
			}
		} else if u > bestU {
			best, bestU = g, u
		}
		k := 0
		for ; k < len(near); k++ {
			idx[k]++
			if idx[k] < len(near[k].Sides) {
				break
			}
			idx[k] = 0
		}
		if k == len(near) {
			break
		}
	}
	if best == nil {
		return unavailable(grad, w, firstErr)
	}
	if step > 0.01*bestU {
		return unavailable(grad, w, &UnavailableError{near[0].Input + " jumps within 2 standard deviations"})
	}
	if bestU > 0 {
		f := (bestU + step) / bestU
		for i := range best {
			best[i] *= f
		}
	}
	if w == nil {
		w = &Warning{NearLimit, near[0].Input}
	}
	return Output(value, best, std, corr, inputs, w, strict)
}

// nearLimitOnly returns the near-limit warning of NearLimitWarning. A range error gives no warning:
// the plain call has already checked the ranges.
func nearLimitOnly(x, std []float64, inputs []Input) *Warning {
	w, err := NearLimitWarning(x, std, inputs)
	if err != nil {
		return nil
	}
	return w
}

// sigmaOrZero returns the Sigma value, or 0 when Sigma reports an unavailable gradient.
func sigmaOrZero(grad, std []float64, corr [][]float64, inputs []Input, strict bool) float64 {
	s, err := Sigma(grad, std, corr, inputs, strict)
	if err != nil {
		return 0
	}
	return s
}
