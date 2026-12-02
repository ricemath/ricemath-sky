package sky

import "math"

// MoonPosition is the geocentric Moon at a TT Julian day (equinox of the date).
// Longitude and ApparentLongitude are radians in [0, 2 pi); Latitude and Declination
// are radians; Distance is kilometres; Parallax is radians; RightAscension is in [0, 2 pi).
type MoonPosition struct {
	Longitude, Latitude, Distance, Parallax, ApparentLongitude, RightAscension, Declination float64
}

type moonArgs struct {
	meanLongitude, elongation, solarAnomaly, lunarAnomaly, latitudeArgument float64
	add1, add2, add3, eccentricity                                          float64
}

func reduceDegrees(d float64) float64 { return math.Mod(d, 360) }

func moonPolynomial(t, c0, c1, c2, c3, c4 float64) float64 {
	higher := math.FMA(math.FMA(c4, t, c3), t, c2)
	return reduceDegrees(math.FMA(math.FMA(higher, t, c1), t, c0))
}

func newMoonArgs(t float64) moonArgs {
	return moonArgs{
		meanLongitude:    moonPolynomial(t, 218.3164477, 481267.88123421, -0.0015786, 1.0/538841.0, -1.0/65194000.0),
		elongation:       moonPolynomial(t, 297.8501921, 445267.1114034, -0.0018819, 1.0/545868.0, -1.0/113065000.0),
		solarAnomaly:     moonPolynomial(t, 357.5291092, 35999.0502909, -0.0001536, 1.0/24490000.0, 0),
		lunarAnomaly:     moonPolynomial(t, 134.9633964, 477198.8675055, 0.0087414, 1.0/69699.0, -1.0/14712000.0),
		latitudeArgument: moonPolynomial(t, 93.2720950, 483202.0175233, -0.0036539, -1.0/3526000.0, 1.0/863310000.0),
		add1:             reduceDegrees(float64(131.849*t) + 119.75),
		add2:             reduceDegrees(float64(479264.290*t) + 53.09),
		add3:             reduceDegrees(float64(481266.484*t) + 313.45),
		eccentricity:     math.FMA(math.FMA(-0.0000074, t, -0.002516), t, 1.0),
	}
}

func (a moonArgs) termAngle(d, m, mp, f int) float64 {
	return degToRad(float64(float64(d)*a.elongation) + float64(float64(m)*a.solarAnomaly) +
		float64(float64(mp)*a.lunarAnomaly) + float64(float64(f)*a.latitudeArgument))
}

func eccentricityWeight(e float64, solar int) float64 {
	w := 1.0
	for p := max(solar, -solar); p > 0; p-- {
		w *= e
	}
	return w
}

func sinDeg(d float64) float64 { return math.Sin(degToRad(d)) }

func (a moonArgs) longitudeDistanceSums() (float64, float64) {
	var l, r float64
	for _, k := range moonLongitudeDistance {
		angle := a.termAngle(k[0], k[1], k[2], k[3])
		w := eccentricityWeight(a.eccentricity, k[1])
		l += float64(float64(k[4])*w) * math.Sin(angle)
		r += float64(float64(k[5])*w) * math.Cos(angle)
	}
	l += float64(3958*sinDeg(a.add1)) + float64(1962*sinDeg(a.meanLongitude-a.latitudeArgument)) + float64(318*sinDeg(a.add2))
	return l, r
}

func (a moonArgs) latitudeSum() float64 {
	var s float64
	for _, k := range moonLatitude {
		angle := a.termAngle(k[0], k[1], k[2], k[3])
		s += float64(float64(k[4])*eccentricityWeight(a.eccentricity, k[1])) * math.Sin(angle)
	}
	mean, node, lunar := a.meanLongitude, a.latitudeArgument, a.lunarAnomaly
	return s - float64(2235*sinDeg(mean)) + float64(382*sinDeg(a.add3)) + float64(175*sinDeg(a.add1-node)) +
		float64(175*sinDeg(a.add1+node)) + float64(127*sinDeg(mean-lunar)) - float64(115*sinDeg(mean+lunar))
}

// NewMoonPosition evaluates the truncated 60-term lunar series at jdTt (TT Julian day):
// longitude = fmod(L',360) + Sl/1e6 degrees, latitude = Sb/1e6 degrees,
// distance = 385000.56 + Sr/1000 km, parallax = asin(6378.14/distance), apparent
// longitude = longitude + nutation in longitude; right ascension and declination come
// from the apparent longitude at obliquity mean + nutation. Angles are radians.
// InvalidInputError "jd_tt" when not finite or more than 365250 days from J2000.0.
func NewMoonPosition(jdTt float64) (MoonPosition, error) {
	if err := checkJd("jd_tt", jdTt); err != nil {
		return MoonPosition{}, err
	}
	a := newMoonArgs(centuries(jdTt))
	lSum, rSum := a.longitudeDistanceSums()
	latitude := degToRad(a.latitudeSum() / 1_000_000.0)
	distance := 385000.56 + rSum/1000.0
	longitude := wrapTau(degToRad(a.meanLongitude + lSum/1_000_000.0))
	parallax := math.Asin(EarthEquatorialRadiusKm / distance)
	nut, err := NewNutation(jdTt)
	if err != nil {
		return MoonPosition{}, err
	}
	apparent := wrapTau(longitude + nut.Longitude)
	mean, err := MeanObliquity(jdTt)
	if err != nil {
		return MoonPosition{}, err
	}
	eq, err := EclipticToEquatorial(apparent, latitude, mean+nut.Obliquity)
	if err != nil {
		return MoonPosition{}, err
	}
	return MoonPosition{longitude, latitude, distance, parallax, apparent, eq.RightAscension, eq.Declination}, nil
}

// moonLocal checks the observer inputs in order and returns TT and local sidereal time.
func moonLocal(jdUt1, deltaT, latitude, longitude, heightM float64) (tt, lst float64, err error) {
	if err = firstError(checkJd("jd_ut1", jdUt1), checkDeltaT("delta_t", deltaT), checkLatitude("latitude", latitude), checkFinite("longitude", longitude)); err != nil {
		return
	}
	if _, err = GeocentricObserver(latitude, heightM); err != nil {
		return
	}
	if tt, err = TtFromUt1(jdUt1, deltaT); err != nil {
		return
	}
	gast, err := GreenwichApparentSiderealTime(jdUt1, tt)
	return tt, wrapTau(gast + wrapTau(longitude)), err
}

// MoonTopocentric returns the apparent topocentric right ascension [0, 2 pi) and
// declination of the Moon, radians, without refraction. jdUt1 is UT1 days, deltaT is
// TT-UT1 seconds, latitude and longitude (east positive) are radians, heightM metres.
// InvalidInputError, in order: jd_ut1, delta_t, latitude, longitude, height_m, then
// the converted jd_tt; errors of NewMoonPosition propagate.
func MoonTopocentric(jdUt1 float64, deltaT float64, latitude float64, longitude float64, heightM float64) (Equatorial, error) {
	tt, lst, err := moonLocal(jdUt1, deltaT, latitude, longitude, heightM)
	if err != nil {
		return Equatorial{}, err
	}
	m, err := NewMoonPosition(tt)
	if err != nil {
		return Equatorial{}, err
	}
	return TopocentricEquatorial(m.RightAscension, m.Declination, m.Distance, latitude, heightM, lst)
}

// MoonHorizontal returns the topocentric azimuth (north through east, [0, 2 pi)) and
// altitude of the Moon in radians, without refraction. Inputs, units and errors follow
// MoonTopocentric.
func MoonHorizontal(jdUt1 float64, deltaT float64, latitude float64, longitude float64, heightM float64) (Horizontal, error) {
	q, err := MoonTopocentric(jdUt1, deltaT, latitude, longitude, heightM)
	if err != nil {
		return Horizontal{}, err
	}
	_, lst, err := moonLocal(jdUt1, deltaT, latitude, longitude, heightM)
	if err != nil {
		return Horizontal{}, err
	}
	return EquatorialToHorizontal(lst-q.RightAscension, q.Declination, latitude)
}

// Longitude and distance terms {D, M, M', F, l, r}: l in 1e-6 degree, r in 1e-3 km.
var moonLongitudeDistance = [60][6]int{
	{0, 0, 1, 0, 6288774, -20905355},
	{2, 0, -1, 0, 1274027, -3699111},
	{2, 0, 0, 0, 658314, -2955968},
	{0, 0, 2, 0, 213618, -569925},
	{0, 1, 0, 0, -185116, 48888},
	{0, 0, 0, 2, -114332, -3149},
	{2, 0, -2, 0, 58793, 246158},
	{2, -1, -1, 0, 57066, -152138},
	{2, 0, 1, 0, 53322, -170733},
	{2, -1, 0, 0, 45758, -204586},
	{0, 1, -1, 0, -40923, -129620},
	{1, 0, 0, 0, -34720, 108743},
	{0, 1, 1, 0, -30383, 104755},
	{2, 0, 0, -2, 15327, 10321},
	{0, 0, 1, 2, -12528, 0},
	{0, 0, 1, -2, 10980, 79661},
	{4, 0, -1, 0, 10675, -34782},
	{0, 0, 3, 0, 10034, -23210},
	{4, 0, -2, 0, 8548, -21636},
	{2, 1, -1, 0, -7888, 24208},
	{2, 1, 0, 0, -6766, 30824},
	{1, 0, -1, 0, -5163, -8379},
	{1, 1, 0, 0, 4987, -16675},
	{2, -1, 1, 0, 4036, -12831},
	{2, 0, 2, 0, 3994, -10445},
	{4, 0, 0, 0, 3861, -11650},
	{2, 0, -3, 0, 3665, 14403},
	{0, 1, -2, 0, -2689, -7003},
	{2, 0, -1, 2, -2602, 0},
	{2, -1, -2, 0, 2390, 10056},
	{1, 0, 1, 0, -2348, 6322},
	{2, -2, 0, 0, 2236, -9884},
	{0, 1, 2, 0, -2120, 5751},
	{0, 2, 0, 0, -2069, 0},
	{2, -2, -1, 0, 2048, -4950},
	{2, 0, 1, -2, -1773, 4130},
	{2, 0, 0, 2, -1595, 0},
	{4, -1, -1, 0, 1215, -3958},
	{0, 0, 2, 2, -1110, 0},
	{3, 0, -1, 0, -892, 3258},
	{2, 1, 1, 0, -810, 2616},
	{4, -1, -2, 0, 759, -1897},
	{0, 2, -1, 0, -713, -2117},
	{2, 2, -1, 0, -700, 2354},
	{2, 1, -2, 0, 691, 0},
	{2, -1, 0, -2, 596, 0},
	{4, 0, 1, 0, 549, -1423},
	{0, 0, 4, 0, 537, -1117},
	{4, -1, 0, 0, 520, -1571},
	{1, 0, -2, 0, -487, -1739},
	{2, 1, 0, -2, -399, 0},
	{0, 0, 2, -2, -381, -4421},
	{1, 1, 1, 0, 351, 0},
	{3, 0, -2, 0, -340, 0},
	{4, 0, -3, 0, 330, 0},
	{2, -1, 2, 0, 327, 0},
	{0, 2, 1, 0, -323, 1165},
	{1, 1, -1, 0, 299, 0},
	{2, 0, 3, 0, 294, 0},
	{2, 0, -1, -2, 0, 8752},
}

// Latitude terms {D, M, M', F, b}: b in 1e-6 degree.
var moonLatitude = [60][5]int{
	{0, 0, 0, 1, 5128122},
	{0, 0, 1, 1, 280602},
	{0, 0, 1, -1, 277693},
	{2, 0, 0, -1, 173237},
	{2, 0, -1, 1, 55413},
	{2, 0, -1, -1, 46271},
	{2, 0, 0, 1, 32573},
	{0, 0, 2, 1, 17198},
	{2, 0, 1, -1, 9266},
	{0, 0, 2, -1, 8822},
	{2, -1, 0, -1, 8216},
	{2, 0, -2, -1, 4324},
	{2, 0, 1, 1, 4200},
	{2, 1, 0, -1, -3359},
	{2, -1, -1, 1, 2463},
	{2, -1, 0, 1, 2211},
	{2, -1, -1, -1, 2065},
	{0, 1, -1, -1, -1870},
	{4, 0, -1, -1, 1828},
	{0, 1, 0, 1, -1794},
	{0, 0, 0, 3, -1749},
	{0, 1, -1, 1, -1565},
	{1, 0, 0, 1, -1491},
	{0, 1, 1, 1, -1475},
	{0, 1, 1, -1, -1410},
	{0, 1, 0, -1, -1344},
	{1, 0, 0, -1, -1335},
	{0, 0, 3, 1, 1107},
	{4, 0, 0, -1, 1021},
	{4, 0, -1, 1, 833},
	{0, 0, 1, -3, 777},
	{4, 0, -2, 1, 671},
	{2, 0, 0, -3, 607},
	{2, 0, 2, -1, 596},
	{2, -1, 1, -1, 491},
	{2, 0, -2, 1, -451},
	{0, 0, 3, -1, 439},
	{2, 0, 2, 1, 422},
	{2, 0, -3, -1, 421},
	{2, 1, -1, 1, -366},
	{2, 1, 0, 1, -351},
	{4, 0, 0, 1, 331},
	{2, -1, 1, 1, 315},
	{2, -2, 0, -1, 302},
	{0, 0, 1, 3, -283},
	{2, 1, 1, -1, -229},
	{1, 1, 0, -1, 223},
	{1, 1, 0, 1, 223},
	{0, 1, -2, -1, -220},
	{2, 1, -1, -1, -220},
	{1, 0, 1, 1, -185},
	{2, -1, -2, -1, 181},
	{0, 1, 2, 1, -177},
	{4, 0, -2, -1, 176},
	{4, -1, -1, -1, 166},
	{1, 0, 1, -1, -164},
	{4, 0, 1, -1, 132},
	{1, 0, -1, -1, -119},
	{4, -1, 0, -1, 115},
	{2, -2, 0, 1, 107},
}
