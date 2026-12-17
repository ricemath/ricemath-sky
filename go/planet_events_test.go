package sky

import (
	"errors"
	"math"
	"testing"
)

const peT0 = 2_451_600.25

func peOrbit(a, e, period float64) Orbit { return Orbit{peT0, 0, 2 * math.Pi / period, a, e} }

// peRadius is the closed-form distance of the two-body orbit with perihelion at peT0 (Kepler's equation by Newton iteration).
func peRadius(a, e, period, jd float64) float64 {
	m := 2 * math.Pi * math.Mod(math.Mod((jd-peT0)/period, 1)+1, 1)
	x := m
	if e > 0.8 {
		x = math.Pi
	}
	for range 60 {
		x -= (x - e*math.Sin(x) - m) / (1 - e*math.Cos(x))
	}
	return a * (1 - e*math.Cos(x))
}

// Given a two-body orbit, when the Kepler apsides are found, then times and distances equal the closed form.
func TestNextApsisKeplerClosedForm(t *testing.T) {
	a, e, p := 0.387, 0.2056, 87.969
	o := peOrbit(a, e, p)
	peri := must(NextApsisKepler(peT0+1, Perihelion, o))
	checkPort(t, math.Abs(peri.JdTt-(peT0+p)) < 1e-8 && math.Abs(peri.Distance-a*(1-e)) < 1e-15, peri)
	ap := must(NextApsisKepler(peT0+1, Aphelion, o))
	checkPort(t, math.Abs(ap.JdTt-(peT0+p/2)) < 1e-8 && math.Abs(ap.Distance-a*(1+e)) < 1e-15, ap)
	before := must(NextApsisKepler(peT0-10, Perihelion, o))
	checkPort(t, math.Abs(before.JdTt-peT0) < 1e-8, before)
}

// Given three orbits, when the apsides are searched on the distance, then times and distances equal the closed form.
func TestNextApsisSearchClosedForm(t *testing.T) {
	for _, c := range [][4]float64{{0.387, 0.2056, 87.969, 5}, {1, 0.0167, 365.26, 10}, {30.07, 0.009, 60_190, 500}} {
		a, e, p, step := c[0], c[1], c[2], c[3]
		for _, k := range []struct {
			kind  Apsis
			phase float64
			r     float64
		}{{Perihelion, 1, a * (1 - e)}, {Aphelion, 0.5, a * (1 + e)}} {
			got := must(NextApsisSearch(peT0+1, k.kind, step, func(x float64) (float64, error) { return peRadius(a, e, p, x), nil }))
			checkPort(t, math.Abs(got.JdTt-(peT0+k.phase*p)) < 2e-7*p+1e-4 && math.Abs(got.Distance-k.r) < 1e-12*a, p, got)
		}
	}
	got := must(NextApsisSearch(peT0-0.001, Perihelion, 3, func(x float64) (float64, error) { return peRadius(1, 0.1, 100, x), nil }))
	checkPort(t, math.Abs(got.JdTt-peT0) < 1e-4, got)
}

// Given bad orbit or step inputs, when an apsis is asked for, then the named error comes back in order.
func TestApsisInputsAreChecked(t *testing.T) {
	good := peOrbit(1, 0.1, 100)
	name := func(err error) string {
		var in *InvalidInputError
		if !errors.As(err, &in) {
			t.Fatalf("not InvalidInputError: %v", err)
		}
		return in.Name
	}
	k := func(jd float64, o Orbit) string { _, err := NextApsisKepler(jd, Aphelion, o); return name(err) }
	checkPort(t, k(math.NaN(), good) == "jd_tt", "jd_tt")
	bad := good
	bad.Eccentricity = 1
	checkPort(t, k(peT0, bad) == "eccentricity", "eccentricity")
	bad = good
	bad.MeanMotion = 0
	checkPort(t, k(peT0, bad) == "mean_motion", "mean_motion")
	bad = good
	bad.SemiMajorAxis = -1
	checkPort(t, k(peT0, bad) == "semi_major_axis", "semi_major_axis")
	bad = good
	bad.MeanAnomaly = math.Inf(1)
	checkPort(t, k(peT0, bad) == "mean_anomaly", "mean_anomaly")
	_, err := NextApsisSearch(peT0, Aphelion, 0, func(float64) (float64, error) { return 1, nil })
	checkPort(t, name(err) == "step_days", err)
	_, err = NextApsisSearch(peT0, Aphelion, 1, func(float64) (float64, error) { return 1, nil })
	checkPort(t, errors.Is(err, ErrNoConvergence), err)
	_, err = NextApsisSearch(peT0, Aphelion, 1, func(float64) (float64, error) { return math.NaN(), nil })
	checkPort(t, errors.Is(err, ErrNoValue), err)
	marker := errors.New("callback failure")
	_, err = NextApsisSearch(peT0, Aphelion, 1, func(float64) (float64, error) { return 0, marker })
	checkPort(t, errors.Is(err, marker), err)
}

const (
	peSunKm    = 700_000.0
	pePlanetKm = 6_000.0
	peRate     = 0.02
	peMid      = 2_458_800.3
)

func peSun(float64) (SkyPosition, error) { return SkyPosition{0, 0, 1}, nil }

func pePlanet(b, distance float64) func(float64) (SkyPosition, error) {
	return func(t float64) (SkyPosition, error) {
		ra := math.Mod(-peRate*(t-peMid), 2*math.Pi)
		if ra < 0 {
			ra += 2 * math.Pi
		}
		return SkyPosition{ra, b, distance}, nil
	}
}

func peQuery() TransitQuery { return TransitQuery{peMid - 0.9, peMid + 1.1, peSunKm, pePlanetKm} }

// Given a planet on a parallel, when the transit is searched, then the contacts equal the right spherical triangle.
func TestTransitContactsMatchSphericalTriangle(t *testing.T) {
	b := 0.002
	s := math.Asin(peSunKm / AstronomicalUnitKm)
	p := math.Asin(pePlanetKm / (0.7 * AstronomicalUnitKm))
	half := func(r float64) float64 { return math.Acos(math.Cos(r)/math.Cos(b)) / peRate }
	got := must(PlanetTransitSearch(peQuery(), peSun, pePlanet(b, 0.7)))
	if got == nil || got.Interior == nil {
		t.Fatalf("transit: %+v", got)
	}
	checkPort(t, math.Abs(got.Greatest-peMid) < 1e-4 && math.Abs(got.MinSeparation-b) < 1e-10, got)
	checkPort(t, math.Abs(got.ExteriorIngress-(peMid-half(s+p))) < 1e-6 && math.Abs(got.ExteriorEgress-(peMid+half(s+p))) < 1e-6, got)
	checkPort(t, math.Abs(got.Interior[0]-(peMid-half(s-p))) < 1e-6 && math.Abs(got.Interior[1]-(peMid+half(s-p))) < 1e-6, got)
}

// Given a grazing, a missing and a behind-the-Sun planet, when searched, then only the graze has exterior contacts.
func TestTransitGrazeAndMisses(t *testing.T) {
	s := math.Asin(peSunKm / AstronomicalUnitKm)
	g := must(PlanetTransitSearch(peQuery(), peSun, pePlanet(s, 0.7)))
	checkPort(t, g != nil && g.Interior == nil && g.ExteriorIngress < g.Greatest && g.Greatest < g.ExteriorEgress, g)
	checkPort(t, must(PlanetTransitSearch(peQuery(), peSun, pePlanet(0.02, 0.7))) == nil, "miss")
	checkPort(t, must(PlanetTransitSearch(peQuery(), peSun, pePlanet(0, 1.4))) == nil, "behind")
}

// Given bad queries, when searched, then the first bad name is reported, a cut window gives NoValue and an early end gives no transit.
func TestTransitInputsAndWindow(t *testing.T) {
	run := func(q TransitQuery) (*Transit, error) { return PlanetTransitSearch(q, peSun, pePlanet(0, 0.7)) }
	name := func(q TransitQuery) string {
		_, err := run(q)
		var in *InvalidInputError
		if !errors.As(err, &in) {
			t.Fatalf("not InvalidInputError: %v", err)
		}
		return in.Name
	}
	q := peQuery()
	bad := q
	bad.JdTtStart = math.NaN()
	checkPort(t, name(bad) == "jd_tt_start", "start")
	bad = q
	bad.JdTtEnd = q.JdTtStart
	checkPort(t, name(bad) == "jd_tt_end", "end")
	bad = q
	bad.SunRadiusKm = 0
	checkPort(t, name(bad) == "sun_radius_km", "sun")
	bad = q
	bad.PlanetRadiusKm = -1
	checkPort(t, name(bad) == "planet_radius_km", "planet")
	bad = q
	bad.JdTtEnd = peMid + 0.05
	_, err := run(bad)
	checkPort(t, errors.Is(err, ErrNoValue), err)
	bad = q
	bad.JdTtEnd = peMid - 0.5
	got, err := run(bad)
	checkPort(t, got == nil && err == nil, got, err)
}
