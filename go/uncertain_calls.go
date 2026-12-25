package sky

import "math"

// dual is a value with its partial derivatives (forward mode). Only the gradient is used: the
// value of a call always comes from the plain function.
type dual struct {
	v float64
	g []float64
}

func dualConst(v float64, n int) dual { return dual{v, make([]float64, n)} }

func dualVar(v float64, i, n int) dual {
	d := dualConst(v, n)
	d.g[i] = 1
	return d
}

func (a dual) lin(b dual, ca, cb, v float64) dual {
	g := make([]float64, len(a.g))
	for i := range g {
		g[i] = float64(ca*a.g[i]) + float64(cb*b.g[i])
	}
	return dual{v, g}
}

func (a dual) chain(dv, v float64) dual {
	g := make([]float64, len(a.g))
	for i := range g {
		g[i] = a.g[i] * dv
	}
	return dual{v, g}
}

func (a dual) add(b dual) dual      { return a.lin(b, 1, 1, a.v+b.v) }
func (a dual) sub(b dual) dual      { return a.lin(b, 1, -1, a.v-b.v) }
func (a dual) mul(b dual) dual      { return a.lin(b, b.v, a.v, a.v*b.v) }
func (a dual) scale(k float64) dual { return a.chain(k, a.v*k) }
func (a dual) neg() dual            { return a.chain(-1, -a.v) }
func (a dual) sin() dual            { return a.chain(math.Cos(a.v), math.Sin(a.v)) }
func (a dual) cos() dual            { return a.chain(-math.Sin(a.v), math.Cos(a.v)) }

// atan2 takes a as y.
func (a dual) atan2(x dual) dual {
	h := math.Hypot(x.v, a.v)
	return a.lin(x, x.v/h/h, -a.v/h/h, math.Atan2(a.v, x.v))
}

func (a dual) hypot(y dual) dual {
	h := math.Hypot(a.v, y.v)
	return a.lin(y, a.v/h, y.v/h, h)
}

// callSpec describes one function for the shared runner.
type callSpec struct {
	inputs []Input
	plain  func(x []float64) ([]float64, error)
	// grads returns one gradient per output, and may replace the warning w. It may return an
	// unavailable error that makes every output unavailable.
	grads func(x, u []float64, w *Warning) ([][]float64, *Warning, *UnavailableError)
}

// runCall checks std and corr, calls the plain function, then builds each output Field.
func runCall(s callSpec, m []Measured, corr [][]float64, strict bool) ([]Field, error) {
	n := len(s.inputs)
	x, u := make([]float64, n), make([]float64, n)
	for i, v := range m {
		x[i], u[i] = v.Value, v.StdDev
	}
	if err := CheckStd(u, s.inputs); err != nil {
		return nil, err
	}
	if corr != nil {
		if len(corr) != n {
			return nil, &BadCorrelationError{"is not square"}
		}
		if err := CheckCorr(corr); err != nil {
			return nil, err
		}
	}
	vals, err := s.plain(x)
	if err != nil {
		return nil, err
	}
	w := nearLimitOnly(x, u, s.inputs) // the plain call has already checked the ranges
	gs, w, un := s.grads(x, u, w)
	out := make([]Field, len(vals))
	for k, v := range vals {
		if un != nil {
			out[k] = unavailable(gs[k], w, un)
		} else {
			out[k] = Output(v, gs[k], u, corr, s.inputs, w, strict)
		}
	}
	return out, nil
}

func measuredFrom(x, u []float64, n int) ([]Measured, error) {
	if len(x) != n || len(u) != n {
		return nil, &InvalidInputError{"x", "must have one entry per input"}
	}
	m := make([]Measured, n)
	for i := range x {
		m[i] = Measured{x[i], u[i]}
	}
	return m, nil
}

// one runs a one-output function and returns its Propagated, or the error.
func one(s callSpec, m []Measured, corr [][]float64, strict bool) (Propagated, error) {
	f, err := runCall(s, m, corr, strict)
	if err != nil {
		return Propagated{}, err
	}
	if f[0].Err != nil {
		return Propagated{}, f[0].Err
	}
	return f[0].Propagated, nil
}

func oneU(s callSpec, m []Measured) (Uncertain, error) {
	p, err := one(s, m, nil, false)
	return p.Output, err
}

func oneP(s callSpec, x, u []float64, corr [][]float64) (Propagated, error) {
	m, err := measuredFrom(x, u, len(s.inputs))
	if err != nil {
		return Propagated{}, err
	}
	return one(s, m, corr, true)
}

// two runs a two-output function. The error is not nil only when both outputs are unavailable.
func two(s callSpec, m []Measured, corr [][]float64, strict bool) (first, second Field, err error) {
	f, err := runCall(s, m, corr, strict)
	if err != nil {
		return Field{}, Field{}, err
	}
	return f[0], f[1], FirstError(f[0], f[1])
}

func twoP(s callSpec, x, u []float64, corr [][]float64) (first, second Field, err error) {
	m, err := measuredFrom(x, u, len(s.inputs))
	if err != nil {
		return Field{}, Field{}, err
	}
	return two(s, m, corr, true)
}

// linearSpec returns a spec of a one-output function with a constant gradient.
func linearSpec(inputs []Input, plain func(x []float64) (float64, error), g []float64) callSpec {
	return callSpec{
		inputs: inputs,
		plain: func(x []float64) ([]float64, error) {
			v, err := plain(x)
			return []float64{v}, err
		},
		grads: func(_, _ []float64, w *Warning) ([][]float64, *Warning, *UnavailableError) {
			return [][]float64{g}, w, nil
		},
	}
}
