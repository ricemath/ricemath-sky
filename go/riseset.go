package sky

import "math"

// BodyState supplies apparent RightAscension, Declination and StandardAltitude
// in radians. The latter defines g=altitude-StandardAltitude for rise/set.
// RiseTransitSet returns NoValueError for nonfinite fields or |Declination|>pi/2.
type BodyState struct{ RightAscension, Declination, StandardAltitude float64 }

// DayEvents holds first Rise, upper Transit and Set as UT1 Julian days, each nil
// when absent. RiseTransitSet finds sign crossings by hourly samples and bisection;
// errors are returned separately from absent events.
type DayEvents struct{ Rise, Transit, Set *float64 }

func eventPlace(t, dt, lat, lon float64, body func(float64) (BodyState, error)) (float64, float64, error) {
	tt := t + dt/SecondsPerDay
	s, e := body(tt)
	if e != nil {
		return 0, 0, e
	}
	if checkFinite("", s.RightAscension) != nil || checkLatitude("", s.Declination) != nil || checkFinite("", s.StandardAltitude) != nil {
		return 0, 0, &NoValueError{"the body state must be finite and the declination at most pi/2 in magnitude"}
	}
	sidereal, e := GreenwichApparentSiderealTime(t, tt)
	if e != nil {
		return 0, 0, e
	}
	h := wrapTau(lon + sidereal - s.RightAscension)
	if h > math.Pi {
		h -= 2 * math.Pi
	}
	horizontal, e := EquatorialToHorizontal(h, s.Declination, lat)
	return horizontal.Altitude - s.StandardAltitude, h, e
}

func eventBisect(a, b float64, rising bool, f func(float64) (float64, error)) (*float64, error) {
	for b-a > 1.0/1073741824 {
		mid := (a + b) / 2
		v, e := f(mid)
		if e != nil {
			return nil, e
		}
		if (v < 0) == rising {
			a = mid
		} else {
			b = mid
		}
	}
	mid := (a + b) / 2
	return &mid, nil
}

// RiseTransitSet bisects first hourly altitude and hour-angle crossings to 2^-30
// UT1 day in [jdUt1Start,jdUt1Start+1]; body receives TT=UT1+deltaT/86400.
// InvalidInputError checks jd_ut1_start (model range), delta_t (seconds, |x|<=1e6),
// latitude (radians, |x|<=pi/2), longitude (radians, |x|<=2*pi), in order, all finite.
// Invalid states yield NoValueError; callback/model errors propagate. Nil means absent.
func RiseTransitSet(jdUt1Start, deltaT, latitude, longitude float64, body func(float64) (BodyState, error)) (DayEvents, error) {
	var events DayEvents
	if e := firstError(checkJd("jd_ut1_start", jdUt1Start), checkDeltaT("delta_t", deltaT), checkLatitude("latitude", latitude), inputCheck("longitude", math.Abs(longitude) <= 2*math.Pi, "must be finite and at most 2 pi in magnitude")); e != nil {
		return events, e
	}
	place := func(t float64) (float64, float64, error) { return eventPlace(t, deltaT, latitude, longitude, body) }
	altitude := func(t float64) (float64, error) { g, _, e := place(t); return g, e }
	hourAngle := func(t float64) (float64, error) { _, h, e := place(t); return h, e }
	t0 := jdUt1Start
	g0, h0, e := place(t0)
	if e != nil {
		return DayEvents{}, e
	}
	for i := 1; i <= 24; i++ {
		t1 := jdUt1Start + float64(i)/24
		g1, h1, err := place(t1)
		if err != nil {
			return DayEvents{}, err
		}
		for _, crossing := range []struct {
			event         **float64
			found, rising bool
			value         func(float64) (float64, error)
		}{
			{&events.Rise, g0 < 0 && g1 >= 0, true, altitude},
			{&events.Set, g0 >= 0 && g1 < 0, false, altitude},
			{&events.Transit, h0 < 0 && h1 >= 0 && h1-h0 < math.Pi, true, hourAngle},
		} {
			if *crossing.event == nil && crossing.found {
				*crossing.event, e = eventBisect(t0, t1, crossing.rising, crossing.value)
				if e != nil {
					return DayEvents{}, e
				}
			}
		}
		t0, g0, h0 = t1, g1, h1
	}
	return events, nil
}
