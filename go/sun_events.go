package sky

import "math"

// Twilight selects a solar depression in radians: civil -6*pi/180,
// nautical -12*pi/180 or astronomical -18*pi/180. NewTwilight rejects other values.
type Twilight int

const (
	// TwilightCivil selects a solar centre 6 degrees below the horizon.
	TwilightCivil Twilight = iota
	// TwilightNautical selects a solar centre 12 degrees below the horizon.
	TwilightNautical
	// TwilightAstronomical selects a solar centre 18 degrees below the horizon.
	TwilightAstronomical
)

// String returns the depression's name, or "unknown" for an invalid kind; it has no errors.
func (kind Twilight) String() string {
	switch kind {
	case TwilightCivil:
		return "civil"
	case TwilightNautical:
		return "nautical"
	case TwilightAstronomical:
		return "astronomical"
	default:
		return "unknown"
	}
}

func sunBody(jdTt, standardAltitude float64) (BodyState, error) {
	sun, err := NewSunPosition(jdTt)
	if err != nil {
		return BodyState{}, err
	}
	return BodyState{sun.RightAscension, sun.Declination, standardAltitude}, nil
}

// SunRiseSet finds sunrise, solar noon and sunset as UT1 Julian days using
// RiseTransitSet and the apparent Sun at standard altitude -50 arcminutes.
// deltaT is TT-UT1 seconds; latitude and east-positive longitude are radians.
// Missing crossings are nil. InvalidInputError checks jd_ut1_start, delta_t,
// latitude and longitude in order. Solar model and search errors propagate,
// including sampled dates outside the model range and NoValueError for invalid states.
func SunRiseSet(jdUt1Start float64, deltaT float64, latitude float64, longitude float64) (DayEvents, error) {
	return RiseTransitSet(jdUt1Start, deltaT, latitude, longitude, func(jdTt float64) (BodyState, error) {
		return sunBody(jdTt, SunRiseSetAltitude)
	})
}

// NewTwilight finds dawn, solar noon and dusk as UT1 Julian days using the
// apparent Sun at -6, -12 or -18 degrees, converted by degrees*(pi/180).
// deltaT is TT-UT1 seconds; latitude and east-positive longitude are radians.
// Missing crossings are nil. InvalidInputError checks jd_ut1_start, delta_t,
// latitude and longitude in order; an invalid kind is rejected before searching.
// Solar model and search errors propagate, including out-of-range sampled dates
// and NoValueError for invalid states.
func NewTwilight(jdUt1Start float64, deltaT float64, latitude float64, longitude float64, kind Twilight) (DayEvents, error) {
	if kind < TwilightCivil || kind > TwilightAstronomical {
		return DayEvents{}, firstError(
			checkJd("jd_ut1_start", jdUt1Start),
			checkDeltaT("delta_t", deltaT),
			checkLatitude("latitude", latitude),
			inputCheck("longitude", math.Abs(longitude) <= 2*math.Pi, "must be finite and at most 2 pi in magnitude"),
			&InvalidInputError{"kind", "must be civil, nautical or astronomical"},
		)
	}
	degrees := []float64{-6, -12, -18}[kind]
	altitude := degrees * (float64(math.Pi) / 180)
	return RiseTransitSet(jdUt1Start, deltaT, latitude, longitude, func(jdTt float64) (BodyState, error) {
		return sunBody(jdTt, altitude)
	})
}

func solarResidual(jdTt, target float64) (float64, error) {
	sun, err := NewSunPosition(jdTt)
	if err != nil {
		return 0, err
	}
	r := wrapTau(sun.ApparentLongitude - target)
	if r > math.Pi {
		r -= 2 * math.Pi
	}
	return r, nil
}

// NextSolarLongitude finds the first strictly later TT Julian day at the given
// apparent solar longitude in radians, wrapped to [0,2*pi). It brackets the
// residual in (-pi,pi] with up to 370 daily samples and bisects to 2^-30 day.
// InvalidInputError checks jd_tt in the model range, then finite longitude;
// sample errors propagate. NoConvergenceError means no crossing was bracketed.
func NextSolarLongitude(jdTt float64, longitude float64) (float64, error) {
	if err := firstError(checkJd("jd_tt", jdTt), checkFinite("longitude", longitude)); err != nil {
		return 0, err
	}
	target := wrapTau(longitude)
	a := jdTt
	ra, err := solarResidual(a, target)
	if err != nil {
		return 0, err
	}
	for i := 0; i < 370; i++ {
		b := a + 1
		rb, e := solarResidual(b, target)
		if e != nil {
			return 0, e
		}
		if ra < 0 && rb >= 0 && rb-ra < 1 {
			root, e := eventBisect(a, b, true, func(t float64) (float64, error) { return solarResidual(t, target) })
			if e != nil {
				return 0, e
			}
			return *root, nil
		}
		a, ra = b, rb
	}
	return 0, &NoConvergenceError{"no solar longitude crossing bracketed in 370 days"}
}

// EquinoxSolstice returns a seasonal TT Julian day by searching from day 1 of
// month 3+3*k for apparent longitude k*pi/2 radians: March, June, September,
// December for k=0..3. InvalidInputError checks year (-9999..9999), then k;
// calendar and solar search errors propagate, including model range violations.
func EquinoxSolstice(year int32, k uint32) (float64, error) {
	if err := inputCheck("year", year >= -9999 && year <= 9999, "must be in -9999 ..= 9999"); err != nil {
		return 0, err
	}
	if err := inputCheck("k", k <= 3, "must be in 0 ..= 3"); err != nil {
		return 0, err
	}
	jd, err := JulianDay(year, 3+3*k, 1)
	if err != nil {
		return 0, err
	}
	return NextSolarLongitude(jd, float64(k)*(float64(math.Pi)/2))
}
