package sky

import (
	"math"
	"testing"
)

func TestReplayFrames(t *testing.T) {
	for _, c := range []struct {
		name            string
		call            replayCall
		rows, errors, x int
	}{
		{"mean_obliquity", replay1(MeanObliquity), 32, 4, 0},
		{"nutation", replay1(NewNutation), 64, 8, 0},
		{"ecliptic_to_equatorial", replay3(EclipticToEquatorial), 332, 12, 320},
		{"equatorial_to_horizontal", replay3(EquatorialToHorizontal), 564, 12, 552},
		{"greenwich_mean_sidereal_time", replay1(GreenwichMeanSiderealTime), 42, 4, 38},
		{"greenwich_apparent_sidereal_time", replay2(GreenwichApparentSiderealTime), 44, 6, 0},
		{"angular_separation", replay4(AngularSeparation), 33, 4, 29},
	} {
		t.Run(c.name, func(t *testing.T) {
			r := replay(t, "../tests/fixtures/values.tsv", c.name, c.call)
			if r.rows != c.rows || r.errorRows != c.errors || r.xRows != c.x {
				t.Errorf("counts: %+v", r)
			}
		})
	}
}

func TestReplayFrameInverseRows(t *testing.T) {
	total := 0
	for _, c := range []struct {
		name string
		call replayCall
	}{
		{"equatorial_to_ecliptic", replay3(EquatorialToEcliptic)},
		{"horizontal_to_equatorial", replay3(HorizontalToEquatorial)},
		{"parallactic_angle", replay3(ParallacticAngle)},
	} {
		total += replay(t, "../tests/data/frame_inverses.tsv", c.name, c.call).rows
	}
	if total != 193 {
		t.Errorf("rows %d", total)
	}
}

func TestReplayPrecessionAndGalactic(t *testing.T) {
	for _, c := range []struct {
		name string
		call replayCall
		rows int
	}{
		{"precess_equatorial", replay4(PrecessEquatorial), 486},
		{"equatorial_to_galactic", replay2(EquatorialToGalactic), 29},
		{"galactic_to_equatorial", replay2(GalacticToEquatorial), 29},
	} {
		if r := replay(t, "../tests/data/precession.tsv", c.name, c.call); r.rows != c.rows {
			t.Errorf("counts %+v", r)
		}
	}
}

func near(t *testing.T, got, want, tol float64, period string) {
	t.Helper()
	if !within(math.Abs(diff(got, want, period)), tol) {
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
			near(t, q.RightAscension, a[0], 1e-13, "tau")
		}
		near(t, q.Declination, a[1], 1e-13, "")
	}
	for _, a := range [][3]float64{{0, 0, .409}, {2*math.Pi - 1e-12, .4, -1.5}, {1.7, math.Pi / 2, .7}} {
		e, err := HorizontalToEquatorial(a[0], a[1], a[2])
		if err != nil {
			t.Fatal(err)
		}
		h, err := EquatorialToHorizontal(e.HourAngle, e.Declination, a[2])
		if err != nil {
			t.Fatal(err)
		}
		if math.Abs(a[1]) < math.Pi/2 {
			near(t, h.Azimuth, a[0], 1e-13, "tau")
		}
		near(t, h.Altitude, a[1], 1e-13, "")
	}
}

func TestParallacticAngleIsZeroOnMeridian(t *testing.T) {
	for _, a := range [][2]float64{{.8, .2}, {-.7, -1}, {1.2, 0}} {
		v, err := ParallacticAngle(0, a[1], a[0])
		if err != nil {
			t.Fatal(err)
		}
		near(t, v, 0, 1e-15, "")
	}
}
