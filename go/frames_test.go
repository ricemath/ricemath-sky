package sky

import (
	"math"
	"testing"
)

func TestReplayFrames(t *testing.T) {
	scalar1(t, "mean_obliquity", MeanObliquity, 32, 4, 0)
	pair1(t, "nutation", NewNutation, 64, 8, 0)
	pair3(t, "ecliptic_to_equatorial", EclipticToEquatorial, 332, 12, 320)
	pair3(t, "equatorial_to_horizontal", EquatorialToHorizontal, 564, 12, 552)
	scalar1(t, "greenwich_mean_sidereal_time", GreenwichMeanSiderealTime, 42, 4, 38)
	scalar2(t, "greenwich_apparent_sidereal_time", GreenwichApparentSiderealTime, 44, 6, 0)
	scalar4(t, "angular_separation", AngularSeparation, 33, 4, 29)
}
func TestReplayFrameInverses(t *testing.T) {
	replayPair3(t, "../tests/data/frame_inverses.tsv", "equatorial_to_ecliptic", EquatorialToEcliptic, 76)
	replayPair3(t, "../tests/data/frame_inverses.tsv", "horizontal_to_equatorial", HorizontalToEquatorial, 76)
	replayAt(t, "../tests/data/frame_inverses.tsv", "parallactic_angle", func(_ string, a []float64) (float64, error) { return ParallacticAngle(a[0], a[1], a[2]) }, 41)
}
func TestReplayPrecessionAndGalactic(t *testing.T) {
	replayAt(t, "../tests/data/precession.tsv", "precess_equatorial", func(v string, a []float64) (float64, error) {
		q, e := PrecessEquatorial(a[0], a[1], a[2], a[3])
		return pick(v, q), e
	}, 486)
	replayAt(t, "../tests/data/precession.tsv", "equatorial_to_galactic", func(v string, a []float64) (float64, error) {
		q, e := EquatorialToGalactic(a[0], a[1])
		return pick(v, q), e
	}, 29)
	replayAt(t, "../tests/data/precession.tsv", "galactic_to_equatorial", func(v string, a []float64) (float64, error) {
		q, e := GalacticToEquatorial(a[0], a[1])
		return pick(v, q), e
	}, 29)
}
func closeAngle(t *testing.T, got, want, tol float64) {
	t.Helper()
	if !within(math.Abs(diff(got, want, "tau")), tol) {
		t.Errorf("got %.17g want %.17g bound %g", got, want, tol)
	}
}
func TestInverseRotationsReturnInput(t *testing.T) {
	for _, a := range [][3]float64{{0, 0, .409}, {2*math.Pi - 1e-12, .2, -1.5}, {1.4, math.Pi / 2, 1.5}} {
		e, err := EquatorialToEcliptic(a[0], a[1], a[2])
		if err != nil {
			t.Fatal(err)
		}
		q, err := EclipticToEquatorial(e.Longitude, e.Latitude, a[2])
		if err != nil {
			t.Fatal(err)
		}
		if math.Abs(a[1]) < math.Pi/2 {
			closeAngle(t, q.RightAscension, a[0], 1e-13)
		}
		closeAngle(t, q.Declination, a[1], 1e-13)
	}
	for _, a := range [][3]float64{{0, 0, .409}, {2*math.Pi - 1e-12, .4, -1.5}, {1.7, math.Pi / 2, .7}} {
		e, err := HorizontalToEquatorial(a[0], a[1], a[2])
		if err != nil {
			t.Fatal(err)
		}
		q, err := EquatorialToHorizontal(e.HourAngle, e.Declination, a[2])
		if err != nil {
			t.Fatal(err)
		}
		if math.Abs(a[1]) < math.Pi/2 {
			closeAngle(t, q.Azimuth, a[0], 1e-13)
		}
		closeAngle(t, q.Altitude, a[1], 1e-13)
	}
}
func TestParallacticAngleIsZeroOnMeridian(t *testing.T) {
	for _, a := range [][2]float64{{.8, .2}, {-.7, -1}, {1.2, 0}} {
		q, e := ParallacticAngle(0, a[1], a[0])
		if e != nil {
			t.Fatal(e)
		}
		closeAngle(t, q, 0, 1e-15)
	}
}
