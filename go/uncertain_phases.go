package sky

import "math"

func (a dual) asin() dual {
	return a.chain(1/math.Sqrt(1-a.v*a.v), math.Asin(a.v))
}

// moonIlluminationDual returns elongation, phase angle and illuminated fraction with derivatives.
func moonIlluminationDual(jd dual) [3]dual {
	s := sunPositionDual(jd)
	m := moonPositionDual(jd)
	da := m[4].sub(s[1])
	s2, c2 := m[1].sin(), m[1].cos()
	num := c2.mul(da.sin()).hypot(s2)
	elongation := num.atan2(c2.mul(da.cos()))
	sun := s[2].scale(AstronomicalUnitKm)
	phase := sun.mul(elongation.sin()).atan2(m[2].sub(sun.mul(elongation.cos())))
	half := phase.divc(2).cos()
	return [3]dual{elongation, phase, half.mul(half)}
}

// MoonIlluminationU holds the three outputs of NewMoonIlluminationU.
type MoonIlluminationU struct{ Elongation, PhaseAngle, IlluminatedFraction Field }

var moonIlluminationSpec = callSpec{
	inputs: sunJdIn,
	plain: func(x []float64) ([]float64, error) {
		p, err := NewMoonIllumination(x[0])
		return []float64{p.Elongation, p.PhaseAngle, p.IlluminatedFraction}, err
	},
	grads: func(x, _ []float64, w *Warning) ([][]float64, *Warning, *UnavailableError) {
		d := moonIlluminationDual(dualVar(x[0], 0, 1))
		return [][]float64{d[0].g, d[1].g, d[2].g}, w, nil
	},
}

func moonIlluminationOut(f []Field, err error) (MoonIlluminationU, error) {
	if err != nil {
		return MoonIlluminationU{}, err
	}
	return MoonIlluminationU{f[0], f[1], f[2]}, FirstError(f...)
}

// NewMoonIlluminationU is NewMoonIllumination with a Measured TT Julian day. At a lunar latitude
// of 0 with equal longitudes the elongation has no single slope: its output is unavailable when
// the day has a standard deviation.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func NewMoonIlluminationU(jdTt Measured) (MoonIlluminationU, error) {
	return moonIlluminationOut(runCall(moonIlluminationSpec, []Measured{jdTt}, nil, false))
}

// NewMoonIlluminationPropagate is the slice form with a correlation matrix and the gradients.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func NewMoonIlluminationPropagate(x, u []float64, corr [][]float64) (MoonIlluminationU, error) {
	m, err := measuredFrom(x, u, 1)
	if err != nil {
		return MoonIlluminationU{}, err
	}
	return moonIlluminationOut(runCall(moonIlluminationSpec, m, corr, true))
}

// ShadowRadiiU holds the two outputs of LunarShadowRadiiU.
type ShadowRadiiU struct{ Umbra, Penumbra Field }

var lunarShadowRadiiSpec = callSpec{
	inputs: sunJdIn,
	plain: func(x []float64) ([]float64, error) {
		lo, hi, err := LunarShadowRadii(x[0])
		return []float64{lo, hi}, err
	},
	grads: func(x, _ []float64, w *Warning) ([][]float64, *Warning, *UnavailableError) {
		jd := dualVar(x[0], 0, 1)
		s := sunPositionDual(jd)
		mo := moonPositionDual(jd)
		invDist := s[2].inv()
		parallax := mo[3].add(invDist.scale(6378.14 / AstronomicalUnitKm).asin())
		semi := invDist.scale(959.63 * math.Pi / (180.0 * 3600.0))
		return [][]float64{parallax.sub(semi).scale(1.02).g, parallax.add(semi).scale(1.02).g}, w, nil
	},
}

// LunarShadowRadiiU is LunarShadowRadii with a Measured TT Julian day. The error is not nil only
// when both outputs are unavailable.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func LunarShadowRadiiU(jdTt Measured) (ShadowRadiiU, error) {
	a, b, err := two(lunarShadowRadiiSpec, []Measured{jdTt}, nil, false)
	return ShadowRadiiU{a, b}, err
}

// LunarShadowRadiiPropagate is the slice form with a correlation matrix and the gradients.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func LunarShadowRadiiPropagate(x, u []float64, corr [][]float64) (ShadowRadiiU, error) {
	a, b, err := twoP(lunarShadowRadiiSpec, x, u, corr)
	return ShadowRadiiU{a, b}, err
}
