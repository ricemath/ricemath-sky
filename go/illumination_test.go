package sky

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-sky-rust/go/internal/fixture"
)

func replayGeometry(t *testing.T, name string, f any, rows, errorRows int) {
	t.Helper()
	r, failures := replay(must(fixture.Read("../tests/fixtures/values.tsv")), name, replayFunction(f))
	finish(t, failures)
	t.Logf("%s: %+v", name, r)
	if r.rows != rows || r.errorRows != errorRows || r.absentRows != 0 {
		t.Errorf("unexpected counts: %+v", r)
	}
}

func TestReplayPhaseAngle(t *testing.T) { replayGeometry(t, "phase_angle", PhaseAngle, 35, 5) }
func TestReplayIlluminatedFraction(t *testing.T) {
	replayGeometry(t, "illuminated_fraction", IlluminatedFraction, 14, 3)
}

func TestReplayBrightLimbAngle(t *testing.T) {
	replayGeometry(t, "bright_limb_angle", BrightLimbAngle, 24, 4)
}

func TestIlluminatedFractionAtEndsAndQuadrature(t *testing.T) {
	for _, c := range []struct{ angle, want, bound float64 }{
		{0, 1, 1e-15}, {math.Pi, 0, 1e-30}, {math.Pi / 2, 0.5, 2 * 0x1p-52},
	} {
		if got := must(IlluminatedFraction(c.angle)); math.Abs(got-c.want) > c.bound {
			t.Errorf("angle %g: %g", c.angle, got)
		}
	}
}

func TestIlluminatedFractionFalls(t *testing.T) {
	previous := math.Inf(1)
	for _, angle := range []float64{0, math.Pi / 8, math.Pi / 2, 2.5, math.Pi - 1e-3, math.Pi - 1e-6, math.Pi - 1e-9, math.Pi} {
		got := must(IlluminatedFraction(angle))
		if got >= previous {
			t.Errorf("angle %g: %g >= %g", angle, got, previous)
		}
		previous = got
	}
}

func TestPhaseAngleNearSupplementOfElongation(t *testing.T) {
	for _, distance := range []float64{356500, 384400, 406700} {
		for _, elongation := range []float64{0, 0.1, 0.5, math.Pi / 2, 2, 3, math.Pi} {
			got := must(PhaseAngle(elongation, 150000000, distance))
			if math.Abs(got-(math.Pi-elongation)) >= 0.003 {
				t.Errorf("%g %g: %g", elongation, distance, got)
			}
		}
	}
}

func TestBrightLimbAngleTurnsByPi(t *testing.T) {
	for _, ra := range []float64{0, 1.2, 2.5, 4, 5.8} {
		east := must(BrightLimbAngle(ra+0.3, 0.1, ra, 0))
		west := must(BrightLimbAngle(ra-0.3, -0.1, ra, 0))
		if math.Abs(diff(west-east, math.Pi, "tau")) >= 1e-12 {
			t.Errorf("ra %g: %g %g", ra, east, west)
		}
	}
}

func assertInvalidGeometry(t *testing.T, err error, name, reason string) {
	t.Helper()
	var invalid *InvalidInputError
	if !errors.As(err, &invalid) || !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("expected InvalidInputError, got %v", err)
	}
	if invalid.Name != name || invalid.Reason != reason {
		t.Errorf("got %+v; want %s: %s", invalid, name, reason)
	}
}

func TestPhaseAngleInvalidInputsAndOrder(t *testing.T) {
	for _, c := range []struct {
		a, sun, moon float64
		name, reason string
	}{
		{math.NaN(), -1, -1, "elongation", "must be finite and in [0, pi]"},
		{-1, 1, 1, "elongation", "must be finite and in [0, pi]"},
		{math.Nextafter(math.Pi, math.Inf(1)), 1, 1, "elongation", "must be finite and in [0, pi]"},
		{0, math.Inf(1), -1, "sun_distance_km", "must be finite and greater than 0"},
		{0, 0, 0, "sun_distance_km", "must be finite and greater than 0"},
		{0, 1, math.NaN(), "moon_distance_km", "must be finite and greater than 0"},
		{0, 1, -1, "moon_distance_km", "must be finite and greater than 0"},
	} {
		_, err := PhaseAngle(c.a, c.sun, c.moon)
		assertInvalidGeometry(t, err, c.name, c.reason)
	}
}
