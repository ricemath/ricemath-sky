package sky

import "math"

type moonDualArgs struct {
	mean, elongation, solar, lunar, node, add1, add2, add3, ecc dual
}

// moonPolyDual is an argument in degrees with its derivative; the value keeps the turns removed.
func moonPolyDual(t dual, c0, c1, c2, c3, c4 float64) dual {
	p := t.scale(c4).addc(c3).mul(t).addc(c2).mul(t).addc(c1).mul(t).addc(c0)
	p.v = reduceDegrees(p.v)
	return p
}

func moonLinDual(t dual, a, b float64) dual {
	p := t.scale(b).addc(a)
	p.v = reduceDegrees(p.v)
	return p
}

func newMoonDualArgs(t dual) moonDualArgs {
	return moonDualArgs{
		mean:       moonPolyDual(t, 218.3164477, 481267.88123421, -0.0015786, 1.0/538841.0, -1.0/65194000.0),
		elongation: moonPolyDual(t, 297.8501921, 445267.1114034, -0.0018819, 1.0/545868.0, -1.0/113065000.0),
		solar:      moonPolyDual(t, 357.5291092, 35999.0502909, -0.0001536, 1.0/24490000.0, 0),
		lunar:      moonPolyDual(t, 134.9633964, 477198.8675055, 0.0087414, 1.0/69699.0, -1.0/14712000.0),
		node:       moonPolyDual(t, 93.2720950, 483202.0175233, -0.0036539, -1.0/3526000.0, 1.0/863310000.0),
		add1:       moonLinDual(t, 119.75, 131.849),
		add2:       moonLinDual(t, 53.09, 479264.290),
		add3:       moonLinDual(t, 313.45, 481266.484),
		ecc:        t.scale(-0.0000074).addc(-0.002516).mul(t).addc(1),
	}
}

func (a *moonDualArgs) termAngle(d, m, l, f int) dual {
	return a.elongation.scale(float64(d)).add(a.solar.scale(float64(m))).
		add(a.lunar.scale(float64(l))).add(a.node.scale(float64(f))).rad()
}

func (a *moonDualArgs) weight(solar int) dual {
	w := dualConst(1, len(a.ecc.g))
	for p := max(solar, -solar); p > 0; p-- {
		w = w.mul(a.ecc)
	}
	return w
}

func sinDegDual(x dual) dual { return x.rad().sin() }

// moonPositionDual returns the seven outputs of NewMoonPosition with derivatives.
func moonPositionDual(jd dual) [7]dual {
	n := len(jd.g)
	t := dualCenturies(jd)
	arg := newMoonDualArgs(t)
	ls, ds := dualConst(0, n), dualConst(0, n)
	for _, k := range &moonLongitudeDistance {
		angle := arg.termAngle(k[0], k[1], k[2], k[3])
		w := arg.weight(k[1])
		ls = ls.add(w.mul(angle.sin()).scale(float64(k[4])))
		ds = ds.add(w.mul(angle.cos()).scale(float64(k[5])))
	}
	ls = ls.add(sinDegDual(arg.add1).scale(3958)).add(sinDegDual(arg.mean.sub(arg.node)).scale(1962)).
		add(sinDegDual(arg.add2).scale(318))
	bs := dualConst(0, n)
	for _, k := range &moonLatitude {
		angle := arg.termAngle(k[0], k[1], k[2], k[3])
		bs = bs.add(arg.weight(k[1]).mul(angle.sin()).scale(float64(k[4])))
	}
	mean, node, lunar := arg.mean, arg.node, arg.lunar
	bs = bs.sub(sinDegDual(mean).scale(2235)).add(sinDegDual(arg.add3).scale(382)).
		add(sinDegDual(arg.add1.sub(node)).scale(175)).add(sinDegDual(arg.add1.add(node)).scale(175)).
		add(sinDegDual(mean.sub(lunar)).scale(127)).sub(sinDegDual(mean.add(lunar)).scale(115))
	longitude := mean.add(ls.divc(1_000_000)).rad()
	latitude := bs.divc(1_000_000).rad()
	distance := ds.divc(1000).addc(385000.56)
	ratio := EarthEquatorialRadiusKm / distance.v
	parallax := distance.chain(-ratio/distance.v/math.Sqrt(1-ratio*ratio), math.Asin(ratio))
	dpsi, deps := nutationDual(jd)
	apparent := longitude.add(dpsi)
	ra, dec := eclEqDual(apparent, latitude, meanObliquityDual(jd).add(deps))
	return [7]dual{longitude, latitude, distance, parallax, apparent, ra, dec}
}

// MoonPositionU holds the seven outputs of NewMoonPositionU.
type MoonPositionU struct {
	Longitude, Latitude, Distance, Parallax, ApparentLongitude, RightAscension, Declination Field
}

var moonPositionSpec = callSpec{
	inputs: sunJdIn,
	plain: func(x []float64) ([]float64, error) {
		p, err := NewMoonPosition(x[0])
		return []float64{p.Longitude, p.Latitude, p.Distance, p.Parallax, p.ApparentLongitude, p.RightAscension, p.Declination}, err
	},
	grads: func(x, _ []float64, w *Warning) ([][]float64, *Warning, *UnavailableError) {
		d := moonPositionDual(dualVar(x[0], 0, 1))
		g := make([][]float64, len(d))
		for i := range d {
			g[i] = d[i].g
		}
		return g, w, nil
	},
}

func moonPositionOut(f []Field, err error) (MoonPositionU, error) {
	if err != nil {
		return MoonPositionU{}, err
	}
	return MoonPositionU{f[0], f[1], f[2], f[3], f[4], f[5], f[6]}, FirstError(f...)
}

// NewMoonPositionU is NewMoonPosition with a Measured TT Julian day (standard deviation in days).
// The error is not nil only when every output is unavailable.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func NewMoonPositionU(jdTt Measured) (MoonPositionU, error) {
	return moonPositionOut(runCall(moonPositionSpec, []Measured{jdTt}, nil, false))
}

// NewMoonPositionPropagate is the slice form with a correlation matrix and the gradients.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func NewMoonPositionPropagate(x, u []float64, corr [][]float64) (MoonPositionU, error) {
	m, err := measuredFrom(x, u, 1)
	if err != nil {
		return MoonPositionU{}, err
	}
	return moonPositionOut(runCall(moonPositionSpec, m, corr, true))
}

var moonLocalIn = []Input{
	sunHaIn[0], sunHaIn[1],
	{"latitude", -math.Pi / 2, math.Pi / 2},
	sunHaIn[2],
	{"height_m", -10000, 100000},
}

// moonTopoDual returns the topocentric right ascension, declination and local sidereal time.
func moonTopoDual(x []dual) (ra, dec, siderealTime dual) {
	j, dt, lat, lon, h := x[0], x[1], x[2], x[3], x[4]
	tt := j.add(dt.divc(SecondsPerDay))
	m := moonPositionDual(tt)
	dpsi, deps := nutationDual(tt)
	eps := meanObliquityDual(tt).add(deps)
	lst := gmstDual(j).add(dpsi.mul(eps.cos())).add(lon)
	ra, dec = topoDual(m[5], m[6], m[2], lat, h, lst)
	return ra, dec, lst
}

var moonTopocentricSpec = callSpec{
	inputs: moonLocalIn,
	plain: func(x []float64) ([]float64, error) {
		q, err := MoonTopocentric(x[0], x[1], x[2], x[3], x[4])
		return []float64{q.RightAscension, q.Declination}, err
	},
	grads: func(x, _ []float64, w *Warning) ([][]float64, *Warning, *UnavailableError) {
		ra, dec, _ := moonTopoDual(dualInputs(x))
		return [][]float64{ra.g, dec.g}, w, nil
	},
}

// MoonTopocentricU is MoonTopocentric with one Measured per input in plain-call order. The
// error is not nil only when both outputs are unavailable.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func MoonTopocentricU(jdUt1, deltaT, latitude, longitude, heightM Measured) (EquatorialU, error) {
	a, b, err := two(moonTopocentricSpec, []Measured{jdUt1, deltaT, latitude, longitude, heightM}, nil, false)
	return EquatorialU{a, b}, err
}

// MoonTopocentricPropagate is the slice form with a correlation matrix and the gradients.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func MoonTopocentricPropagate(x, u []float64, corr [][]float64) (EquatorialU, error) {
	a, b, err := twoP(moonTopocentricSpec, x, u, corr)
	return EquatorialU{a, b}, err
}

var moonHorizontalSpec = callSpec{
	inputs: moonLocalIn,
	plain: func(x []float64) ([]float64, error) {
		q, err := MoonHorizontal(x[0], x[1], x[2], x[3], x[4])
		return []float64{q.Azimuth, q.Altitude}, err
	},
	grads: func(x, _ []float64, w *Warning) ([][]float64, *Warning, *UnavailableError) {
		d := dualInputs(x)
		ra, dec, lst := moonTopoDual(d)
		az, alt := eqHorDual(lst.sub(ra), dec, d[2])
		return [][]float64{az.g, alt.g}, w, nil
	},
}

// MoonHorizontalU is MoonHorizontal with one Measured per input in plain-call order. The error
// is not nil only when both outputs are unavailable.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func MoonHorizontalU(jdUt1, deltaT, latitude, longitude, heightM Measured) (HorizontalU, error) {
	a, b, err := two(moonHorizontalSpec, []Measured{jdUt1, deltaT, latitude, longitude, heightM}, nil, false)
	return HorizontalU{a, b}, err
}

// MoonHorizontalPropagate is the slice form with a correlation matrix and the gradients.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func MoonHorizontalPropagate(x, u []float64, corr [][]float64) (HorizontalU, error) {
	a, b, err := twoP(moonHorizontalSpec, x, u, corr)
	return HorizontalU{a, b}, err
}
