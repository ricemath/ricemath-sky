package sky

import "math"

const (
	transitSamples = 400
	apsisMaxSteps  = 100_000
	apsisRefine    = 80
)

// Apsis selects the perihelion or the aphelion of a heliocentric orbit.
type Apsis int

const (
	// Perihelion is the least distance from the Sun.
	Perihelion Apsis = iota
	// Aphelion is the greatest distance from the Sun.
	Aphelion
)

// Orbit holds mean elements of an elliptic orbit: epoch (TT Julian day), mean anomaly (radians), mean motion (radians per day), semi-major axis (au), eccentricity in [0, 1).
type Orbit struct{ EpochJdTt, MeanAnomaly, MeanMotion, SemiMajorAxis, Eccentricity float64 }

// ApsisEvent is one apsis passage: TT Julian day and distance from the Sun in au.
type ApsisEvent struct{ JdTt, Distance float64 }

// Position is a geocentric place: right ascension and declination in radians, distance in au.
type Position struct{ RightAscension, Declination, Distance float64 }

// TransitQuery is the window (TT Julian days, at most 30 days) and the radii (km) of a transit search.
type TransitQuery struct{ JdTtStart, JdTtEnd, SunRadiusKm, PlanetRadiusKm float64 }

// Transit is a geocentric transit; times are TT Julian days. Interior is nil for a grazing transit.
type Transit struct {
	ExteriorIngress float64
	Interior        *[2]float64
	Greatest        float64
	ExteriorEgress  float64
	MinSeparation   float64
}

func checkPositive(name string, v float64) error {
	return inputCheck(name, !math.IsNaN(v) && !math.IsInf(v, 0) && v > 0, "must be finite and above 0")
}

func midpoint(a, b float64) float64 { return (a + b) / 2 }

// NextApsisKepler gives the first apsis at or after jdTt of a two-body orbit. InvalidInputError, in order: jd_tt, epoch_jd_tt, mean_anomaly, mean_motion, semi_major_axis, eccentricity; jd_tt also when the result leaves the date range.
func NextApsisKepler(jdTt float64, apsis Apsis, orbit Orbit) (ApsisEvent, error) {
	if err := firstError(checkJd("jd_tt", jdTt), checkJd("epoch_jd_tt", orbit.EpochJdTt), checkFinite("mean_anomaly", orbit.MeanAnomaly),
		checkPositive("mean_motion", orbit.MeanMotion), checkPositive("semi_major_axis", orbit.SemiMajorAxis),
		inputCheck("eccentricity", orbit.Eccentricity >= 0 && orbit.Eccentricity < 1, "must be in [0, 1)")); err != nil {
		return ApsisEvent{}, err
	}
	e := orbit.Eccentricity
	target, factor := 0.0, 1.0-e
	if apsis == Aphelion {
		target, factor = math.Pi, 1.0+e
	}
	now := orbit.MeanAnomaly + orbit.MeanMotion*(jdTt-orbit.EpochJdTt)
	t := jdTt + wrapTau(target-wrapTau(now))/orbit.MeanMotion
	if err := checkJd("jd_tt", t); err != nil {
		return ApsisEvent{}, err
	}
	return ApsisEvent{t, orbit.SemiMajorAxis * factor}, nil
}

func goldenMin(lo, hi float64, f func(float64) (float64, error)) (float64, error) {
	const g = 0.618_033_988_749_894_9
	x1, x2 := hi-g*(hi-lo), lo+g*(hi-lo)
	f1, err := f(x1)
	if err != nil {
		return 0, err
	}
	f2, err := f(x2)
	if err != nil {
		return 0, err
	}
	for range apsisRefine {
		if f1 < f2 {
			hi, x2, f2 = x2, x1, f1
			x1 = hi - g*(hi-lo)
			if f1, err = f(x1); err != nil {
				return 0, err
			}
		} else {
			lo, x1, f1 = x1, x2, f2
			x2 = lo + g*(hi-lo)
			if f2, err = f(x2); err != nil {
				return 0, err
			}
		}
	}
	return midpoint(lo, hi), nil
}

// NextApsisSearch gives the first apsis at or after jdTt as the extremum of distanceAu (au at a TT Julian day), sampled every stepDays in (0, 10000] and refined by golden-section search. InvalidInputError jd_tt (also for a sample out of range) or step_days; NoValueError for a distance that is not finite; NoConvergenceError after 100000 samples; errors of distanceAu pass unchanged.
func NextApsisSearch(jdTt float64, apsis Apsis, stepDays float64, distanceAu func(float64) (float64, error)) (ApsisEvent, error) {
	if err := checkJd("jd_tt", jdTt); err != nil {
		return ApsisEvent{}, err
	}
	if err := inputCheck("step_days", stepDays > 0 && stepDays <= 10_000, "must be in (0, 10000]"); err != nil {
		return ApsisEvent{}, err
	}
	sign := 1.0
	if apsis == Aphelion {
		sign = -1.0
	}
	signed := func(t float64) (float64, error) {
		if err := checkJd("jd_tt", t); err != nil {
			return 0, err
		}
		d, err := distanceAu(t)
		if err != nil {
			return 0, err
		}
		if math.IsNaN(d) || math.IsInf(d, 0) {
			return 0, &NoValueError{"the distance is not finite"}
		}
		return sign * d, nil
	}
	t := jdTt
	before, err := signed(t - stepDays)
	if err != nil {
		return ApsisEvent{}, err
	}
	here, err := signed(t)
	if err != nil {
		return ApsisEvent{}, err
	}
	for range apsisMaxSteps {
		after, err := signed(t + stepDays)
		if err != nil {
			return ApsisEvent{}, err
		}
		if here < before && here <= after {
			found, err := goldenMin(t-stepDays, t+stepDays, signed)
			if err != nil {
				return ApsisEvent{}, err
			}
			if found >= jdTt {
				d, err := signed(found)
				if err != nil {
					return ApsisEvent{}, err
				}
				return ApsisEvent{found, sign * d}, nil
			}
		}
		before, here = here, after
		t += stepDays
	}
	return ApsisEvent{}, &NoConvergenceError{"no apsis within the step limit"}
}

type discs struct {
	separation, sun, planet float64
	inFront                 bool
}

func semiDiameter(radiusKm, distanceAu float64) (float64, error) {
	ratio := radiusKm / (distanceAu * AstronomicalUnitKm)
	if ratio > 0 && ratio < 1 {
		return math.Asin(ratio), nil
	}
	return 0, &NoValueError{"a distance is not valid"}
}

func bisect(inside, outside float64, f func(float64) (float64, error)) (float64, error) {
	for range apsisRefine {
		mid := midpoint(inside, outside)
		v, err := f(mid)
		if err != nil {
			return 0, err
		}
		if v <= 0 {
			inside = mid
		} else {
			outside = mid
		}
	}
	return midpoint(inside, outside), nil
}

func findContact(from, limit, step float64, f func(float64) (float64, error)) (float64, error) {
	inside := from
	for range transitSamples + 1 {
		next := inside + step
		if (next-limit)*step > 0 {
			next = limit
		}
		v, err := f(next)
		if err != nil {
			return 0, err
		}
		if v > 0 {
			return bisect(inside, next, f)
		}
		inside = next
	}
	return 0, &NoValueError{"a contact is outside the window"}
}

// PlanetTransitSearch finds the geocentric transit of a planet across the Sun in the query window. sun and planet give geocentric places at a TT Julian day in one frame. A nil result with a nil error means no transit. InvalidInputError for jd_tt_start, jd_tt_end, sun_radius_km, planet_radius_km, dec1, dec2; NoValueError for an invalid distance or a contact outside the window; errors of the callbacks pass unchanged.
func PlanetTransitSearch(query TransitQuery, sun, planet func(float64) (Position, error)) (*Transit, error) {
	start, end := query.JdTtStart, query.JdTtEnd
	if err := firstError(checkJd("jd_tt_start", start), checkJd("jd_tt_end", end),
		inputCheck("jd_tt_end", end > start && end-start <= 30, "must be 0 to 30 days after the start"),
		checkPositive("sun_radius_km", query.SunRadiusKm), checkPositive("planet_radius_km", query.PlanetRadiusKm)); err != nil {
		return nil, err
	}
	at := func(t float64) (discs, error) { return discsAt(query, sun, planet, t) }
	separation := func(t float64) (float64, error) {
		d, err := at(t)
		return d.separation, err
	}
	step := (end - start) / transitSamples
	stamp := func(i int) float64 { return start + step*float64(i) }
	best, bestSep := 0, math.Inf(1)
	for i := 0; i <= transitSamples; i++ {
		s, err := separation(stamp(i))
		if err != nil {
			return nil, err
		}
		if s < bestSep {
			best, bestSep = i, s
		}
	}
	if best == 0 || best == transitSamples {
		return nil, nil
	}
	greatest, err := goldenMin(stamp(best-1), stamp(best+1), separation)
	if err != nil {
		return nil, err
	}
	middle, err := at(greatest)
	if err != nil {
		return nil, err
	}
	if !middle.inFront || middle.separation > middle.sun+middle.planet {
		return nil, nil
	}
	return transitContacts(at, start, end, step, greatest, middle)
}

func discsAt(query TransitQuery, sun, planet func(float64) (Position, error), t float64) (discs, error) {
	s, err := sun(t)
	if err != nil {
		return discs{}, err
	}
	p, err := planet(t)
	if err != nil {
		return discs{}, err
	}
	if latErr := firstError(checkLatitude("dec1", s.Declination), checkLatitude("dec2", p.Declination)); latErr != nil {
		return discs{}, latErr
	}
	sep, err := AngularSeparation(s.RightAscension, s.Declination, p.RightAscension, p.Declination)
	if err != nil {
		return discs{}, err
	}
	sd, err := semiDiameter(query.SunRadiusKm, s.Distance)
	if err != nil {
		return discs{}, err
	}
	pd, err := semiDiameter(query.PlanetRadiusKm, p.Distance)
	if err != nil {
		return discs{}, err
	}
	return discs{sep, sd, pd, p.Distance < s.Distance}, nil
}

func transitContacts(at func(float64) (discs, error), start, end, step, greatest float64, middle discs) (*Transit, error) {
	var err error
	contact := func(inner, limit float64) (float64, error) {
		toward := step
		if !(limit > greatest) {
			toward = -step
		}
		return findContact(greatest, limit, toward, func(t float64) (float64, error) {
			d, atErr := at(t)
			return d.separation - (d.sun + inner*d.planet), atErr
		})
	}
	out := Transit{Greatest: greatest, MinSeparation: middle.separation}
	if out.ExteriorIngress, err = contact(1, start); err != nil {
		return nil, err
	}
	if out.ExteriorEgress, err = contact(1, end); err != nil {
		return nil, err
	}
	if middle.separation < middle.sun-middle.planet {
		var in [2]float64
		if in[0], err = contact(-1, start); err != nil {
			return nil, err
		}
		if in[1], err = contact(-1, end); err != nil {
			return nil, err
		}
		out.Interior = &in
	}
	return &out, nil
}
