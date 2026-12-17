package sky

import "math"

type (
	// MoonIllumination holds elongation and phase angle in radians, and cos(PhaseAngle/2)^2; no error state.
	MoonIllumination struct{ Elongation, PhaseAngle, IlluminatedFraction float64 }
	// Quarter is apparent longitude difference in pi/2 units; no error state.
	Quarter int
	// MoonQuarter holds the principal longitude phase and its TT Julian day; no error state.
	MoonQuarter struct {
		Quarter Quarter
		JdTt    float64
	}
	// MoonApsis holds a distance extremum in kilometers at TT JdTt; Perigee selects the minimum; no error state.
	MoonApsis struct {
		Perigee        bool
		JdTt, Distance float64
	}
	// MoonNode holds a latitude zero at TT JdTt; Ascending means south to north; no error state.
	MoonNode struct {
		Ascending bool
		JdTt      float64
	}
	// LunarEclipseKind denotes the deepest shadow reached by the lunar disk; no units or error state.
	LunarEclipseKind int
	// SolarEclipseKind classifies shadow-axis contact with a spherical Earth; no units or error state.
	SolarEclipseKind int
	// LunarEclipse holds TT JdTt, antisolar Separation in radians and shadow magnitudes in lunar diameters; no error state.
	LunarEclipse struct {
		Kind                                                  LunarEclipseKind
		JdTt, Separation, UmbralMagnitude, PenumbralMagnitude float64
	}
	// SolarEclipse holds TT JdTt and shadow AxisDistance in Earth equatorial radii; no error state.
	SolarEclipse struct {
		Kind               SolarEclipseKind
		JdTt, AxisDistance float64
	}
	// LocalSolarEclipseKind classifies the eclipse one observer sees; no units or error state.
	LocalSolarEclipseKind int
	// LocalContact is one local-eclipse instant: TT Julian day and geometric Sun altitude in radians; no error state.
	LocalContact struct{ JdTt, SunAltitude float64 }
	// LocalSolarEclipse holds contacts and both magnitude conventions for one observer; no error state.
	// SecondContact and ThirdContact are nil for a partial eclipse.
	LocalSolarEclipse struct {
		Kind                        LocalSolarEclipseKind
		Maximum                     LocalContact
		Magnitude, MoonSunRatio     float64
		FirstContact                LocalContact
		SecondContact, ThirdContact *LocalContact
		FourthContact               LocalContact
	}
)

const (
	// QuarterNew denotes equal apparent longitudes (zero radians).
	QuarterNew Quarter = iota
	// QuarterFirstQuarter denotes a longitude difference of pi/2 radians.
	QuarterFirstQuarter
	// QuarterFull denotes a longitude difference of pi radians.
	QuarterFull
	// QuarterLastQuarter denotes a longitude difference of 3pi/2 radians.
	QuarterLastQuarter
	// LunarEclipseKindPenumbral denotes a disk entering only the penumbra.
	LunarEclipseKindPenumbral LunarEclipseKind = 0
	// LunarEclipseKindPartial denotes a disk partly inside the umbra.
	LunarEclipseKindPartial LunarEclipseKind = 1
	// LunarEclipseKindTotal denotes a disk wholly inside the umbra.
	LunarEclipseKindTotal LunarEclipseKind = 2
	// SolarEclipseKindPartial denotes a shadow axis missing Earth while the penumbra touches.
	SolarEclipseKindPartial SolarEclipseKind = 0
	// SolarEclipseKindAnnular denotes axis contact with a smaller apparent Moon than Sun.
	SolarEclipseKindAnnular SolarEclipseKind = 1
	// SolarEclipseKindTotal denotes axis contact with a larger apparent Moon than Sun.
	SolarEclipseKindTotal SolarEclipseKind = 2
	// LocalSolarEclipseKindPartial denotes a Moon disk covering part of the Sun at maximum.
	LocalSolarEclipseKindPartial LocalSolarEclipseKind = 0
	// LocalSolarEclipseKindAnnular denotes the whole Moon disk inside the Sun disk at maximum.
	LocalSolarEclipseKindAnnular LocalSolarEclipseKind = 1
	// LocalSolarEclipseKindTotal denotes the Moon disk covering the whole Sun disk at maximum.
	LocalSolarEclipseKindTotal LocalSolarEclipseKind = 2
	phaseOffset                                      = 1.0 / 128.0
	sunRadiusKm                                      = 695700.0
	moonRadiusKm                                     = 1737.4
)

// String returns the phase name, or Unknown for an unrecognized value; it cannot fail.
func (q Quarter) String() string {
	return phaseName(int(q), "New", "FirstQuarter", "Full", "LastQuarter")
}

func phaseName(index int, names ...string) string {
	if index < 0 || index >= len(names) {
		return "Unknown"
	}
	return names[index]
}

// String returns the shadow kind name, or Unknown; it cannot fail.
func (k LunarEclipseKind) String() string { return phaseName(int(k), "Penumbral", "Partial", "Total") }

// String returns the eclipse kind name, or Unknown; it cannot fail.
func (k SolarEclipseKind) String() string { return phaseName(int(k), "Partial", "Annular", "Total") }

// String returns the local eclipse kind name, or Unknown; it cannot fail.
func (k LocalSolarEclipseKind) String() string {
	return phaseName(int(k), "Partial", "Annular", "Total")
}

// NewMoonIllumination uses atan2(R sin(psi), Delta-R cos(psi)) and cos(i/2)^2 for radians and disk fraction. jdTt is TT; InvalidInputError names jd_tt for nonfinite/out-of-model dates; position/geometry errors propagate.
func NewMoonIllumination(jdTt float64) (MoonIllumination, error) {
	s, err := NewSunPosition(jdTt)
	if err != nil {
		return MoonIllumination{}, err
	}
	m, e1 := NewMoonPosition(jdTt)
	elongation, e2 := AngularSeparation(s.ApparentLongitude, 0, m.ApparentLongitude, m.Latitude)
	angle, e3 := PhaseAngle(elongation, s.Distance*AstronomicalUnitKm, m.Distance)
	fraction, e4 := IlluminatedFraction(angle)
	return MoonIllumination{elongation, angle, fraction}, firstError(e1, e2, e3, e4)
}

func phaseBodies(jd float64) (MoonPosition, SunPosition, error) {
	m, err := NewMoonPosition(jd)
	if err != nil {
		return m, SunPosition{}, err
	}
	s, err := NewSunPosition(jd)
	return m, s, err
}

func longitudeDifference(jdTt float64) (float64, error) {
	m, s, err := phaseBodies(jdTt)
	return wrapTau(m.ApparentLongitude - s.ApparentLongitude), err
}

func phaseResidual(jdTt, target float64) (float64, error) {
	q, err := longitudeDifference(jdTt)
	r := wrapTau(q - target)
	if r > math.Pi {
		r -= 2 * math.Pi
	}
	return r, err
}

// phaseRoot reuses the rise/set bisection with the same midpoint arithmetic and 2^-30-day width.
func phaseRoot(a, b float64, rising bool, value func(float64) (float64, error)) (float64, error) {
	t, err := eventBisect(a, b, rising, value)
	if err != nil {
		return 0, err
	}
	return *t, nil
}

// NextMoonQuarter scans ten daily longitude thresholds pi/2 after TT jdTt, bisecting to 2^-30 day. InvalidInputError names jd_tt for invalid dates/samples; position errors propagate; NoConvergenceError means no bracket.
func NextMoonQuarter(jdTt float64) (MoonQuarter, error) {
	q, err := longitudeDifference(jdTt)
	if err != nil {
		return MoonQuarter{}, err
	}
	k := 1
	for j := 1; j <= 3; j++ {
		if q >= float64(j)*(math.Pi/2) {
			k++
		}
	}
	target := float64(k) * (math.Pi / 2)
	value := func(t float64) (float64, error) { return phaseResidual(t, target) }
	jd, _, err := phaseScan(jdTt, 1, 10, value, true)
	return MoonQuarter{Quarter(k % 4), jd}, err
}

func phaseDifference(value func(float64) (float64, error)) func(float64) (float64, error) {
	return func(t float64) (float64, error) {
		after, err := value(t + phaseOffset)
		if err != nil {
			return 0, err
		}
		before, err := value(t - phaseOffset)
		return after - before, err
	}
}

func lunarDistance(t float64) (float64, error) { m, err := NewMoonPosition(t); return m.Distance, err }

func lunarLatitude(t float64) (float64, error) { m, err := NewMoonPosition(t); return m.Latitude, err }

func phaseScan(a, step float64, steps int, value func(float64) (float64, error), risingOnly bool) (jd float64, rising bool, err error) {
	ga, err := value(a)
	if err != nil {
		return 0, false, err
	}
	for i := 0; i < steps; i++ {
		b := a + step
		gb, err := value(b)
		if err != nil {
			return 0, false, err
		}
		if (ga < 0 && gb >= 0) || (!risingOnly && ga > 0 && gb <= 0) {
			jd, err := phaseRoot(a, b, ga < 0, value)
			return jd, ga < 0, err
		}
		a, ga = b, gb
	}
	return 0, false, &NoConvergenceError{"no lunar event bracketed within the scan limit"}
}

// NextMoonApsis scans 80 quarter-days for d(t+2^-7)-d(t-2^-7)=0 after TT jdTt; Distance is kilometers. InvalidInputError names jd_tt for invalid dates/samples; position errors propagate; NoConvergenceError means no bracket.
func NextMoonApsis(jdTt float64) (MoonApsis, error) {
	if err := checkJd("jd_tt", jdTt); err != nil {
		return MoonApsis{}, err
	}
	jd, perigee, err := phaseScan(jdTt, .25, 80, phaseDifference(lunarDistance), false)
	if err != nil {
		return MoonApsis{}, err
	}
	m, err := NewMoonPosition(jd)
	return MoonApsis{perigee, jd, m.Distance}, err
}

// NextMoonNode scans sixteen days for latitude zero after TT jdTt, bisecting to 2^-30 day. InvalidInputError names jd_tt for invalid dates/samples; position errors propagate; NoConvergenceError means no bracket.
func NextMoonNode(jdTt float64) (MoonNode, error) {
	jd, ascending, err := phaseScan(jdTt, 1, 16, lunarLatitude, false)
	return MoonNode{ascending, jd}, err
}

// LunarShadowRadii returns 1.02*(lunar+solar parallax -/+ solar semidiameter) in radians at TT jdTt. Solar semidiameter is 959.63/r_au arcsec; InvalidInputError names jd_tt for invalid dates; position errors propagate.
func LunarShadowRadii(jdTt float64) (lower, upper float64, err error) {
	m, s, err := phaseBodies(jdTt)
	if err != nil {
		return 0, 0, err
	}
	parallax := m.Parallax + math.Asin(6378.14/(s.Distance*AstronomicalUnitKm))
	semidiameter := float64(959.63*math.Pi) / (180 * 3600 * s.Distance)
	return 1.02 * (parallax - semidiameter), 1.02 * (parallax + semidiameter), nil
}

func shadowSeparation(jdTt float64) (float64, error) {
	m, s, err := phaseBodies(jdTt)
	v, geometryErr := AngularSeparation(m.ApparentLongitude, m.Latitude, wrapTau(s.ApparentLongitude+math.Pi), 0)
	return v, firstError(err, geometryErr)
}

func eclipseMinimum(center float64, value func(float64) (float64, error), reason string) (float64, error) {
	difference := phaseDifference(value)
	a, b := center-.25, center+.25
	ga, err := difference(a)
	if err != nil {
		return 0, err
	}
	if ga >= 0 {
		return 0, &NoConvergenceError{reason}
	}
	gb, err := difference(b)
	if err != nil {
		return 0, err
	}
	if gb <= 0 {
		return 0, &NoConvergenceError{reason}
	}
	return phaseRoot(a, b, true, difference)
}

func greatestLunar(jd float64) (LunarEclipse, bool, error) {
	separation, e1 := shadowSeparation(jd)
	u, p, e2 := LunarShadowRadii(jd)
	m, e3 := NewMoonPosition(jd)
	radius := math.Asin(moonRadiusKm / m.Distance)
	kind := LunarEclipseKindPenumbral
	if separation <= u-radius {
		kind = LunarEclipseKindTotal
	} else if separation < u+radius {
		kind = LunarEclipseKindPartial
	}
	return LunarEclipse{kind, jd, separation, (u + radius - separation) / (2 * radius), (p + radius - separation) / (2 * radius)}, (p+radius-separation)/(2*radius) > 0, firstError(e1, e2, e3)
}

// NextLunarEclipse searches eight full Moons after TT jdTt, minimizing antisolar separation within +/-0.25 day. Magnitudes use lunar diameters; InvalidInputError names jd_tt for invalid dates/samples; NoConvergenceError means no bracket/eclipse.
func NextLunarEclipse(jdTt float64) (LunarEclipse, error) {
	return nextEclipse(jdTt, QuarterFull, shadowSeparation, greatestLunar)
}

func nextEclipse[T any](jdTt float64, wanted Quarter, value func(float64) (float64, error), greatest func(float64) (T, bool, error)) (T, error) {
	var zero T
	cursor := jdTt
	for i := 0; i < 8; {
		q, err := NextMoonQuarter(cursor)
		if err != nil {
			return zero, err
		}
		cursor = q.JdTt + 1e-7
		if q.Quarter != wanted {
			continue
		}
		i++
		jd, err := eclipseMinimum(q.JdTt, value, "no eclipse minimum bracketed")
		if err != nil {
			return zero, err
		}
		e, touches, err := greatest(jd)
		if err != nil {
			return zero, err
		}
		if jd > jdTt && touches {
			return e, nil
		}
	}
	return zero, &NoConvergenceError{"no eclipse among eight lunations"}
}

func phaseDot(a, b [3]float64) float64 {
	return float64(a[0]*b[0]) + float64(a[1]*b[1]) + float64(a[2]*b[2])
}

func axisGeometry(jdTt float64) (miss, axisLength, axisAlong float64, err error) {
	m, s, err := phaseBodies(jdTt)
	rs := s.Distance * AstronomicalUnitKm
	sl, scl := math.Sin(s.ApparentLongitude), math.Cos(s.ApparentLongitude)
	ml, mcl := math.Sin(m.ApparentLongitude), math.Cos(m.ApparentLongitude)
	latS, latC := math.Sin(m.Latitude), math.Cos(m.Latitude)
	sv := [3]float64{rs * scl, rs * sl, 0}
	mv := [3]float64{m.Distance * latC * mcl, m.Distance * latC * ml, m.Distance * latS}
	w := [3]float64{mv[0] - sv[0], mv[1] - sv[1], mv[2] - sv[2]}
	length := math.Sqrt(phaseDot(w, w))
	d := [3]float64{w[0] / length, w[1] / length, w[2] / length}
	along := phaseDot(mv, d)
	p := [3]float64{mv[0] - float64(along*d[0]), mv[1] - float64(along*d[1]), mv[2] - float64(along*d[2])}
	return math.Sqrt(phaseDot(p, p)), length, -along, err
}

func axisDistance(t float64) (float64, error) {
	p, _, _, e := axisGeometry(t)
	return p / EarthEquatorialRadiusKm, e
}

func greatestSolar(jd float64) (SolarEclipse, bool, error) {
	perp, length, behind, err := axisGeometry(jd)
	distance := perp / EarthEquatorialRadiusKm
	radius := moonRadiusKm + float64(behind*(sunRadiusKm+moonRadiusKm)/length)
	kind := SolarEclipseKindPartial
	if distance < 1 && perp < EarthEquatorialRadiusKm {
		near := behind - math.Sqrt(float64(EarthEquatorialRadiusKm*EarthEquatorialRadiusKm)-float64(perp*perp))
		if moonRadiusKm*(near+length) > sunRadiusKm*near {
			kind = SolarEclipseKindTotal
		} else {
			kind = SolarEclipseKindAnnular
		}
	}
	return SolarEclipse{kind, jd, distance}, perp < EarthEquatorialRadiusKm+radius, err
}

// NextSolarEclipse searches eight new Moons after TT jdTt, minimizing axis distance within +/-0.25 day. AxisDistance is Earth radii; InvalidInputError names jd_tt for invalid dates/samples; NoConvergenceError means no bracket/eclipse.
func NextSolarEclipse(jdTt float64) (SolarEclipse, error) {
	return nextEclipse(jdTt, QuarterNew, axisDistance, greatestSolar)
}

// localSolarBracket is the bisection width for the maximum and the contacts, 2^-30 day.
const localSolarBracket = 1.0 / 1_073_741_824.0

type localObserver struct {
	deltaT, latitude, longitude, rhoSin, rhoCos float64
}

type localDisks struct {
	separation, sun, moon, sunAltitude float64
}

func localMid(a, b float64) float64 { return (a + b) / 2 }

func localSub(a, b [3]float64) [3]float64 {
	return [3]float64{a[0] - b[0], a[1] - b[1], a[2] - b[2]}
}

func localNorm(v [3]float64) float64 { return math.Sqrt(phaseDot(v, v)) }

func localCross(a, b [3]float64) [3]float64 {
	return [3]float64{
		float64(a[1]*b[2]) - float64(a[2]*b[1]),
		float64(a[2]*b[0]) - float64(a[0]*b[2]),
		float64(a[0]*b[1]) - float64(a[1]*b[0]),
	}
}

// localEquatorial rotates an ecliptic vector of date into equatorial kilometres.
func localEquatorial(longitude, latitude, distance, se, ce float64) [3]float64 {
	sl, cl := math.Sincos(longitude)
	sb, cb := math.Sincos(latitude)
	y := cb * sl
	return [3]float64{
		distance * cb * cl,
		distance * (float64(y*ce) - float64(sb*se)),
		distance * (float64(y*se) + float64(sb*ce)),
	}
}

func (o localObserver) disks(jdTt float64) (localDisks, error) {
	moon, err := NewMoonPosition(jdTt)
	if err != nil {
		return localDisks{}, err
	}
	sun, err := NewSunPosition(jdTt)
	if err != nil {
		return localDisks{}, err
	}
	obliquity, err := MeanObliquity(jdTt)
	if err != nil {
		return localDisks{}, err
	}
	nut, err := NewNutation(jdTt)
	if err != nil {
		return localDisks{}, err
	}
	se, ce := math.Sincos(float64(obliquity) + nut.Obliquity)
	jdUt1, err := Ut1FromTt(jdTt, o.deltaT)
	if err != nil {
		return localDisks{}, err
	}
	gast, err := GreenwichApparentSiderealTime(jdUt1, jdTt)
	if err != nil {
		return localDisks{}, err
	}
	st, ct := math.Sincos(float64(gast) + o.longitude)
	sp, cp := math.Sincos(o.latitude)
	radius := EarthEquatorialRadiusKm
	observer := [3]float64{
		radius * o.rhoCos * ct,
		radius * o.rhoCos * st,
		radius * o.rhoSin,
	}
	s := localSub(localEquatorial(sun.ApparentLongitude, 0, sun.Distance*AstronomicalUnitKm, se, ce), observer)
	m := localSub(localEquatorial(moon.ApparentLongitude, moon.Latitude, moon.Distance, se, ce), observer)
	sunRange := localNorm(s)
	up := [3]float64{cp * ct, cp * st, sp}
	return localDisks{
		separation:  math.Atan2(localNorm(localCross(s, m)), phaseDot(s, m)),
		sun:         math.Asin(sunRadiusKm / sunRange),
		moon:        math.Asin(moonRadiusKm / localNorm(m)),
		sunAltitude: math.Asin(phaseDot(s, up) / sunRange),
	}, nil
}

func (o localObserver) at(jdTt float64) (LocalContact, error) {
	d, err := o.disks(jdTt)
	if err != nil {
		return LocalContact{}, err
	}
	return LocalContact{JdTt: jdTt, SunAltitude: d.sunAltitude}, nil
}

func (o localObserver) gap(t float64, inner bool) (float64, error) {
	d, err := o.disks(t)
	if err != nil {
		return 0, err
	}
	limit := float64(d.sun) + d.moon
	if inner {
		limit = math.Abs(d.moon - d.sun)
	}
	return d.separation - limit, nil
}

func (o localObserver) contact(top, end float64, inner bool) (LocalContact, error) {
	outside, err := o.gap(end, inner)
	if err != nil {
		return LocalContact{}, err
	}
	if outside <= 0 {
		return LocalContact{}, &NoConvergenceError{"a contact is outside the search window"}
	}
	insideT, outsideT := top, end
	for math.Abs(outsideT-insideT) > localSolarBracket {
		mid := localMid(insideT, outsideT)
		g, err := o.gap(mid, inner)
		if err != nil {
			return LocalContact{}, err
		}
		if g < 0 {
			insideT = mid
		} else {
			outsideT = mid
		}
	}
	return o.at(localMid(insideT, outsideT))
}

func (o localObserver) separationSquare(t float64) (float64, error) {
	d, err := o.disks(t)
	if err != nil {
		return 0, err
	}
	return d.separation * d.separation, nil
}

// maximum is the least topocentric separation within jdTt +/- 0.25 day.
func (o localObserver) maximum(jdTt float64) (float64, error) {
	const step = 1.0 / 96.0
	best, least := jdTt, math.Inf(1)
	for i := -24; i <= 24; i++ {
		t := float64(float64(i)*step) + jdTt
		value, err := o.separationSquare(t)
		if err != nil {
			return 0, err
		}
		if value < least {
			best, least = t, value
		}
	}
	const h = 1.0 / 65_536.0
	a, b := best-step, best+step
	for b-a > localSolarBracket {
		mid := localMid(a, b)
		later, err := o.separationSquare(float64(mid) + h)
		if err != nil {
			return 0, err
		}
		earlier, err := o.separationSquare(mid - h)
		if err != nil {
			return 0, err
		}
		if later < earlier {
			a = mid
		} else {
			b = mid
		}
	}
	return localMid(a, b), nil
}

func localSolarKind(central bool, moonLarger bool) LocalSolarEclipseKind {
	if !central {
		return LocalSolarEclipseKindPartial
	}
	if moonLarger {
		return LocalSolarEclipseKindTotal
	}
	return LocalSolarEclipseKindAnnular
}

// NewLocalSolarEclipse returns contact times and magnitude of a solar eclipse for one observer.
// jdTt is a TT Julian day near the eclipse, within JDSpan of J2000 and with room for the search.
// deltaT is TT-UT1 in seconds. latitude (north) and longitude (east) are radians. heightM is metres in [-10000, 100000].
// A nil result means the disks do not overlap within the search. SunAltitude is geometric, without refraction; negative means below the horizon.
// InvalidInputError names, in order, jd_tt, delta_t, latitude, longitude, height_m. NoConvergenceError means a contact is outside jd of the maximum +/- 0.25 day.
func NewLocalSolarEclipse(jdTt, deltaT, latitude, longitude, heightM float64) (*LocalSolarEclipse, error) {
	if err := firstError(checkJd("jd_tt", jdTt), checkDeltaT("delta_t", deltaT), checkLatitude("latitude", latitude), checkFinite("longitude", longitude), checkObserverHeight(heightM)); err != nil {
		return nil, err
	}
	place := observerPosition(latitude, heightM)
	observer := localObserver{deltaT, latitude, wrapTau(longitude), place.RhoSin, place.RhoCos}
	top, err := observer.maximum(jdTt)
	if err != nil {
		return nil, err
	}
	d, err := observer.disks(top)
	if err != nil {
		return nil, err
	}
	if d.separation >= float64(d.sun)+d.moon {
		return nil, nil
	}
	central := d.separation < math.Abs(d.moon-d.sun)
	maximum, err := observer.at(top)
	if err != nil {
		return nil, err
	}
	first, err := observer.contact(top, top-0.25, false)
	if err != nil {
		return nil, err
	}
	fourth, err := observer.contact(top, top+0.25, false)
	if err != nil {
		return nil, err
	}
	var second, third *LocalContact
	if central {
		c2, err := observer.contact(top, top-0.25, true)
		if err != nil {
			return nil, err
		}
		c3, err := observer.contact(top, top+0.25, true)
		if err != nil {
			return nil, err
		}
		second, third = &c2, &c3
	}
	return &LocalSolarEclipse{
		Kind:          localSolarKind(central, d.moon > d.sun),
		Maximum:       maximum,
		Magnitude:     (float64(d.sun) + d.moon - d.separation) / (2 * d.sun),
		MoonSunRatio:  d.moon / d.sun,
		FirstContact:  first,
		SecondContact: second,
		ThirdContact:  third,
		FourthContact: fourth,
	}, nil
}
