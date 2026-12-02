package sky

import "math"

// SunPosition is the geocentric Sun at a TT Julian day. Longitudes and right ascension
// are radians in [0, 2 pi); Declination is radians; Distance is astronomical units.
type SunPosition struct {
	TrueLongitude, ApparentLongitude, Distance, RightAscension, Declination float64
}

func sunMeanLongitude(t float64) float64 {
	return float64(36000.76983*t) + 280.46646 + float64(float64(0.0003032*t)*t)
}

// NewSunPosition evaluates the equation-of-the-centre series: with T in Julian centuries
// from J2000, true longitude = fmod(L0,360)+C, distance = 1.000001018(1-e^2)/(1+e cos(M+C)),
// apparent longitude = true - 0.00569 - 0.00478 sin(Omega). Angles are radians, distance
// is astronomical units. InvalidInputError "jd_tt" when not finite or more than 365250
// days from J2000.0.
func NewSunPosition(jdTt float64) (SunPosition, error) {
	if err := checkJd("jd_tt", jdTt); err != nil {
		return SunPosition{}, err
	}
	t := centuries(jdTt)
	t2 := float64(t * t)
	m := float64(35999.05029*t) + 357.52911 - float64(0.0001537*t2)
	e := 0.016708634 - float64(0.000042037*t) - float64(0.0000001267*t2)
	mRad := degToRad(m)
	s1, s2, s3 := math.Sin(mRad), math.Sin(2*mRad), math.Sin(3*mRad)
	c := float64((1.914602-float64(0.004817*t)-float64(0.000014*t2))*s1) +
		(float64((0.019993-float64(0.000101*t))*s2) + float64(0.000289*s3))
	trueDeg := math.Mod(sunMeanLongitude(t), 360) + c
	anomaly := mRad + float64(c*(math.Pi/180.0))
	distance := float64(1.000001018*(1.0-float64(e*e))) / (1.0 + float64(e*math.Cos(anomaly)))
	omega := degToRad(125.04 - float64(1934.136*t))
	apparentDeg := trueDeg - 0.00569 - float64(0.00478*math.Sin(omega))
	trueLon, apparent := wrapTau(degToRad(trueDeg)), wrapTau(degToRad(apparentDeg))
	mean, err := MeanObliquity(jdTt)
	if err != nil {
		return SunPosition{}, err
	}
	eq, err := EclipticToEquatorial(apparent, 0, mean+degToRad(float64(0.00256*math.Cos(omega))))
	if err != nil {
		return SunPosition{}, err
	}
	return SunPosition{trueLon, apparent, distance, eq.RightAscension, eq.Declination}, nil
}

// EquationOfTime returns apparent minus mean solar time in radians in (-pi, pi]:
// L0 - 0.0057183 degree - alpha + delta_psi cos(epsilon), with epsilon the true obliquity.
// InvalidInputError "jd_tt" when not finite or more than 365250 days from J2000.0.
func EquationOfTime(jdTt float64) (float64, error) {
	sun, err := NewSunPosition(jdTt)
	if err != nil {
		return 0, err
	}
	l0 := degToRad(sunMeanLongitude(centuries(jdTt)))
	n, err := NewNutation(jdTt)
	if err != nil {
		return 0, err
	}
	mean, err := MeanObliquity(jdTt)
	if err != nil {
		return 0, err
	}
	e := wrapTau(l0 - degToRad(0.0057183) - sun.RightAscension + float64(n.Longitude*math.Cos(mean+n.Obliquity)))
	if e > math.Pi {
		e -= 2 * math.Pi
	}
	return e, nil
}

// SunHourAngle returns the local apparent hour angle of the Sun, westward in [0, 2 pi)
// radians; zero is upper transit. jdUt1 is UT1 days, deltaT is TT-UT1 seconds, longitude
// is east-positive radians. InvalidInputError, in order: jd_ut1, delta_t, longitude, then
// the converted jd_tt.
func SunHourAngle(jdUt1 float64, deltaT float64, longitude float64) (float64, error) {
	if err := firstError(checkJd("jd_ut1", jdUt1), checkDeltaT("delta_t", deltaT), checkFinite("longitude", longitude)); err != nil {
		return 0, err
	}
	tt, err := TtFromUt1(jdUt1, deltaT)
	if err != nil {
		return 0, err
	}
	sun, err := NewSunPosition(tt)
	if err != nil {
		return 0, err
	}
	gast, err := GreenwichApparentSiderealTime(jdUt1, tt)
	return wrapTau(gast + wrapTau(longitude) - sun.RightAscension), err
}

// SunHorizontal returns the geocentric azimuth (north through east) and altitude of the
// Sun in radians, without parallax or refraction. InvalidInputError, in order: jd_ut1,
// delta_t, latitude, longitude, then the converted jd_tt.
func SunHorizontal(jdUt1 float64, deltaT float64, latitude float64, longitude float64) (Horizontal, error) {
	if err := firstError(checkJd("jd_ut1", jdUt1), checkDeltaT("delta_t", deltaT), checkLatitude("latitude", latitude), checkFinite("longitude", longitude)); err != nil {
		return Horizontal{}, err
	}
	ha, err := SunHourAngle(jdUt1, deltaT, longitude)
	if err != nil {
		return Horizontal{}, err
	}
	tt, err := TtFromUt1(jdUt1, deltaT)
	if err != nil {
		return Horizontal{}, err
	}
	sun, err := NewSunPosition(tt)
	if err != nil {
		return Horizontal{}, err
	}
	return EquatorialToHorizontal(ha, sun.Declination, latitude)
}
