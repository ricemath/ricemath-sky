package sky

import "math"

// addc adds a constant.
func (a dual) addc(k float64) dual { return a.chain(1, a.v+k) }

// divc divides by a constant.
func (a dual) divc(k float64) dual { return a.chain(1/k, a.v/k) }

// rad converts degrees to radians; the whole turns are removed from the value only.
func (a dual) rad() dual { return a.chain(math.Pi/180, degToRad(a.v)) }

func (a dual) inv() dual { return a.chain(-1/a.v/a.v, 1/a.v) }

func dualCenturies(jd dual) dual { return jd.addc(-J2000).divc(DaysPerJulianCentury) }

func meanObliquityDual(jd dual) dual {
	t := dualCenturies(jd)
	p := t.scale(0.001_813).addc(-0.000_59).mul(t).addc(-46.815_0).mul(t).addc(84_381.448)
	return p.scale(arcsec)
}

func nutationDual(jd dual) (dpsi, deps dual) {
	t := dualCenturies(jd)
	omega := t.divc(450_000.0).addc(0.002_070_8).mul(t).addc(-1_934.136_261).mul(t).addc(125.044_52).rad()
	sun := t.scale(36_000.769_8).addc(280.466_5).rad()
	moon := t.scale(481_267.881_3).addc(218.316_5).rad()
	dpsi := omega.sin().scale(-17.20).add(sun.scale(2).sin().scale(-1.32)).
		add(moon.scale(2).sin().scale(-0.23)).add(omega.scale(2).sin().scale(0.21))
	deps := omega.cos().scale(9.20).add(sun.scale(2).cos().scale(0.57)).
		add(moon.scale(2).cos().scale(0.10)).add(omega.scale(2).cos().scale(-0.09))
	return dpsi.scale(arcsec), deps.scale(arcsec)
}

func eclEqDual(l, b, e dual) (ra, dec dual) {
	sl, cl, sb, cb, se, ce := l.sin(), l.cos(), b.sin(), b.cos(), e.sin(), e.cos()
	x := cb.mul(cl)
	y := cb.mul(sl).mul(ce).sub(sb.mul(se))
	z := sb.mul(ce).add(cb.mul(se).mul(sl))
	return y.atan2(x), z.atan2(x.hypot(y))
}

func eqHorDual(h, d, p dual) (az, alt dual) {
	sh, ch, sd, cd, sp, cp := h.sin(), h.cos(), d.sin(), d.cos(), p.sin(), p.cos()
	x := sd.mul(cp).sub(cd.mul(sp).mul(ch))
	y := cd.mul(sh).neg()
	z := sp.mul(sd).add(cp.mul(cd).mul(ch))
	return y.atan2(x), z.atan2(x.hypot(y))
}

func gmstDual(jd dual) dual {
	d := jd.addc(-J2000)
	t := d.divc(DaysPerJulianCentury)
	frac := d.addc(-math.Floor(d.v))
	theta := frac.scale(360).addc(280.460_618_37).add(d.scale(0.985_647_366_29)).
		add(t.mul(t).mul(t.divc(38_710_000.0).scale(-1).addc(0.000_387_933)))
	return theta.rad()
}

func sunPositionDual(jd dual) [5]dual {
	t := dualCenturies(jd)
	t2 := t.mul(t)
	l0 := t.scale(36_000.769_83).add(t2.scale(0.000_303_2)).addc(280.466_46)
	m := t.scale(35_999.050_29).sub(t2.scale(0.000_153_7)).addc(357.529_11)
	e := t.scale(-0.000_042_037).sub(t2.scale(0.000_000_126_7)).addc(0.016_708_634)
	mRad := m.rad()
	c := t.scale(-0.004_817).sub(t2.scale(0.000_014)).addc(1.914_602).mul(mRad.sin()).
		add(t.scale(-0.000_101).addc(0.019_993).mul(mRad.scale(2).sin()).add(mRad.scale(3).sin().scale(0.000_289)))
	trueDeg := l0.add(c)
	anomaly := mRad.add(c.scale(math.Pi / 180))
	den := e.mul(anomaly.cos()).addc(1)
	distance := e.mul(e).neg().addc(1).mul(den.inv()).scale(1.000_001_018)
	omega := t.scale(-1_934.136).addc(125.04).rad()
	apparent := trueDeg.addc(-0.005_69).sub(omega.sin().scale(0.004_78)).rad()
	obliquity := meanObliquityDual(jd).add(omega.cos().scale(0.002_56).rad())
	ra, dec := eclEqDual(apparent, dualConst(0, len(jd.g)), obliquity)
	return [5]dual{trueDeg.rad(), apparent, distance, ra, dec}
}

// SunPositionU holds the five outputs of NewSunPositionU.
type SunPositionU struct{ TrueLongitude, ApparentLongitude, Distance, RightAscension, Declination Field }

var sunJdIn = []Input{{"jd_tt", J2000 - JDSpan, J2000 + JDSpan}}

var sunPositionSpec = callSpec{
	inputs: sunJdIn,
	plain: func(x []float64) ([]float64, error) {
		p, err := NewSunPosition(x[0])
		return []float64{p.TrueLongitude, p.ApparentLongitude, p.Distance, p.RightAscension, p.Declination}, err
	},
	grads: func(x, _ []float64, w *Warning) ([][]float64, *Warning, *UnavailableError) {
		d := sunPositionDual(dualVar(x[0], 0, 1))
		return [][]float64{d[0].g, d[1].g, d[2].g, d[3].g, d[4].g}, w, nil
	},
}

func sunPositionOut(f []Field, err error) (SunPositionU, error) {
	if err != nil {
		return SunPositionU{}, err
	}
	return SunPositionU{f[0], f[1], f[2], f[3], f[4]}, FirstError(f...)
}

// NewSunPositionU is NewSunPosition with a Measured TT Julian day (standard deviation in days).
// The error is not nil only when every output is unavailable.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func NewSunPositionU(jdTt Measured) (SunPositionU, error) {
	return sunPositionOut(runCall(sunPositionSpec, []Measured{jdTt}, nil, false))
}

// NewSunPositionPropagate is the slice form with a correlation matrix and the gradients.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func NewSunPositionPropagate(x, u []float64, corr [][]float64) (SunPositionU, error) {
	m, err := measuredFrom(x, u, 1)
	if err != nil {
		return SunPositionU{}, err
	}
	return sunPositionOut(runCall(sunPositionSpec, m, corr, true))
}

var equationOfTimeSpec = callSpec{
	inputs: sunJdIn,
	plain: func(x []float64) ([]float64, error) {
		v, err := EquationOfTime(x[0])
		return []float64{v}, err
	},
	grads: func(x, _ []float64, w *Warning) ([][]float64, *Warning, *UnavailableError) {
		jd := dualVar(x[0], 0, 1)
		t := dualCenturies(jd)
		l0 := t.scale(36_000.769_83).add(t.mul(t).scale(0.000_303_2)).addc(280.466_46).rad()
		ra := sunPositionDual(jd)[3]
		dpsi, deps := nutationDual(jd)
		eps := meanObliquityDual(jd).add(deps)
		return [][]float64{l0.addc(-degToRad(0.005_718_3)).sub(ra).add(dpsi.mul(eps.cos())).g}, w, nil
	},
}

// EquationOfTimeU is EquationOfTime with a Measured TT Julian day.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func EquationOfTimeU(jdTt Measured) (Uncertain, error) {
	return oneU(equationOfTimeSpec, []Measured{jdTt})
}

// EquationOfTimePropagate is the slice form with a correlation matrix and the gradient.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func EquationOfTimePropagate(x, u []float64, corr [][]float64) (Propagated, error) {
	return oneP(equationOfTimeSpec, x, u, corr)
}

var sunHaIn = []Input{
	{"jd_ut1", J2000 - JDSpan, J2000 + JDSpan},
	{"delta_t", -1e6, 1e6},
	{"longitude", math.Inf(-1), math.Inf(1)},
}

var sunHorIn = []Input{sunHaIn[0], sunHaIn[1], {"latitude", -math.Pi / 2, math.Pi / 2}, sunHaIn[2]}

// sunHourAngleDual is the local hour angle and the declination of the Sun.
func sunHourAngleDual(j, dt, lon dual) (h, dec dual) {
	tt := j.add(dt.divc(SecondsPerDay))
	sun := sunPositionDual(tt)
	dpsi, deps := nutationDual(tt)
	eps := meanObliquityDual(tt).add(deps)
	gast := gmstDual(j).add(dpsi.mul(eps.cos()))
	return gast.add(lon).sub(sun[3]), sun[4]
}

var sunHourAngleSpec = callSpec{
	inputs: sunHaIn,
	plain: func(x []float64) ([]float64, error) {
		v, err := SunHourAngle(x[0], x[1], x[2])
		return []float64{v}, err
	},
	grads: func(x, _ []float64, w *Warning) ([][]float64, *Warning, *UnavailableError) {
		d := dualInputs(x)
		h, _ := sunHourAngleDual(d[0], d[1], d[2])
		return [][]float64{h.g}, w, nil
	},
}

// SunHourAngleU is SunHourAngle with one Measured per input (jdUt1 days, deltaT seconds,
// longitude radians).
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func SunHourAngleU(jdUt1, deltaT, longitude Measured) (Uncertain, error) {
	return oneU(sunHourAngleSpec, []Measured{jdUt1, deltaT, longitude})
}

// SunHourAnglePropagate is the slice form with a correlation matrix and the gradient.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func SunHourAnglePropagate(x, u []float64, corr [][]float64) (Propagated, error) {
	return oneP(sunHourAngleSpec, x, u, corr)
}

// HorizontalU holds the two outputs of the horizontal U calls.
type HorizontalU struct{ Azimuth, Altitude Field }

var sunHorizontalSpec = callSpec{
	inputs: sunHorIn,
	plain: func(x []float64) ([]float64, error) {
		q, err := SunHorizontal(x[0], x[1], x[2], x[3])
		return []float64{q.Azimuth, q.Altitude}, err
	},
	grads: func(x, _ []float64, w *Warning) ([][]float64, *Warning, *UnavailableError) {
		d := dualInputs(x)
		ha, dec := sunHourAngleDual(d[0], d[1], d[3])
		az, alt := eqHorDual(ha, dec, d[2])
		return [][]float64{az.g, alt.g}, w, nil
	},
}

// SunHorizontalU is SunHorizontal with one Measured per input. The error is not nil only when
// both outputs are unavailable.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func SunHorizontalU(jdUt1, deltaT, latitude, longitude Measured) (HorizontalU, error) {
	a, b, err := two(sunHorizontalSpec, []Measured{jdUt1, deltaT, latitude, longitude}, nil, false)
	return HorizontalU{a, b}, err
}

// SunHorizontalPropagate is the slice form with a correlation matrix and the gradients.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func SunHorizontalPropagate(x, u []float64, corr [][]float64) (HorizontalU, error) {
	a, b, err := twoP(sunHorizontalSpec, x, u, corr)
	return HorizontalU{a, b}, err
}
