package sky

import "math"

// startOnly builds the output of an event found from a start day: the start only selects the
// event, so the slope is 0. The output is unavailable when the selected event changes within
// 2 standard deviations of the start day.
func startOnly(event, eventJd float64, plain func(t float64) (float64, bool), start float64, m []Measured, corr [][]float64, strict bool) (Uncertain, error) {
	x, u := []float64{m[0].Value}, []float64{m[0].StdDev}
	if err := CheckStd(u, sunJdIn); err != nil {
		return Uncertain{}, err
	}
	if corr != nil {
		if len(corr) != 1 {
			return Uncertain{}, &BadCorrelationError{"is not square"}
		}
		if err := CheckCorr(corr); err != nil {
			return Uncertain{}, err
		}
	}
	w, _ := NearLimitWarning(x, u, sunJdIn)
	f := Output(event, []float64{0}, u, corr, sunJdIn, w, strict)
	if f.Err != nil {
		return Uncertain{}, f.Err
	}
	if s, err := Sigma([]float64{1}, u, corr, sunJdIn, false); err == nil && s > 0 {
		moved := func(d float64) bool {
			t, ok := plain(start + d)
			return ok && math.Abs(t-eventJd) > 1e-3
		}
		if moved(-2*s) || moved(2*s) {
			return Uncertain{}, &UnavailableError{"the selected event changes within 2 standard deviations of the start day"}
		}
	}
	return f.Propagated.Output, nil
}

// MoonApsisU is NextMoonApsis with an uncertain time and distance.
type MoonApsisU struct {
	Perigee        bool
	JdTt, Distance Uncertain
}

// MoonNodeU is NextMoonNode with an uncertain time.
type MoonNodeU struct {
	Ascending bool
	JdTt      Uncertain
}

// LunarEclipseU is NextLunarEclipse with uncertain values.
type LunarEclipseU struct {
	Kind                                                  LunarEclipseKind
	JdTt, Separation, UmbralMagnitude, PenumbralMagnitude Uncertain
}

// SolarEclipseU is NextSolarEclipse with uncertain values.
type SolarEclipseU struct {
	Kind               SolarEclipseKind
	JdTt, AxisDistance Uncertain
}

// MoonQuarterU is NextMoonQuarter with an uncertain time.
type MoonQuarterU struct {
	Quarter Quarter
	JdTt    Uncertain
}

// startFunc returns an event time from a start day.
func startTime[T any](f func(float64) (T, error), jd func(T) float64) func(float64) (float64, bool) {
	return func(t float64) (float64, bool) {
		r, err := f(t)
		return jd(r), err == nil
	}
}

func startEvent[T any](f func(float64) (T, error), jd func(T) float64, m Measured, corr [][]float64, strict bool, fields ...func(T) float64) (T, []Uncertain, error) {
	e, err := f(m.Value)
	if err != nil {
		return e, nil, err
	}
	if m.StdDev < 0 || math.IsNaN(m.StdDev) || math.IsInf(m.StdDev, 0) {
		return e, nil, CheckStd([]float64{m.StdDev}, sunJdIn)
	}
	out := make([]Uncertain, len(fields))
	for i, g := range fields {
		out[i], err = startOnly(g(e), jd(e), startTime(f, jd), m.Value, []Measured{m}, corr, strict)
		if err != nil {
			return e, nil, err
		}
	}
	return e, out, nil
}

func startProp[T any](f func(float64) (T, error), jd func(T) float64, x, u []float64, corr [][]float64) (Propagated, error) {
	m, err := measuredFrom(x, u, 1)
	if err != nil {
		return Propagated{}, err
	}
	if err := CheckStd(u, sunJdIn); err != nil {
		return Propagated{}, err
	}
	e, err := f(x[0])
	if err != nil {
		return Propagated{}, err
	}
	o, err := startOnly(jd(e), jd(e), startTime(f, jd), x[0], m, corr, true)
	return Propagated{o, []float64{0}}, err
}

func apsisJd(e MoonApsis) float64 { return e.JdTt }
func nodeJd(e MoonNode) float64   { return e.JdTt }
func lunarJd(e LunarEclipse) float64 {
	return e.JdTt
}
func solarJd(e SolarEclipse) float64 { return e.JdTt }

// NextMoonApsisU is NextMoonApsis with a Measured start day. The error is an UnavailableError
// when the selected apsis changes within 2 standard deviations of the start day.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func NextMoonApsisU(jdTt Measured) (MoonApsisU, error) {
	e, o, err := startEvent(NextMoonApsis, apsisJd, jdTt, nil, false, apsisJd, func(e MoonApsis) float64 { return e.Distance })
	if err != nil {
		return MoonApsisU{}, err
	}
	return MoonApsisU{e.Perigee, o[0], o[1]}, nil
}

// NextMoonApsisPropagate is the slice form for the time of the apsis; the gradient is 0.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func NextMoonApsisPropagate(x, u []float64, corr [][]float64) (Propagated, error) {
	return startProp(NextMoonApsis, apsisJd, x, u, corr)
}

// NextMoonNodeU is NextMoonNode with a Measured start day.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func NextMoonNodeU(jdTt Measured) (MoonNodeU, error) {
	e, o, err := startEvent(NextMoonNode, nodeJd, jdTt, nil, false, nodeJd)
	if err != nil {
		return MoonNodeU{}, err
	}
	return MoonNodeU{e.Ascending, o[0]}, nil
}

// NextMoonNodePropagate is the slice form for the time of the node; the gradient is 0.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func NextMoonNodePropagate(x, u []float64, corr [][]float64) (Propagated, error) {
	return startProp(NextMoonNode, nodeJd, x, u, corr)
}

// NextLunarEclipseU is NextLunarEclipse with a Measured start day.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func NextLunarEclipseU(jdTt Measured) (LunarEclipseU, error) {
	e, o, err := startEvent(NextLunarEclipse, lunarJd, jdTt, nil, false, lunarJd,
		func(e LunarEclipse) float64 { return e.Separation },
		func(e LunarEclipse) float64 { return e.UmbralMagnitude },
		func(e LunarEclipse) float64 { return e.PenumbralMagnitude })
	if err != nil {
		return LunarEclipseU{}, err
	}
	return LunarEclipseU{e.Kind, o[0], o[1], o[2], o[3]}, nil
}

// NextLunarEclipsePropagate is the slice form for the time of the eclipse; the gradient is 0.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func NextLunarEclipsePropagate(x, u []float64, corr [][]float64) (Propagated, error) {
	return startProp(NextLunarEclipse, lunarJd, x, u, corr)
}

// NextSolarEclipseU is NextSolarEclipse with a Measured start day.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func NextSolarEclipseU(jdTt Measured) (SolarEclipseU, error) {
	e, o, err := startEvent(NextSolarEclipse, solarJd, jdTt, nil, false, solarJd,
		func(e SolarEclipse) float64 { return e.AxisDistance })
	if err != nil {
		return SolarEclipseU{}, err
	}
	return SolarEclipseU{e.Kind, o[0], o[1]}, nil
}

// NextSolarEclipsePropagate is the slice form for the time of the eclipse; the gradient is 0.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func NextSolarEclipsePropagate(x, u []float64, corr [][]float64) (Propagated, error) {
	return startProp(NextSolarEclipse, solarJd, x, u, corr)
}

func quarterRun(m Measured, corr [][]float64, strict bool) (MoonQuarter, Propagated, error) {
	u := []float64{m.StdDev}
	if err := CheckStd(u, sunJdIn); err != nil {
		return MoonQuarter{}, Propagated{}, err
	}
	if corr != nil {
		if len(corr) != 1 {
			return MoonQuarter{}, Propagated{}, &BadCorrelationError{"is not square"}
		}
		if err := CheckCorr(corr); err != nil {
			return MoonQuarter{}, Propagated{}, err
		}
	}
	q, err := NextMoonQuarter(m.Value)
	if err != nil {
		return q, Propagated{}, err
	}
	// The root of the longitude difference minus the target: the start day only selects the
	// quarter, so the slope is 0. A slope that is not positive has no single derivative.
	d := moonPositionDual(dualVar(q.JdTt, 0, 1))[4].sub(sunPositionDual(dualVar(q.JdTt, 0, 1))[1])
	g := []float64{math.NaN()}
	if d.g[0] > 0 && !math.IsInf(d.g[0], 0) {
		g[0] = 0
	}
	w, _ := NearLimitWarning([]float64{m.Value}, u, sunJdIn)
	f := Output(q.JdTt, g, u, corr, sunJdIn, w, strict)
	if f.Err != nil {
		return q, Propagated{}, f.Err
	}
	if s, err := Sigma([]float64{-1}, u, corr, sunJdIn, false); err == nil && s > 0 && q.JdTt-m.Value < 2*s {
		return q, Propagated{}, &UnavailableError{"the quarter is within 2 standard deviations of the start day"}
	}
	return q, f.Propagated, nil
}

// NextMoonQuarterU is NextMoonQuarter with a Measured start day.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func NextMoonQuarterU(jdTt Measured) (MoonQuarterU, error) {
	q, p, err := quarterRun(jdTt, nil, false)
	return MoonQuarterU{q.Quarter, p.Output}, err
}

// NextMoonQuarterPropagate is the slice form for the time of the quarter.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func NextMoonQuarterPropagate(x, u []float64, corr [][]float64) (Propagated, error) {
	m, err := measuredFrom(x, u, 1)
	if err != nil {
		return Propagated{}, err
	}
	_, p, err := quarterRun(m[0], corr, true)
	return p, err
}
