package sky

import (
	"math"
	"testing"
)

func TestReplayRefractionFromApparent(t *testing.T) {
	replayGeometry(t, "refraction_from_apparent", RefractionFromApparent, 67, 7)
}

func TestReplayRefractionFromTrue(t *testing.T) {
	replayGeometry(t, "refraction_from_true", RefractionFromTrue, 67, 7)
}

func refractionForms() map[string]func(float64, float64, float64) (float64, error) {
	return map[string]func(float64, float64, float64) (float64, error){"apparent": RefractionFromApparent, "true": RefractionFromTrue}
}

func TestRefractionFromApparentAndTrueFallsAsAltitudeRises(t *testing.T) {
	for name, f := range refractionForms() {
		previous := math.MaxFloat64
		for step := 0; step < 10; step++ {
			altitude := (80 * float64(step) / 9) * (math.Pi / 180)
			got := must(f(altitude, 1010, 10))
			if got >= previous {
				t.Errorf("%s altitude %g: %g >= %g", name, altitude, got, previous)
			}
			previous = got
		}
	}
}

func TestRefractionFromApparentAndTrueZeroWithoutAirAndAtZenith(t *testing.T) {
	for name, f := range refractionForms() {
		for _, degrees := range []float64{-2, 0, 15, 45, 80, 90} {
			for _, temperature := range []float64{-40, 10, 35} {
				if got := must(f(degrees*(math.Pi/180), 0, temperature)); math.Abs(got) > 1e-17 {
					t.Errorf("%s %g degrees %g C: %g", name, degrees, temperature, got)
				}
			}
		}
		for _, air := range [][2]float64{{1010, 10}, {700, -40}, {1030, 35}} {
			if got := must(f(math.Pi/2, air[0], air[1])); math.Abs(got) > 1e-17 {
				t.Errorf("%s zenith %v: %g", name, air, got)
			}
		}
	}
}

func TestRefractionFromApparentHorizonBetween33And36Arcmin(t *testing.T) {
	got := must(RefractionFromApparent(0, 1010, 10)) * (180 / math.Pi) * 60
	if got <= 33 || got >= 36 {
		t.Errorf("%g arcmin", got)
	}
}

func TestRefractionFromApparentAndTrueDoublesWithPressure(t *testing.T) {
	for name, f := range refractionForms() {
		for _, degrees := range []float64{-2, 0, 10, 45, 80, 89, 90} {
			for _, air := range [][2]float64{{505, 10}, {700, -40}, {515, -272.9}} {
				altitude := degrees * (math.Pi / 180)
				low := must(f(altitude, air[0], air[1]))
				high := must(f(altitude, 2*air[0], air[1]))
				if math.Abs(high-2*low) > 4*0x1p-52 {
					t.Errorf("%s %g degrees %v: %g %g", name, degrees, air, low, high)
				}
			}
		}
	}
}

func TestRefractionFromApparentAndTrueInverseToTenthOfArcminute(t *testing.T) {
	bound := (0.1 / 60) * (math.Pi / 180)
	for degrees := 0; degrees <= 80; degrees++ {
		altitude := float64(degrees) * (math.Pi / 180)
		removed := must(RefractionFromApparent(altitude, 1010, 10))
		recovered := must(RefractionFromTrue(altitude-removed, 1010, 10))
		added := must(RefractionFromTrue(altitude, 1010, 10))
		back := must(RefractionFromApparent(altitude+added, 1010, 10))
		if math.Abs(recovered-removed) > bound || math.Abs(back-added) > bound {
			t.Errorf("%d degrees: %g %g %g %g", degrees, removed, recovered, added, back)
		}
	}
}
