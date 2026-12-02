package sky

import "math"

// Equatorial holds right ascension in [0, 2 pi) and declination in [-pi/2, pi/2], radians.
type Equatorial struct{ RightAscension, Declination float64 }

// Horizontal holds north-through-east azimuth in [0, 2 pi) and altitude in [-pi/2, pi/2], radians.
type Horizontal struct{ Azimuth, Altitude float64 }

// Ecliptic holds longitude in [0, 2 pi) and latitude in [-pi/2, pi/2], radians.
type Ecliptic struct{ Longitude, Latitude float64 }

// HourAngleDeclination holds westward hour angle in [0, 2 pi) and declination in [-pi/2, pi/2], radians.
type HourAngleDeclination struct{ HourAngle, Declination float64 }

// Nutation holds the longitude and obliquity corrections, radians.
type Nutation struct{ Longitude, Obliquity float64 }

// Galactic holds longitude in [0, 2 pi) and latitude in [-pi/2, pi/2], radians.
type Galactic struct{ Longitude, Latitude float64 }

const arcsec = math.Pi / 648_000

func centuries(jd float64) float64 { return (jd - J2000) / DaysPerJulianCentury }

// MeanObliquity returns the IAU 1980 cubic, radians: 84381.448 - 46.815 T - .00059 T² + .001813 T³ arcseconds.
// InvalidInputError rejects nonfinite jd_tt or dates outside J2000 ± JDSpan.
func MeanObliquity(jdTt float64) (float64, error) {
	if e := checkJd("jd_tt", jdTt); e != nil {
		return 0, e
	}
	t := centuries(jdTt)
	a := float64(float64(float64(.001813*t)-.00059)*t) - 46.815
	return (float64(a*t) + 84381.448) * arcsec, nil
}

// NewNutation evaluates the four-term sine/cosine series in the lunar node, Sun and Moon longitudes, radians.
// InvalidInputError rejects nonfinite jd_tt or dates outside J2000 ± JDSpan.
func NewNutation(jdTt float64) (Nutation, error) {
	if e := checkJd("jd_tt", jdTt); e != nil {
		return Nutation{}, e
	}
	t := centuries(jdTt)
	o := degToRad(float64(float64(float64(t/450000+.0020708)*t)-1934.136261)*t + 125.04452)
	s, m := degToRad(float64(36000.7698*t)+280.4665), degToRad(float64(481267.8813*t)+218.3165)
	p := float64(float64(-17.20*math.Sin(o))-float64(1.32*math.Sin(2*s))) - float64(.23*math.Sin(2*m)) + float64(.21*math.Sin(2*o))
	e := float64(float64(9.20*math.Cos(o))+float64(.57*math.Cos(2*s))) + float64(.10*math.Cos(2*m)) - float64(.09*math.Cos(2*o))
	return Nutation{p * arcsec, e * arcsec}, nil
}

// EclipticToEquatorial rotates the unit vector about x by obliquity; angles are radians.
// InvalidInputError checks finite longitude, then latitude and obliquity in [-pi/2, pi/2], in order.
func EclipticToEquatorial(longitude, latitude, obliquity float64) (Equatorial, error) {
	if e := checkFinite("longitude", longitude); e != nil {
		return Equatorial{}, e
	}
	if e := checkLatitude("latitude", latitude); e != nil {
		return Equatorial{}, e
	}
	if e := checkLatitude("obliquity", obliquity); e != nil {
		return Equatorial{}, e
	}
	sl, cl := math.Sin(longitude), math.Cos(longitude)
	sb, cb := math.Sin(latitude), math.Cos(latitude)
	se, ce := math.Sin(obliquity), math.Cos(obliquity)
	x, y, z := cb*cl, float64(cb*sl*ce)-float64(sb*se), float64(sb*ce)+float64(cb*se*sl)
	return Equatorial{wrapTau(math.Atan2(y, x)), math.Atan2(z, math.Hypot(x, y))}, nil
}

// EquatorialToEcliptic applies the inverse x-axis unit-vector rotation; angles are radians.
// InvalidInputError checks finite right_ascension, then declination and obliquity in [-pi/2, pi/2], in order.
func EquatorialToEcliptic(rightAscension, declination, obliquity float64) (Ecliptic, error) {
	if e := checkFinite("right_ascension", rightAscension); e != nil {
		return Ecliptic{}, e
	}
	if e := checkLatitude("declination", declination); e != nil {
		return Ecliptic{}, e
	}
	if e := checkLatitude("obliquity", obliquity); e != nil {
		return Ecliptic{}, e
	}
	sa, ca := math.Sin(rightAscension), math.Cos(rightAscension)
	sd, cd := math.Sin(declination), math.Cos(declination)
	se, ce := math.Sin(obliquity), math.Cos(obliquity)
	x, y, z := cd*ca, float64(cd*sa*ce)+float64(sd*se), float64(sd*ce)-float64(cd*sa*se)
	return Ecliptic{wrapTau(math.Atan2(y, x)), math.Atan2(z, math.Hypot(x, y))}, nil
}

// EquatorialToHorizontal rotates the hour-angle unit vector to north-through-east azimuth and altitude, radians.
// InvalidInputError checks finite hour_angle, then declination and latitude in [-pi/2, pi/2], in order.
func EquatorialToHorizontal(hourAngle, declination, latitude float64) (Horizontal, error) {
	if e := checkFinite("hour_angle", hourAngle); e != nil {
		return Horizontal{}, e
	}
	if e := checkLatitude("declination", declination); e != nil {
		return Horizontal{}, e
	}
	if e := checkLatitude("latitude", latitude); e != nil {
		return Horizontal{}, e
	}
	sh, ch := math.Sin(hourAngle), math.Cos(hourAngle)
	sd, cd := math.Sin(declination), math.Cos(declination)
	sp, cp := math.Sin(latitude), math.Cos(latitude)
	x, y, z := float64(sd*cp)-float64(cd*sp*ch), -cd*sh, float64(sp*sd)+float64(cp*cd*ch)
	return Horizontal{wrapTau(math.Atan2(y, x)), math.Atan2(z, math.Hypot(x, y))}, nil
}

// HorizontalToEquatorial inverts the local unit-vector rotation, radians; hour angle is westward.
// InvalidInputError checks finite azimuth, then altitude and latitude in [-pi/2, pi/2], in order.
func HorizontalToEquatorial(azimuth, altitude, latitude float64) (HourAngleDeclination, error) {
	if e := checkFinite("azimuth", azimuth); e != nil {
		return HourAngleDeclination{}, e
	}
	if e := checkLatitude("altitude", altitude); e != nil {
		return HourAngleDeclination{}, e
	}
	if e := checkLatitude("latitude", latitude); e != nil {
		return HourAngleDeclination{}, e
	}
	sa, ca := math.Sin(azimuth), math.Cos(azimuth)
	sh, spAlt := math.Sin(altitude), math.Cos(altitude)
	sp, cp := math.Sin(latitude), math.Cos(latitude)
	x, y := spAlt*ca, spAlt*sa
	sd, chDec := float64(cp*x)+float64(sp*sh), float64(-sp*x)+float64(cp*sh)
	return HourAngleDeclination{wrapTau(math.Atan2(-y, chDec)), math.Atan2(sd, math.Hypot(y, chDec))}, nil
}

// ParallacticAngle returns atan2(sin(H) cos(p), sin(p) cos(d) - cos(p) sin(d) cos(H)), radians.
// InvalidInputError checks finite hour_angle, then declination and latitude in [-pi/2, pi/2], in order.
func ParallacticAngle(hourAngle, declination, latitude float64) (float64, error) {
	if e := checkFinite("hour_angle", hourAngle); e != nil {
		return 0, e
	}
	if e := checkLatitude("declination", declination); e != nil {
		return 0, e
	}
	if e := checkLatitude("latitude", latitude); e != nil {
		return 0, e
	}
	sh, ch := math.Sin(hourAngle), math.Cos(hourAngle)
	sd, cd := math.Sin(declination), math.Cos(declination)
	sp, cp := math.Sin(latitude), math.Cos(latitude)
	return math.Atan2(sh*cp, float64(sp*cd)-float64(cp*sd*ch)), nil
}

// GreenwichMeanSiderealTime evaluates IAU 1982 with whole daily turns removed, radians in [0, 2 pi).
// InvalidInputError rejects nonfinite jd_ut1 or dates outside J2000 ± JDSpan.
func GreenwichMeanSiderealTime(jdUt1 float64) (float64, error) {
	if e := checkJd("jd_ut1", jdUt1); e != nil {
		return 0, e
	}
	d := jdUt1 - J2000
	t := d / DaysPerJulianCentury
	fraction := d - math.Floor(d)
	theta := float64(280.46061837+float64(360*fraction)) + float64(.98564736629*d) + float64(t*t*(.000387933-t/38710000))
	return wrapTau(degToRad(theta)), nil
}

// GreenwichApparentSiderealTime adds nutation longitude times cosine of true obliquity, radians in [0, 2 pi).
// InvalidInputError checks jd_ut1 then jd_tt, finite and within J2000 ± JDSpan.
func GreenwichApparentSiderealTime(jdUt1, jdTt float64) (float64, error) {
	mean, e := GreenwichMeanSiderealTime(jdUt1)
	if e != nil {
		return 0, e
	}
	n, e := NewNutation(jdTt)
	if e != nil {
		return 0, e
	}
	eps, e := MeanObliquity(jdTt)
	if e != nil {
		return 0, e
	}
	return wrapTau(mean + float64(n.Longitude*math.Cos(eps+n.Obliquity))), nil
}

// AngularSeparation uses the Vincenty atan2 unit-vector formula, radians in [0, pi].
// InvalidInputError checks ra1, dec1, ra2, dec2 in order: right ascensions finite, declinations in [-pi/2, pi/2].
func AngularSeparation(ra1, dec1, ra2, dec2 float64) (float64, error) {
	if e := checkFinite("ra1", ra1); e != nil {
		return 0, e
	}
	if e := checkLatitude("dec1", dec1); e != nil {
		return 0, e
	}
	if e := checkFinite("ra2", ra2); e != nil {
		return 0, e
	}
	if e := checkLatitude("dec2", dec2); e != nil {
		return 0, e
	}
	da := ra2 - ra1
	s1, c1 := math.Sin(dec1), math.Cos(dec1)
	s2, c2 := math.Sin(dec2), math.Cos(dec2)
	sa, ca := math.Sin(da), math.Cos(da)
	num := math.Hypot(c2*sa, float64(c1*s2)-float64(s1*c2*ca))
	return math.Atan2(num, float64(s1*s2)+float64(c1*c2*ca)), nil
}

// PrecessEquatorial applies the IAU 1976 zeta/theta/z unit-vector rotations, radians.
// InvalidInputError checks finite right_ascension, declination in [-pi/2, pi/2], then jd_tt_from and jd_tt_to within J2000 ± JDSpan.
func PrecessEquatorial(rightAscension, declination, jdTtFrom, jdTtTo float64) (Equatorial, error) {
	if e := checkFinite("right_ascension", rightAscension); e != nil {
		return Equatorial{}, e
	}
	if e := checkLatitude("declination", declination); e != nil {
		return Equatorial{}, e
	}
	if e := checkJd("jd_tt_from", jdTtFrom); e != nil {
		return Equatorial{}, e
	}
	if e := checkJd("jd_tt_to", jdTtTo); e != nil {
		return Equatorial{}, e
	}
	t0 := centuries(jdTtFrom)
	t := centuries(jdTtTo) - t0
	base := float64((float64(-.000139*t0)+1.39656)*t0) + 2306.2181
	zeta := (float64((float64(.017998*t)+(.30188-float64(.000344*t0)))*t) + base) * t * arcsec
	z := (float64((float64(.018203*t)+(1.09468+float64(.000066*t0)))*t) + base) * t * arcsec
	thetaBase := float64((float64(-.000217*t0)-.85330)*t0) + 2004.3109
	theta := (float64((float64(-.041833*t)-(.42665+float64(.000217*t0)))*t) + thetaBase) * t * arcsec
	sd, cd := math.Sin(declination), math.Cos(declination)
	a := rightAscension + zeta
	x1, y1, z1 := cd*math.Cos(a), cd*math.Sin(a), sd
	st, ct := math.Sin(theta), math.Cos(theta)
	x2, z2 := float64(ct*x1)-float64(st*z1), float64(st*x1)+float64(ct*z1)
	sz, cz := math.Sin(z), math.Cos(z)
	x3, y3 := float64(cz*x2)-float64(sz*y1), float64(sz*x2)+float64(cz*y1)
	return Equatorial{wrapTau(math.Atan2(y3, x3)), math.Atan2(z2, math.Hypot(x3, y3))}, nil
}

// EquatorialToGalactic rotates to the fixed J2000 pole (192.85948°, 27.12825°), node 122.93192°, returning radians.
// InvalidInputError checks finite right_ascension then declination in [-pi/2, pi/2].
func EquatorialToGalactic(rightAscension, declination float64) (Galactic, error) {
	if e := checkFinite("right_ascension", rightAscension); e != nil {
		return Galactic{}, e
	}
	if e := checkLatitude("declination", declination); e != nil {
		return Galactic{}, e
	}
	ap, dp := degToRad(192.85948), degToRad(27.12825)
	sd, cd := math.Sin(declination), math.Cos(declination)
	da := rightAscension - ap
	x1, y1, z1 := cd*math.Cos(da), cd*math.Sin(da), sd
	sp, cp := math.Sin(dp), math.Cos(dp)
	x2, z2 := float64(x1*sp)-float64(z1*cp), float64(x1*cp)+float64(z1*sp)
	return Galactic{wrapTau(degToRad(122.93192) - math.Atan2(y1, -x2)), math.Atan2(z2, math.Hypot(x2, y1))}, nil
}

// GalacticToEquatorial inverts the fixed J2000 galactic unit-vector rotation, returning radians.
// InvalidInputError checks finite longitude then latitude in [-pi/2, pi/2].
func GalacticToEquatorial(longitude, latitude float64) (Equatorial, error) {
	if e := checkFinite("longitude", longitude); e != nil {
		return Equatorial{}, e
	}
	if e := checkLatitude("latitude", latitude); e != nil {
		return Equatorial{}, e
	}
	ap, dp := degToRad(192.85948), degToRad(27.12825)
	phi := degToRad(122.93192) - longitude
	sb, cb := math.Sin(latitude), math.Cos(latitude)
	x2, y2, z2 := -cb*math.Cos(phi), cb*math.Sin(phi), sb
	sp, cp := math.Sin(dp), math.Cos(dp)
	x1, z1 := float64(x2*sp)+float64(z2*cp), float64(z2*sp)-float64(x2*cp)
	sa, ca := math.Sin(ap), math.Cos(ap)
	x, y := float64(x1*ca)-float64(y2*sa), float64(x1*sa)+float64(y2*ca)
	return Equatorial{wrapTau(math.Atan2(y, x)), math.Atan2(z1, math.Hypot(x, y))}, nil
}
