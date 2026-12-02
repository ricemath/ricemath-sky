package sky

import "math"

// MoonIllumination holds apparent angular separation and phase angle in radians,
// and the dimensionless fraction cos(PhaseAngle/2)^2. It carries no error state.
type MoonIllumination struct{ Elongation, PhaseAngle, IlluminatedFraction float64 }

// Quarter is a principal apparent longitude difference, in multiples of pi/2.
// It carries no error state.
type Quarter int

const (
	// QuarterNew denotes equal apparent longitudes (zero radians).
	QuarterNew Quarter = iota
	// QuarterFirstQuarter denotes a longitude difference of pi/2 radians.
	QuarterFirstQuarter
	// QuarterFull denotes a longitude difference of pi radians.
	QuarterFull
	// QuarterLastQuarter denotes a longitude difference of 3pi/2 radians.
	QuarterLastQuarter
)

// String returns the phase name, or Unknown for an unrecognised value; it cannot fail.
func (q Quarter) String() string {
	switch q {
	case QuarterNew:
		return "New"
	case QuarterFirstQuarter:
		return "FirstQuarter"
	case QuarterFull:
		return "Full"
	case QuarterLastQuarter:
		return "LastQuarter"
	}
	return "Unknown"
}

// MoonQuarter holds the principal longitude phase and its TT Julian day; no error state.
type (
	MoonQuarter struct {
		Quarter Quarter
		JdTt    float64
	}
	// MoonApsis holds a distance extremum: Perigee selects the minimum, JdTt is a TT
	// Julian day and Distance is kilometres. It carries no error state.
	MoonApsis struct {
		Perigee        bool
		JdTt, Distance float64
	}
	// MoonNode holds an ecliptic latitude zero crossing at a TT Julian day.
	// Ascending means south to north; it carries no error state.
	MoonNode struct {
		Ascending bool
		JdTt      float64
	}
)

// LunarEclipseKind denotes the deepest shadow reached by the lunar disk; no units or error state.
type LunarEclipseKind int

const (
	// LunarEclipseKindPenumbral denotes a disk entering only the penumbra.
	LunarEclipseKindPenumbral LunarEclipseKind = iota
	// LunarEclipseKindPartial denotes a disk partly inside the umbra.
	LunarEclipseKindPartial
	// LunarEclipseKindTotal denotes a disk wholly inside the umbra.
	LunarEclipseKindTotal
)

// String returns the shadow kind name, or Unknown; it cannot fail.
func (k LunarEclipseKind) String() string {
	switch k {
	case LunarEclipseKindPenumbral:
		return "Penumbral"
	case LunarEclipseKindPartial:
		return "Partial"
	case LunarEclipseKindTotal:
		return "Total"
	}
	return "Unknown"
}

// LunarEclipse holds greatest eclipse: JdTt is a TT Julian day, Separation is
// antisolar angular separation in radians, and magnitudes are fractions of a lunar
// diameter inside each shadow (umbral may be negative). It carries no error state.
type LunarEclipse struct {
	Kind                                                  LunarEclipseKind
	JdTt, Separation, UmbralMagnitude, PenumbralMagnitude float64
}

// SolarEclipseKind classifies shadow-axis contact with a spherical Earth; no units or error state.
type SolarEclipseKind int

const (
	// SolarEclipseKindPartial denotes a shadow axis missing Earth while the penumbra touches.
	SolarEclipseKindPartial SolarEclipseKind = iota
	// SolarEclipseKindAnnular denotes axis contact with a smaller apparent Moon than Sun.
	SolarEclipseKindAnnular
	// SolarEclipseKindTotal denotes axis contact with a larger apparent Moon than Sun.
	SolarEclipseKindTotal
)

// String returns the eclipse kind name, or Unknown; it cannot fail.
func (k SolarEclipseKind) String() string {
	switch k {
	case SolarEclipseKindPartial:
		return "Partial"
	case SolarEclipseKindAnnular:
		return "Annular"
	case SolarEclipseKindTotal:
		return "Total"
	}
	return "Unknown"
}

// SolarEclipse holds greatest eclipse at a TT Julian day, with AxisDistance in
// Earth equatorial radii from the geocentre. It carries no error state.
type SolarEclipse struct {
	Kind               SolarEclipseKind
	JdTt, AxisDistance float64
}

const (
	phaseWidth   = 1.0 / 1073741824.0
	phaseOffset  = 1.0 / 128.0
	sunRadiusKm  = 695700.0
	moonRadiusKm = 1737.4
)

// NewMoonIllumination uses apparent positions, atan2(R sin(psi), Delta-R cos(psi)),
// and cos(i/2)^2 to return angles in [0, pi] radians and a fraction in [0, 1].
// jdTt is a TT Julian day; InvalidInputError names jd_tt for a non-finite or
// out-of-model-range start. Position and illumination errors propagate unchanged.
func NewMoonIllumination(jdTt float64) (MoonIllumination, error) {
	if err := checkJd("jd_tt", jdTt); err != nil {
		return MoonIllumination{}, err
	}
	s, err := NewSunPosition(jdTt)
	if err != nil {
		return MoonIllumination{}, err
	}
	m, err := NewMoonPosition(jdTt)
	if err != nil {
		return MoonIllumination{}, err
	}
	elongation, err := AngularSeparation(s.ApparentLongitude, 0, m.ApparentLongitude, m.Latitude)
	if err != nil {
		return MoonIllumination{}, err
	}
	angle, err := PhaseAngle(elongation, s.Distance*AstronomicalUnitKm, m.Distance)
	if err != nil {
		return MoonIllumination{}, err
	}
	fraction, err := IlluminatedFraction(angle)
	if err != nil {
		return MoonIllumination{}, err
	}
	return MoonIllumination{elongation, angle, fraction}, nil
}

func longitudeDifference(jdTt float64) (float64, error) {
	m, err := NewMoonPosition(jdTt)
	if err != nil {
		return 0, err
	}
	s, err := NewSunPosition(jdTt)
	if err != nil {
		return 0, err
	}
	return wrapTau(m.ApparentLongitude - s.ApparentLongitude), nil
}

func phaseResidual(jdTt, target float64) (float64, error) {
	q, err := longitudeDifference(jdTt)
	if err != nil {
		return 0, err
	}
	r := wrapTau(q - target)
	if r > math.Pi {
		r -= 2 * math.Pi
	}
	return r, nil
}

// phaseBisect preserves the one-day bracket midpoint arithmetic and evaluation order.
func phaseBisect(a, b float64, rising bool, value func(float64) (float64, error)) (float64, error) {
	for b-a > phaseWidth {
		mid := (a + b) / 2
		v, err := value(mid)
		if err != nil {
			return 0, err
		}
		if (v < 0) == rising {
			a = mid
		} else {
			b = mid
		}
	}
	return (a + b) / 2, nil
}

// NextMoonQuarter finds the next pi/2 apparent-longitude threshold strictly after
// jdTt (TT Julian day), scanning ten daily steps and bisecting to 2^-30 day.
// InvalidInputError names jd_tt for invalid starts or samples; position errors
// propagate. NoConvergenceError means no quarter was bracketed in ten days.
func NextMoonQuarter(jdTt float64) (MoonQuarter, error) {
	if err := checkJd("jd_tt", jdTt); err != nil {
		return MoonQuarter{}, err
	}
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
	a := jdTt
	ga, err := value(a)
	if err != nil {
		return MoonQuarter{}, err
	}
	for i := 0; i < 10; i++ {
		b := a + 1
		gb, err := value(b)
		if err != nil {
			return MoonQuarter{}, err
		}
		if ga < 0 && gb >= 0 {
			jd, err := phaseBisect(a, b, true, value)
			if err != nil {
				return MoonQuarter{}, err
			}
			return MoonQuarter{Quarter(k % 4), jd}, nil
		}
		a, ga = b, gb
	}
	return MoonQuarter{}, &NoConvergenceError{"no lunar quarter bracketed in ten days"}
}

func lunarValue(t float64, apsis bool) (float64, error) {
	if !apsis {
		m, err := NewMoonPosition(t)
		return m.Latitude, err
	}
	after, err := NewMoonPosition(t + phaseOffset)
	if err != nil {
		return 0, err
	}
	before, err := NewMoonPosition(t - phaseOffset)
	if err != nil {
		return 0, err
	}
	return after.Distance - before.Distance, nil
}

func lunarCrossing(jdTt float64, apsis bool) (float64, bool, error) {
	if err := checkJd("jd_tt", jdTt); err != nil {
		return 0, false, err
	}
	value := func(t float64) (float64, error) { return lunarValue(t, apsis) }
	step, steps := 1.0, 16
	if apsis {
		step, steps = .25, 80
	}
	a := jdTt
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
		if (ga < 0 && gb >= 0) || (ga > 0 && gb <= 0) {
			rising := ga < 0
			jd, err := phaseBisect(a, b, rising, value)
			return jd, rising, err
		}
		a, ga = b, gb
	}
	return 0, false, &NoConvergenceError{"no lunar event bracketed within the scan limit"}
}

// NextMoonApsis finds the next distance extremum after jdTt (TT Julian day),
// scanning d(t+2^-7)-d(t-2^-7) in 80 quarter-day steps and bisecting to 2^-30 day.
// Distance is kilometres. InvalidInputError names jd_tt for invalid starts or
// samples; NoConvergenceError means the scan found no bracket. Position errors propagate.
func NextMoonApsis(jdTt float64) (MoonApsis, error) {
	jd, perigee, err := lunarCrossing(jdTt, true)
	if err != nil {
		return MoonApsis{}, err
	}
	m, err := NewMoonPosition(jd)
	if err != nil {
		return MoonApsis{}, err
	}
	return MoonApsis{perigee, jd, m.Distance}, nil
}

// NextMoonNode finds the next latitude zero after jdTt (TT Julian day), scanning
// sixteen daily steps and bisecting to 2^-30 day. InvalidInputError names jd_tt
// for invalid starts or samples; NoConvergenceError means no bracket was found.
func NextMoonNode(jdTt float64) (MoonNode, error) {
	jd, ascending, err := lunarCrossing(jdTt, false)
	if err != nil {
		return MoonNode{}, err
	}
	return MoonNode{ascending, jd}, nil
}

// LunarShadowRadii returns umbra and penumbra angular radii in radians using
// 1.02*(lunar parallax + solar parallax -/+ solar semidiameter), with solar
// semidiameter 959.63/r_au arcsec. jdTt is a TT Julian day. InvalidInputError
// names jd_tt for invalid starts; position errors propagate unchanged.
func LunarShadowRadii(jdTt float64) (float64, float64, error) {
	if err := checkJd("jd_tt", jdTt); err != nil {
		return 0, 0, err
	}
	m, err := NewMoonPosition(jdTt)
	if err != nil {
		return 0, 0, err
	}
	s, err := NewSunPosition(jdTt)
	if err != nil {
		return 0, 0, err
	}
	parallax := m.Parallax + math.Asin(6378.14/(s.Distance*AstronomicalUnitKm))
	semidiameter := float64(959.63*math.Pi) / (180 * 3600 * s.Distance)
	return 1.02 * (parallax - semidiameter), 1.02 * (parallax + semidiameter), nil
}

func shadowSeparation(jdTt float64) (float64, error) {
	m, err := NewMoonPosition(jdTt)
	if err != nil {
		return 0, err
	}
	s, err := NewSunPosition(jdTt)
	if err != nil {
		return 0, err
	}
	return AngularSeparation(m.ApparentLongitude, m.Latitude, wrapTau(s.ApparentLongitude+math.Pi), 0)
}

func eclipseMinimum(center float64, value func(float64) (float64, error), reason string) (float64, error) {
	difference := func(t float64) (float64, error) {
		after, err := value(t + phaseOffset)
		if err != nil {
			return 0, err
		}
		before, err := value(t - phaseOffset)
		if err != nil {
			return 0, err
		}
		return after - before, nil
	}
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
	return phaseBisect(a, b, true, difference)
}

func greatestLunar(full float64) (LunarEclipse, error) {
	jd, err := eclipseMinimum(full, shadowSeparation, "no shadow minimum bracketed near full Moon")
	if err != nil {
		return LunarEclipse{}, err
	}
	separation, err := shadowSeparation(jd)
	if err != nil {
		return LunarEclipse{}, err
	}
	u, p, err := LunarShadowRadii(jd)
	if err != nil {
		return LunarEclipse{}, err
	}
	m, err := NewMoonPosition(jd)
	if err != nil {
		return LunarEclipse{}, err
	}
	radius := math.Asin(moonRadiusKm / m.Distance)
	kind := LunarEclipseKindPenumbral
	if separation <= u-radius {
		kind = LunarEclipseKindTotal
	} else if separation < u+radius {
		kind = LunarEclipseKindPartial
	}
	return LunarEclipse{kind, jd, separation, (u + radius - separation) / (2 * radius), (p + radius - separation) / (2 * radius)}, nil
}

func phaseAfter(cursor float64, wanted Quarter) (float64, float64, error) {
	for {
		q, err := NextMoonQuarter(cursor)
		if err != nil {
			return 0, 0, err
		}
		cursor = q.JdTt + 1e-7
		if q.Quarter == wanted {
			return q.JdTt, cursor, nil
		}
	}
}

// NextLunarEclipse searches at most eight subsequent full Moons after jdTt (TT
// Julian day), minimizing antisolar separation within +/-0.25 day by centered
// differences and bisection to 2^-30 day. Magnitudes use lunar diameters.
// InvalidInputError names jd_tt for invalid starts or samples. NoConvergenceError
// means no minimum bracket or no eclipse; position errors propagate unchanged.
func NextLunarEclipse(jdTt float64) (LunarEclipse, error) {
	if err := checkJd("jd_tt", jdTt); err != nil {
		return LunarEclipse{}, err
	}
	cursor := jdTt
	for i := 0; i < 8; i++ {
		full, next, err := phaseAfter(cursor, QuarterFull)
		if err != nil {
			return LunarEclipse{}, err
		}
		cursor = next
		e, err := greatestLunar(full)
		if err != nil {
			return LunarEclipse{}, err
		}
		if e.JdTt > jdTt && e.PenumbralMagnitude > 0 {
			return e, nil
		}
	}
	return LunarEclipse{}, &NoConvergenceError{"no lunar eclipse among eight full Moons"}
}

func phaseDot(a, b [3]float64) float64 {
	return float64(a[0]*b[0]) + float64(a[1]*b[1]) + float64(a[2]*b[2])
}

func axisGeometry(jdTt float64) (float64, float64, float64, error) {
	m, err := NewMoonPosition(jdTt)
	if err != nil {
		return 0, 0, 0, err
	}
	s, err := NewSunPosition(jdTt)
	if err != nil {
		return 0, 0, 0, err
	}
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
	return math.Sqrt(phaseDot(p, p)), length, -along, nil
}

func axisDistance(jdTt float64) (float64, error) {
	perp, _, _, err := axisGeometry(jdTt)
	return perp / EarthEquatorialRadiusKm, err
}

func greatestSolar(newMoon float64) (SolarEclipse, bool, error) {
	jd, err := eclipseMinimum(newMoon, axisDistance, "no axis minimum bracketed near new Moon")
	if err != nil {
		return SolarEclipse{}, false, err
	}
	perp, length, behind, err := axisGeometry(jd)
	if err != nil {
		return SolarEclipse{}, false, err
	}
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
	return SolarEclipse{kind, jd, distance}, perp < EarthEquatorialRadiusKm+radius, nil
}

// NextSolarEclipse searches eight subsequent new Moons after jdTt (TT Julian
// day), minimizing shadow-axis distance within +/-0.25 day to 2^-30 day.
// It uses a spherical Earth and Sun/Moon radii 695700/1737.4 km; AxisDistance is
// in Earth radii. InvalidInputError names jd_tt for invalid starts or samples.
// NoConvergenceError means no minimum bracket or eclipse; position errors propagate.
func NextSolarEclipse(jdTt float64) (SolarEclipse, error) {
	if err := checkJd("jd_tt", jdTt); err != nil {
		return SolarEclipse{}, err
	}
	cursor := jdTt
	for i := 0; i < 8; i++ {
		newMoon, next, err := phaseAfter(cursor, QuarterNew)
		if err != nil {
			return SolarEclipse{}, err
		}
		cursor = next
		e, touches, err := greatestSolar(newMoon)
		if err != nil {
			return SolarEclipse{}, err
		}
		if e.JdTt > jdTt && touches {
			return e, nil
		}
	}
	return SolarEclipse{}, &NoConvergenceError{"no solar eclipse among eight new Moons"}
}
