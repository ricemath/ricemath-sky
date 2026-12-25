package sky

import "math"

// Uncertain forms of the frame, illumination and separation functions. The value is the plain
// result (same bits); the gradient is exact forward-mode. Every formula is smooth: the wrap of an
// angle to [0, 2 pi) changes a value by a whole turn and no derivative. The azimuth and the
// hour angle have no slope at the zenith or the pole (output unavailable when the input has a
// standard deviation).

// EclipticU holds the two outputs of EquatorialToEclipticU.
type EclipticU struct{ Longitude, Latitude Field }

// NutationU holds the two outputs of NewNutationU.
type NutationU struct{ Longitude, Obliquity Field }

// HourAngleDeclinationU holds the two outputs of HorizontalToEquatorialU.
type HourAngleDeclinationU struct{ HourAngle, Declination Field }

var (
	anyIn  = func(n string) Input { return Input{n, math.Inf(-1), math.Inf(1)} }
	latIn  = func(n string) Input { return Input{n, -math.Pi / 2, math.Pi / 2} }
	jdTtIn = Input{"jd_tt", J2000 - JDSpan, J2000 + JDSpan}
)

func oneOut(f func(x []float64) (float64, error), g func(d []dual) dual, in []Input) callSpec {
	return callSpec{
		inputs: in,
		plain: func(x []float64) ([]float64, error) {
			v, err := f(x)
			return []float64{v}, err
		},
		grads: func(x, _ []float64, w *Warning) ([][]float64, *Warning, *UnavailableError) {
			return [][]float64{g(dualInputs(x)).g}, w, nil
		},
	}
}

func twoOut(f func(x []float64) (float64, float64, error), g func(d []dual) (dual, dual), in []Input) callSpec {
	return callSpec{
		inputs: in,
		plain: func(x []float64) ([]float64, error) {
			a, b, err := f(x)
			return []float64{a, b}, err
		},
		grads: func(x, _ []float64, w *Warning) ([][]float64, *Warning, *UnavailableError) {
			a, b := g(dualInputs(x))
			return [][]float64{a.g, b.g}, w, nil
		},
	}
}

var (
	meanObliquitySpec = oneOut(func(x []float64) (float64, error) { return MeanObliquity(x[0]) },
		func(d []dual) dual { return meanObliquityDual(d[0]) }, []Input{jdTtIn})

	nutationSpec = twoOut(func(x []float64) (float64, float64, error) {
		n, err := NewNutation(x[0])
		return n.Longitude, n.Obliquity, err
	}, func(d []dual) (dual, dual) { return nutationDual(d[0]) }, []Input{jdTtIn})

	eclipticToEquatorialSpec = twoOut(func(x []float64) (float64, float64, error) {
		r, err := EclipticToEquatorial(x[0], x[1], x[2])
		return r.RightAscension, r.Declination, err
	}, func(d []dual) (dual, dual) { return eclEqDual(d[0], d[1], d[2]) },
		[]Input{anyIn("longitude"), latIn("latitude"), latIn("obliquity")})

	equatorialToEclipticSpec = twoOut(func(x []float64) (float64, float64, error) {
		r, err := EquatorialToEcliptic(x[0], x[1], x[2])
		return r.Longitude, r.Latitude, err
	}, func(d []dual) (dual, dual) {
		sa, ca, sd, cd, se, ce := d[0].sin(), d[0].cos(), d[1].sin(), d[1].cos(), d[2].sin(), d[2].cos()
		x := cd.mul(ca)
		y := cd.mul(sa).mul(ce).add(sd.mul(se))
		z := sd.mul(ce).sub(cd.mul(sa).mul(se))
		return y.atan2(x), z.atan2(x.hypot(y))
	}, []Input{anyIn("right_ascension"), latIn("declination"), latIn("obliquity")})

	equatorialToHorizontalSpec = twoOut(func(x []float64) (float64, float64, error) {
		r, err := EquatorialToHorizontal(x[0], x[1], x[2])
		return r.Azimuth, r.Altitude, err
	}, func(d []dual) (dual, dual) { return eqHorDual(d[0], d[1], d[2]) },
		[]Input{anyIn("hour_angle"), latIn("declination"), latIn("latitude")})

	horizontalToEquatorialSpec = twoOut(func(x []float64) (float64, float64, error) {
		r, err := HorizontalToEquatorial(x[0], x[1], x[2])
		return r.HourAngle, r.Declination, err
	}, func(d []dual) (dual, dual) {
		sa, ca, sh, ch, sp, cp := d[0].sin(), d[0].cos(), d[1].sin(), d[1].cos(), d[2].sin(), d[2].cos()
		x := ch.mul(ca)
		y := ch.mul(sa)
		sd := cp.mul(x).add(sp.mul(sh))
		chDec := sp.mul(x).neg().add(cp.mul(sh))
		return y.neg().atan2(chDec), sd.atan2(y.hypot(chDec))
	}, []Input{anyIn("azimuth"), latIn("altitude"), latIn("latitude")})

	parallacticAngleSpec = oneOut(func(x []float64) (float64, error) { return ParallacticAngle(x[0], x[1], x[2]) },
		func(d []dual) dual {
			sh, ch, sd, cd, sp, cp := d[0].sin(), d[0].cos(), d[1].sin(), d[1].cos(), d[2].sin(), d[2].cos()
			return sh.mul(cp).atan2(sp.mul(cd).sub(cp.mul(sd).mul(ch)))
		}, []Input{anyIn("hour_angle"), latIn("declination"), latIn("latitude")})

	angularSeparationSpec = oneOut(func(x []float64) (float64, error) { return AngularSeparation(x[0], x[1], x[2], x[3]) },
		func(d []dual) dual {
			s1, c1, s2, c2 := d[1].sin(), d[1].cos(), d[3].sin(), d[3].cos()
			da := d[2].sub(d[0])
			sa, ca := da.sin(), da.cos()
			num := c2.mul(sa).hypot(c1.mul(s2).sub(s1.mul(c2).mul(ca)))
			return num.atan2(s1.mul(s2).add(c1.mul(c2).mul(ca)))
		}, []Input{anyIn("ra1"), latIn("dec1"), anyIn("ra2"), latIn("dec2")})

	illuminatedFractionSpec = oneOut(func(x []float64) (float64, error) { return IlluminatedFraction(x[0]) },
		func(d []dual) dual {
			half := d[0].scale(0.5).cos()
			return half.mul(half)
		}, []Input{{"phase_angle", 0, math.Pi}})
)

// IlluminatedFractionU is IlluminatedFraction with one Measured per input in plain-call order. The phase angle is in radians.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func IlluminatedFractionU(phaseAngle Measured) (Uncertain, error) {
	return oneU(illuminatedFractionSpec, []Measured{phaseAngle})
}

// IlluminatedFractionPropagate is the slice form of IlluminatedFractionU with a correlation matrix and the full gradient.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func IlluminatedFractionPropagate(x, u []float64, corr [][]float64) (Propagated, error) {
	return oneP(illuminatedFractionSpec, x, u, corr)
}

// AngularSeparationU is AngularSeparation with one Measured per input in plain-call order. All inputs are radians.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func AngularSeparationU(ra1, dec1, ra2, dec2 Measured) (Uncertain, error) {
	return oneU(angularSeparationSpec, []Measured{ra1, dec1, ra2, dec2})
}

// AngularSeparationPropagate is the slice form of AngularSeparationU with a correlation matrix and the full gradient.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func AngularSeparationPropagate(x, u []float64, corr [][]float64) (Propagated, error) {
	return oneP(angularSeparationSpec, x, u, corr)
}

// MeanObliquityU is MeanObliquity with one Measured per input in plain-call order. The input is a TT Julian day.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func MeanObliquityU(jdTt Measured) (Uncertain, error) {
	return oneU(meanObliquitySpec, []Measured{jdTt})
}

// MeanObliquityPropagate is the slice form of MeanObliquityU with a correlation matrix and the full gradient.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func MeanObliquityPropagate(x, u []float64, corr [][]float64) (Propagated, error) {
	return oneP(meanObliquitySpec, x, u, corr)
}

// NewNutationU is NewNutation with one Measured per input in plain-call order. The input is a TT Julian day.
// The error is not nil only when both outputs are unavailable.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func NewNutationU(jdTt Measured) (NutationU, error) {
	a, b, err := two(nutationSpec, []Measured{jdTt}, nil, false)
	return NutationU{a, b}, err
}

// NewNutationPropagate is the slice form of NewNutationU with a correlation matrix and the full gradients.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func NewNutationPropagate(x, u []float64, corr [][]float64) (NutationU, error) {
	a, b, err := twoP(nutationSpec, x, u, corr)
	return NutationU{a, b}, err
}

// EclipticToEquatorialU is EclipticToEquatorial with one Measured per input in plain-call order. All inputs are radians.
// The error is not nil only when both outputs are unavailable.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func EclipticToEquatorialU(longitude, latitude, obliquity Measured) (EquatorialU, error) {
	a, b, err := two(eclipticToEquatorialSpec, []Measured{longitude, latitude, obliquity}, nil, false)
	return EquatorialU{a, b}, err
}

// EclipticToEquatorialPropagate is the slice form of EclipticToEquatorialU with a correlation matrix and the full gradients.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func EclipticToEquatorialPropagate(x, u []float64, corr [][]float64) (EquatorialU, error) {
	a, b, err := twoP(eclipticToEquatorialSpec, x, u, corr)
	return EquatorialU{a, b}, err
}

// EquatorialToEclipticU is EquatorialToEcliptic with one Measured per input in plain-call order. All inputs are radians.
// The error is not nil only when both outputs are unavailable.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func EquatorialToEclipticU(rightAscension, declination, obliquity Measured) (EclipticU, error) {
	a, b, err := two(equatorialToEclipticSpec, []Measured{rightAscension, declination, obliquity}, nil, false)
	return EclipticU{a, b}, err
}

// EquatorialToEclipticPropagate is the slice form of EquatorialToEclipticU with a correlation matrix and the full gradients.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func EquatorialToEclipticPropagate(x, u []float64, corr [][]float64) (EclipticU, error) {
	a, b, err := twoP(equatorialToEclipticSpec, x, u, corr)
	return EclipticU{a, b}, err
}

// EquatorialToHorizontalU is EquatorialToHorizontal with one Measured per input in plain-call order. All inputs are radians; the azimuth has no slope at the zenith.
// The error is not nil only when both outputs are unavailable.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func EquatorialToHorizontalU(hourAngle, declination, latitude Measured) (HorizontalU, error) {
	a, b, err := two(equatorialToHorizontalSpec, []Measured{hourAngle, declination, latitude}, nil, false)
	return HorizontalU{a, b}, err
}

// EquatorialToHorizontalPropagate is the slice form of EquatorialToHorizontalU with a correlation matrix and the full gradients.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func EquatorialToHorizontalPropagate(x, u []float64, corr [][]float64) (HorizontalU, error) {
	a, b, err := twoP(equatorialToHorizontalSpec, x, u, corr)
	return HorizontalU{a, b}, err
}

// HorizontalToEquatorialU is HorizontalToEquatorial with one Measured per input in plain-call order. All inputs are radians.
// The error is not nil only when both outputs are unavailable.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func HorizontalToEquatorialU(azimuth, altitude, latitude Measured) (HourAngleDeclinationU, error) {
	a, b, err := two(horizontalToEquatorialSpec, []Measured{azimuth, altitude, latitude}, nil, false)
	return HourAngleDeclinationU{a, b}, err
}

// HorizontalToEquatorialPropagate is the slice form of HorizontalToEquatorialU with a correlation matrix and the full gradients.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func HorizontalToEquatorialPropagate(x, u []float64, corr [][]float64) (HourAngleDeclinationU, error) {
	a, b, err := twoP(horizontalToEquatorialSpec, x, u, corr)
	return HourAngleDeclinationU{a, b}, err
}

// ParallacticAngleU is ParallacticAngle with one Measured per input in plain-call order. All inputs are radians.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func ParallacticAngleU(hourAngle, declination, latitude Measured) (Uncertain, error) {
	return oneU(parallacticAngleSpec, []Measured{hourAngle, declination, latitude})
}

// ParallacticAnglePropagate is the slice form of ParallacticAngleU with a correlation matrix and the full gradient.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func ParallacticAnglePropagate(x, u []float64, corr [][]float64) (Propagated, error) {
	return oneP(parallacticAngleSpec, x, u, corr)
}
