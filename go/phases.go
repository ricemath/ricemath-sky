package sky

import "math"

// MoonIllumination holds elongation and phase angle in radians, and cos(PhaseAngle/2)^2; no error state.
type MoonIllumination struct{ Elongation, PhaseAngle, IlluminatedFraction float64 }

// Quarter is apparent longitude difference in pi/2 units; no error state.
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
	return phaseName(int(q), "New", "FirstQuarter", "Full", "LastQuarter")
}

func phaseName(index int, names ...string) string {
	if index < 0 || index >= len(names) {
		return "Unknown"
	}
	return names[index]
}

// MoonQuarter holds the principal longitude phase and its TT Julian day; no error state.
type (
	MoonQuarter struct {
		Quarter Quarter
		JdTt    float64
	}
	// MoonApsis holds a distance extremum in kilometres at TT JdTt; Perigee selects the minimum; no error state.
	MoonApsis struct {
		Perigee        bool
		JdTt, Distance float64
	}
	// MoonNode holds a latitude zero at TT JdTt; Ascending means south to north; no error state.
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
func (k LunarEclipseKind) String() string { return phaseName(int(k), "Penumbral", "Partial", "Total") }

// LunarEclipse holds TT JdTt, antisolar Separation in radians and shadow magnitudes in lunar diameters; no error state.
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
func (k SolarEclipseKind) String() string { return phaseName(int(k), "Partial", "Annular", "Total") }

// SolarEclipse holds TT JdTt and shadow AxisDistance in Earth equatorial radii; no error state.
type SolarEclipse struct {
	Kind               SolarEclipseKind
	JdTt, AxisDistance float64
}

const (
	phaseOffset  = 1.0 / 128.0
	sunRadiusKm  = 695700.0
	moonRadiusKm = 1737.4
)

// NewMoonIllumination uses atan2(R sin(psi), Delta-R cos(psi)) and cos(i/2)^2 for radians and disk fraction.
// jdTt is TT; InvalidInputError names jd_tt for nonfinite/out-of-model dates; position/geometry errors propagate.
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
	return MoonIllumination{elongation, angle, fraction}, err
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

// phaseRoot reuses the rise/set bisection with the same midpoint arithmetic and 2^-30-day width.
func phaseRoot(a, b float64, rising bool, value func(float64) (float64, error)) (float64, error) {
	t, err := eventBisect(a, b, rising, value)
	if err != nil {
		return 0, err
	}
	return *t, nil
}

// NextMoonQuarter scans ten daily longitude thresholds pi/2 after TT jdTt, bisecting to 2^-30 day.
// InvalidInputError names jd_tt for invalid dates/samples; position errors propagate; NoConvergenceError means no bracket.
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

func lunarDistance(t float64) (float64, error) {
	m, err := NewMoonPosition(t)
	return m.Distance, err
}

func lunarLatitude(t float64) (float64, error) {
	m, err := NewMoonPosition(t)
	return m.Latitude, err
}

func phaseScan(a, step float64, steps int, value func(float64) (float64, error), risingOnly bool) (float64, bool, error) {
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

// NextMoonApsis scans 80 quarter-days for d(t+2^-7)-d(t-2^-7)=0 after TT jdTt; Distance is kilometres.
// InvalidInputError names jd_tt for invalid dates/samples; position errors propagate; NoConvergenceError means no bracket.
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

// NextMoonNode scans sixteen days for latitude zero after TT jdTt, bisecting to 2^-30 day.
// InvalidInputError names jd_tt for invalid dates/samples; position errors propagate; NoConvergenceError means no bracket.
func NextMoonNode(jdTt float64) (MoonNode, error) {
	jd, ascending, err := phaseScan(jdTt, 1, 16, lunarLatitude, false)
	return MoonNode{ascending, jd}, err
}

// LunarShadowRadii returns 1.02*(lunar+solar parallax -/+ solar semidiameter) in radians at TT jdTt.
// Solar semidiameter is 959.63/r_au arcsec; InvalidInputError names jd_tt for invalid dates; position errors propagate.
func LunarShadowRadii(jdTt float64) (float64, float64, error) {
	if err := checkJd("jd_tt", jdTt); err != nil {
		return 0, 0, err
	}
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
	if err != nil {
		return 0, err
	}
	return AngularSeparation(m.ApparentLongitude, m.Latitude, wrapTau(s.ApparentLongitude+math.Pi), 0)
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

func greatestLunar(full float64) (LunarEclipse, float64, bool, error) {
	jd, err := eclipseMinimum(full, shadowSeparation, "no shadow minimum bracketed near full Moon")
	if err != nil {
		return LunarEclipse{}, 0, false, err
	}
	separation, err := shadowSeparation(jd)
	if err != nil {
		return LunarEclipse{}, 0, false, err
	}
	u, p, err := LunarShadowRadii(jd)
	if err != nil {
		return LunarEclipse{}, 0, false, err
	}
	m, err := NewMoonPosition(jd)
	if err != nil {
		return LunarEclipse{}, 0, false, err
	}
	radius := math.Asin(moonRadiusKm / m.Distance)
	kind := LunarEclipseKindPenumbral
	if separation <= u-radius {
		kind = LunarEclipseKindTotal
	} else if separation < u+radius {
		kind = LunarEclipseKindPartial
	}
	return LunarEclipse{kind, jd, separation, (u + radius - separation) / (2 * radius), (p + radius - separation) / (2 * radius)}, jd, (p+radius-separation)/(2*radius) > 0, nil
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

// NextLunarEclipse searches eight full Moons after TT jdTt, minimizing antisolar separation within +/-0.25 day.
// Magnitudes use lunar diameters; InvalidInputError names jd_tt for invalid dates/samples; NoConvergenceError means no bracket/eclipse.
func NextLunarEclipse(jdTt float64) (LunarEclipse, error) {
	return nextEclipse(jdTt, QuarterFull, greatestLunar)
}

func nextEclipse[T any](jdTt float64, wanted Quarter, greatest func(float64) (T, float64, bool, error)) (T, error) {
	var zero T
	if err := checkJd("jd_tt", jdTt); err != nil {
		return zero, err
	}
	cursor := jdTt
	for i := 0; i < 8; i++ {
		phase, next, err := phaseAfter(cursor, wanted)
		if err != nil {
			return zero, err
		}
		cursor = next
		e, jd, touches, err := greatest(phase)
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

func axisGeometry(jdTt float64) (float64, float64, float64, error) {
	m, s, err := phaseBodies(jdTt)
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

func greatestSolar(newMoon float64) (SolarEclipse, float64, bool, error) {
	jd, err := eclipseMinimum(newMoon, axisDistance, "no axis minimum bracketed near new Moon")
	if err != nil {
		return SolarEclipse{}, 0, false, err
	}
	perp, length, behind, err := axisGeometry(jd)
	if err != nil {
		return SolarEclipse{}, 0, false, err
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
	return SolarEclipse{kind, jd, distance}, jd, perp < EarthEquatorialRadiusKm+radius, nil
}

// NextSolarEclipse searches eight new Moons after TT jdTt, minimizing axis distance within +/-0.25 day.
// AxisDistance is Earth radii; InvalidInputError names jd_tt for invalid dates/samples; NoConvergenceError means no bracket/eclipse.
func NextSolarEclipse(jdTt float64) (SolarEclipse, error) {
	return nextEclipse(jdTt, QuarterNew, greatestSolar)
}
