package sky

import "math"

// Uncertain forms of the sidereal time, precession, galactic, phase angle, bright limb and
// two-body apsis functions (second half of the missing Go forms). The value is the plain result
// (same bits); the gradient is exact forward-mode. Every formula is smooth: the wrap of an angle
// to [0, 2 pi) changes a value by a whole turn and no derivative. The apsis time has a seam.

// GalacticU holds the two outputs of EquatorialToGalacticU.
type GalacticU struct{ Longitude, Latitude Field }

var (
	jdUt1In = Input{"jd_ut1", J2000 - JDSpan, J2000 + JDSpan}
	posIn   = func(n string) Input { return Input{n, 0, math.Inf(1)} }
)

const (
	galPoleRaDeg  = 192.859_48
	galPoleDecDeg = 27.128_25
	galNcpLonDeg  = 122.931_92
)

func precessDual(ra, dec, from, to dual) (ra2, dec2 dual) {
	t0 := dualCenturies(from)
	t := dualCenturies(to).sub(t0)
	base := t0.scale(-0.000_139).addc(1.396_56).mul(t0).addc(2_306.218_1)
	zeta := t.scale(0.017_998).add(t0.scale(-0.000_344).addc(0.301_88)).mul(t).add(base).mul(t).scale(arcsec)
	z := t.scale(0.018_203).add(t0.scale(0.000_066).addc(1.094_68)).mul(t).add(base).mul(t).scale(arcsec)
	thetaBase := t0.scale(-0.000_217).addc(-0.853_30).mul(t0).addc(2_004.310_9)
	theta := t.scale(-0.041_833).sub(t0.scale(0.000_217).addc(0.426_65)).mul(t).add(thetaBase).mul(t).scale(arcsec)
	sd, cd := dec.sin(), dec.cos()
	a := ra.add(zeta)
	x1, y1, z1 := cd.mul(a.cos()), cd.mul(a.sin()), sd
	st, ct := theta.sin(), theta.cos()
	x2, z2 := ct.mul(x1).sub(st.mul(z1)), st.mul(x1).add(ct.mul(z1))
	sz, cz := z.sin(), z.cos()
	x3 := cz.mul(x2).sub(sz.mul(y1))
	y3 := sz.mul(x2).add(cz.mul(y1))
	return y3.atan2(x3), z2.atan2(x3.hypot(y3))
}

var (
	gmstSpec = oneOut(func(x []float64) (float64, error) { return GreenwichMeanSiderealTime(x[0]) },
		func(d []dual) dual { return gmstDual(d[0]) }, []Input{jdUt1In})

	gastSpec = oneOut(func(x []float64) (float64, error) { return GreenwichApparentSiderealTime(x[0], x[1]) },
		func(d []dual) dual {
			dpsi, deps := nutationDual(d[1])
			eps := meanObliquityDual(d[1]).add(deps)
			return gmstDual(d[0]).add(dpsi.mul(eps.cos()))
		}, []Input{jdUt1In, jdTtIn})

	precessSpec = twoOut(func(x []float64) (float64, float64, error) {
		r, err := PrecessEquatorial(x[0], x[1], x[2], x[3])
		return r.RightAscension, r.Declination, err
	}, func(d []dual) (dual, dual) { return precessDual(d[0], d[1], d[2], d[3]) },
		[]Input{
			anyIn("right_ascension"), latIn("declination"),
			{"jd_tt_from", J2000 - JDSpan, J2000 + JDSpan},
			{"jd_tt_to", J2000 - JDSpan, J2000 + JDSpan},
		})

	equatorialToGalacticSpec = twoOut(func(x []float64) (float64, float64, error) {
		r, err := EquatorialToGalactic(x[0], x[1])
		return r.Longitude, r.Latitude, err
	}, func(d []dual) (dual, dual) {
		ap, dp := degToRad(galPoleRaDeg), degToRad(galPoleDecDeg)
		sd, cd := d[1].sin(), d[1].cos()
		da := d[0].addc(-ap)
		x1, y1, z1 := cd.mul(da.cos()), cd.mul(da.sin()), sd
		sp, cp := math.Sin(dp), math.Cos(dp)
		x2 := x1.scale(sp).sub(z1.scale(cp))
		z2 := x1.scale(cp).add(z1.scale(sp))
		return y1.atan2(x2.neg()).neg().addc(degToRad(galNcpLonDeg)), z2.atan2(x2.hypot(y1))
	}, []Input{anyIn("right_ascension"), latIn("declination")})

	galacticToEquatorialSpec = twoOut(func(x []float64) (float64, float64, error) {
		r, err := GalacticToEquatorial(x[0], x[1])
		return r.RightAscension, r.Declination, err
	}, func(d []dual) (dual, dual) {
		ap, dp := degToRad(galPoleRaDeg), degToRad(galPoleDecDeg)
		phi := d[0].neg().addc(degToRad(galNcpLonDeg))
		sb, cb := d[1].sin(), d[1].cos()
		x2, y2, z2 := cb.mul(phi.cos()).neg(), cb.mul(phi.sin()), sb
		sp, cp := math.Sin(dp), math.Cos(dp)
		x1 := x2.scale(sp).add(z2.scale(cp))
		z1 := z2.scale(sp).sub(x2.scale(cp))
		sa, ca := math.Sin(ap), math.Cos(ap)
		x := x1.scale(ca).sub(y2.scale(sa))
		y := x1.scale(sa).add(y2.scale(ca))
		return y.atan2(x), z1.atan2(x.hypot(y))
	}, []Input{anyIn("longitude"), latIn("latitude")})

	phaseAngleSpec = oneOut(func(x []float64) (float64, error) { return PhaseAngle(x[0], x[1], x[2]) },
		func(d []dual) dual {
			return d[1].mul(d[0].sin()).atan2(d[2].sub(d[1].mul(d[0].cos())))
		}, []Input{{"elongation", 0, math.Pi}, posIn("sun_distance_km"), posIn("moon_distance_km")})

	brightLimbSpec = oneOut(func(x []float64) (float64, error) { return BrightLimbAngle(x[0], x[1], x[2], x[3]) },
		func(d []dual) dual {
			da := d[0].sub(d[2])
			s0, c0, s, c := d[1].sin(), d[1].cos(), d[3].sin(), d[3].cos()
			sa, ca := da.sin(), da.cos()
			return c0.mul(sa).atan2(s0.mul(c).sub(c0.mul(s).mul(ca)))
		}, []Input{anyIn("sun_right_ascension"), latIn("sun_declination"), anyIn("moon_right_ascension"), latIn("moon_declination")})
)

// GreenwichMeanSiderealTimeU is GreenwichMeanSiderealTime with one Measured per input in plain-call order. The input is a UT1 Julian day.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func GreenwichMeanSiderealTimeU(jdUt1 Measured) (Uncertain, error) {
	return oneU(gmstSpec, []Measured{jdUt1})
}

// GreenwichMeanSiderealTimePropagate is the slice form of GreenwichMeanSiderealTimeU with a correlation matrix and the full gradient.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func GreenwichMeanSiderealTimePropagate(x, u []float64, corr [][]float64) (Propagated, error) {
	return oneP(gmstSpec, x, u, corr)
}

// GreenwichApparentSiderealTimeU is GreenwichApparentSiderealTime with one Measured per input in plain-call order. The inputs are a UT1 and a TT Julian day.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func GreenwichApparentSiderealTimeU(jdUt1, jdTt Measured) (Uncertain, error) {
	return oneU(gastSpec, []Measured{jdUt1, jdTt})
}

// GreenwichApparentSiderealTimePropagate is the slice form of GreenwichApparentSiderealTimeU with a correlation matrix and the full gradient.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func GreenwichApparentSiderealTimePropagate(x, u []float64, corr [][]float64) (Propagated, error) {
	return oneP(gastSpec, x, u, corr)
}

// PrecessEquatorialU is PrecessEquatorial with one Measured per input in plain-call order. The angles are radians, the epochs TT Julian days.
// The error is not nil only when both outputs are unavailable.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func PrecessEquatorialU(rightAscension, declination, jdTtFrom, jdTtTo Measured) (EquatorialU, error) {
	a, b, err := two(precessSpec, []Measured{rightAscension, declination, jdTtFrom, jdTtTo}, nil, false)
	return EquatorialU{a, b}, err
}

// PrecessEquatorialPropagate is the slice form of PrecessEquatorialU with a correlation matrix and the full gradients.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func PrecessEquatorialPropagate(x, u []float64, corr [][]float64) (EquatorialU, error) {
	a, b, err := twoP(precessSpec, x, u, corr)
	return EquatorialU{a, b}, err
}

// EquatorialToGalacticU is EquatorialToGalactic with one Measured per input in plain-call order. All inputs are radians.
// The error is not nil only when both outputs are unavailable.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func EquatorialToGalacticU(rightAscension, declination Measured) (GalacticU, error) {
	a, b, err := two(equatorialToGalacticSpec, []Measured{rightAscension, declination}, nil, false)
	return GalacticU{a, b}, err
}

// EquatorialToGalacticPropagate is the slice form of EquatorialToGalacticU with a correlation matrix and the full gradients.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func EquatorialToGalacticPropagate(x, u []float64, corr [][]float64) (GalacticU, error) {
	a, b, err := twoP(equatorialToGalacticSpec, x, u, corr)
	return GalacticU{a, b}, err
}

// GalacticToEquatorialU is GalacticToEquatorial with one Measured per input in plain-call order. All inputs are radians.
// The error is not nil only when both outputs are unavailable.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func GalacticToEquatorialU(longitude, latitude Measured) (EquatorialU, error) {
	a, b, err := two(galacticToEquatorialSpec, []Measured{longitude, latitude}, nil, false)
	return EquatorialU{a, b}, err
}

// GalacticToEquatorialPropagate is the slice form of GalacticToEquatorialU with a correlation matrix and the full gradients.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func GalacticToEquatorialPropagate(x, u []float64, corr [][]float64) (EquatorialU, error) {
	a, b, err := twoP(galacticToEquatorialSpec, x, u, corr)
	return EquatorialU{a, b}, err
}

// PhaseAngleU is PhaseAngle with one Measured per input in plain-call order. The elongation is radians, the distances kilometers.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func PhaseAngleU(elongation, sunDistanceKm, moonDistanceKm Measured) (Uncertain, error) {
	return oneU(phaseAngleSpec, []Measured{elongation, sunDistanceKm, moonDistanceKm})
}

// PhaseAnglePropagate is the slice form of PhaseAngleU with a correlation matrix and the full gradient.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func PhaseAnglePropagate(x, u []float64, corr [][]float64) (Propagated, error) {
	return oneP(phaseAngleSpec, x, u, corr)
}

// BrightLimbAngleU is BrightLimbAngle with one Measured per input in plain-call order. All inputs are radians.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func BrightLimbAngleU(sunRightAscension, sunDeclination, moonRightAscension, moonDeclination Measured) (Uncertain, error) {
	return oneU(brightLimbSpec, []Measured{sunRightAscension, sunDeclination, moonRightAscension, moonDeclination})
}

// BrightLimbAnglePropagate is the slice form of BrightLimbAngleU with a correlation matrix and the full gradient.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func BrightLimbAnglePropagate(x, u []float64, corr [][]float64) (Propagated, error) {
	return oneP(brightLimbSpec, x, u, corr)
}

// OrbitU holds the elements of an Orbit as measured numbers, for NextApsisKeplerU.
type OrbitU struct{ EpochJdTt, MeanAnomaly, MeanMotion, SemiMajorAxis, Eccentricity Measured }

// ApsisEventU is the result of NextApsisKeplerU: each output is available or has an error.
type ApsisEventU struct{ JdTt, Distance Field }

var apsisIn = []Input{
	{"jd_tt", J2000 - JDSpan, J2000 + JDSpan},
	{"epoch_jd_tt", J2000 - JDSpan, J2000 + JDSpan},
	{"mean_anomaly", math.Inf(-1), math.Inf(1)},
	{"mean_motion", 0, math.Inf(1)},
	{"semi_major_axis", 0, math.Inf(1)},
	{"eccentricity", 0, 1},
}

func runApsis(apsis Apsis, m []Measured, corr [][]float64, strict bool) (ApsisEventU, error) {
	x, u := make([]float64, 6), make([]float64, 6)
	for i, v := range m {
		x[i], u[i] = v.Value, v.StdDev
	}
	if err := CheckStd(u, apsisIn); err != nil {
		return ApsisEventU{}, err
	}
	if corr != nil {
		if len(corr) != 6 {
			return ApsisEventU{}, &BadCorrelationError{"is not square"}
		}
		if err := CheckCorr(corr); err != nil {
			return ApsisEventU{}, err
		}
	}
	jd, ep, m0, n, a, e := x[0], x[1], x[2], x[3], x[4], x[5]
	plain, err := NextApsisKepler(jd, apsis, Orbit{EpochJdTt: ep, MeanAnomaly: m0, MeanMotion: n, SemiMajorAxis: a, Eccentricity: e})
	if err != nil {
		return ApsisEventU{}, err
	}
	target, factor, dfactor := 0.0, 1.0-e, -1.0
	if apsis == Aphelion {
		target, factor, dfactor = math.Pi, 1.0+e, 1.0
	}
	warning := nearLimitOnly(x, u, apsisIn)
	timeField := apsisTime(plain.JdTt, x, target, u, corr, warning, strict)
	dist := Output(plain.Distance, []float64{0, 0, 0, 0, factor, a * dfactor}, u, corr, apsisIn, warning, strict)
	return ApsisEventU{timeField, dist}, nil
}

// apsisTime builds the time output, with the seam rule of the Rust core.
func apsisTime(value float64, x []float64, target float64, u []float64, corr [][]float64, warning *Warning, strict bool) Field {
	jd, ep, m0, n := x[0], x[1], x[2], x[3]
	dt := jd - ep
	w := wrapTau(target - wrapTau(m0+n*dt))
	timeGrad := func(w float64) []float64 {
		return []float64{0, 1, -1 / n, -dt/n - w/(n*n), 0, 0}
	}
	grad := timeGrad(w)
	timeWarning := warning
	// SEAM: the time jumps by one period where the mean anomaly passes the apsis.
	nowSd, uerr := Sigma([]float64{n, -n, 1, dt, 0, 0}, u, corr, apsisIn, false)
	if uerr != nil {
		nowSd = 0
	}
	fromSeam := wrapTau(m0 + n*dt - target)
	if near := math.Min(fromSeam, 2*math.Pi-fromSeam); nowSd > 0 && near <= 2*nowSd {
		w2 := w + 2*math.Pi
		if w > math.Pi {
			w2 = w - 2*math.Pi
		}
		g1, g2 := timeGrad(w), timeGrad(w2)
		s1 := sigmaOrZero(g1, u, corr, apsisIn, strict)
		s2 := sigmaOrZero(g2, u, corr, apsisIn, strict)
		best, big := g1, s1
		if s2 > s1 {
			best, big = g2, s2
		}
		step := 2 * math.Pi / n
		if step > 0.01*big {
			return unavailable(grad, timeWarning, &UnavailableError{"the time jumps by one orbital period within 2 standard deviations of the apsis"})
		}
		k := (big + step) / big
		grad = make([]float64, 6)
		for i, g := range best {
			grad[i] = g * k
		}
		if warning == nil {
			timeWarning = &Warning{NearLimit, "mean_anomaly"}
		}
	}
	return Output(value, grad, u, corr, apsisIn, timeWarning, strict)
}

// NextApsisKeplerU is NextApsisKepler with a measured time and measured orbit elements. The apsis stays plain.
// The time is unavailable where it jumps by one period within 2 standard deviations of the apsis.
// The error is not nil only when an input is invalid.
//
// Units are radians, julian days and au as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func NextApsisKeplerU(jdTt Measured, apsis Apsis, orbit OrbitU) (ApsisEventU, error) {
	return runApsis(apsis, []Measured{jdTt, orbit.EpochJdTt, orbit.MeanAnomaly, orbit.MeanMotion, orbit.SemiMajorAxis, orbit.Eccentricity}, nil, false)
}

// NextApsisKeplerPropagate is the slice form of NextApsisKeplerU: x and u are in the order jd_tt, epoch_jd_tt, mean_anomaly, mean_motion, semi_major_axis, eccentricity; corr is optional; each output has its full gradient.
//
// Units are radians, julian days and au as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func NextApsisKeplerPropagate(apsis Apsis, x, u []float64, corr [][]float64) (ApsisEventU, error) {
	m, err := measuredFrom(x, u, 6)
	if err != nil {
		return ApsisEventU{}, err
	}
	return runApsis(apsis, m, corr, true)
}
