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
		e := must(EquatorialToEcliptic(a[0], a[1], a[2]))
		q := must(EclipticToEquatorial(e.Longitude, e.Latitude, a[2]))
		if math.Abs(a[1]) < math.Pi/2 {
			near(t, q.RightAscension, a[0], 1e-13, "tau")
		}
		near(t, q.Declination, a[1], 1e-13, "")
	}
	for _, a := range [][3]float64{{0, 0, .409}, {2*math.Pi - 1e-12, .4, -1.5}, {1.7, math.Pi / 2, .7}} {
		e := must(HorizontalToEquatorial(a[0], a[1], a[2]))
		h := must(EquatorialToHorizontal(e.HourAngle, e.Declination, a[2]))
		if math.Abs(a[1]) < math.Pi/2 {
			near(t, h.Azimuth, a[0], 1e-13, "tau")
		}
		near(t, h.Altitude, a[1], 1e-13, "")
	}
}

func TestParallacticAngleIsZeroOnMeridian(t *testing.T) {
	for _, a := range [][2]float64{{.8, .2}, {-.7, -1}, {1.2, 0}} {
		v := must(ParallacticAngle(0, a[1], a[0]))
		near(t, v, 0, 1e-15, "")
	}
}

func TestEclipticRotationIsInverse(t *testing.T) {
	for _, a := range [][2]float64{{.3, .1}, {2, -1}, {5.5, 1.4}, {4, 0}} {
		q := must(EclipticToEquatorial(a[0], a[1], .409))
		b := must(EclipticToEquatorial(q.RightAscension, q.Declination, -.409))
		near(t, b.RightAscension, a[0], 1e-14, "tau")
		near(t, b.Declination, a[1], 1e-14, "")
	}
}

func TestMeridianAltitude(t *testing.T) {
	for _, a := range [][2]float64{{.2, .9}, {-.5, .3}, {1, -.2}} {
		h := must(EquatorialToHorizontal(0, a[0], a[1]))
		near(t, h.Altitude, math.Pi/2-math.Abs(a[1]-a[0]), 1e-15, "")
		near(t, math.Min(h.Azimuth, math.Abs(h.Azimuth-math.Pi)), 0, 1e-15, "")
	}
}

func TestSiderealDay(t *testing.T) {
	a := must(GreenwichMeanSiderealTime(2460000.5))
	b := must(GreenwichMeanSiderealTime(2460001.5))
	near(t, wrapTau(b-a), 2*math.Pi*.00273790935, 1e-9, "")
}

func TestAngularSeparationProperties(t *testing.T) {
	a := must(AngularSeparation(.4, .2, 2.9, -.7))
	b := must(AngularSeparation(2.9, -.7, .4, .2))
	near(t, a, b, 1e-15, "")
	for _, c := range [][5]float64{{1, .1, 1, .6, .5}, {1, .3, 1 + math.Pi, -.3, math.Pi}} {
		v := must(AngularSeparation(c[0], c[1], c[2], c[3]))
		near(t, v, c[4], 1e-15, "")
	}
}

func TestObliquityRate(t *testing.T) {
	a := must(MeanObliquity(J2000 - 18262.5))
	b := must(MeanObliquity(J2000 + 18262.5))
	near(t, (a-b)*206264.806, 46.815, .01, "")
}

func must[T any](v T, err error) T {
	if err != nil {
		panic(err)
	}
	return v
}

func TestPrecessionRoundTripAndIdentity(t *testing.T) {
	epochs := []float64{2122820, 2415020, J2000, 2488070, 2780270}
	for _, a := range [][2]float64{{1, .5}, {3, -.3}, {5.5, 1}, {0, 0}} {
		for _, j0 := range epochs {
			same := must(PrecessEquatorial(a[0], a[1], j0, j0))
			near(t, same.RightAscension, a[0], 1e-15, "")
			near(t, same.Declination, a[1], 1e-15, "")
			for _, j1 := range epochs {
				q := must(PrecessEquatorial(a[0], a[1], j0, j1))
				b := must(PrecessEquatorial(q.RightAscension, q.Declination, j1, j0))
				near(t, b.RightAscension, a[0], 1e-8, "tau")
				near(t, b.Declination, a[1], 1e-8, "")
			}
		}
	}
}

func TestGalacticPoleAndInverse(t *testing.T) {
	g := must(EquatorialToGalactic(degToRad(192.85948), degToRad(27.12825)))
	near(t, g.Latitude, math.Pi/2, 1e-14, "")
	for _, a := range [][2]float64{{0, 0}, {1, .5}, {4, -1.2}, {6, 1.5}} {
		q := must(GalacticToEquatorial(a[0], a[1]))
		b := must(EquatorialToGalactic(q.RightAscension, q.Declination))
		near(t, b.Longitude, a[0], 1e-12, "tau")
		near(t, b.Latitude, a[1], 1e-12, "")
	}
}

func TestInverseFunctionsRejectInvalidInputsInOrder(t *testing.T) {
	for _, c := range []struct {
		call  replayCall
		names []string
	}{
		{replay3(EquatorialToEcliptic), []string{"right_ascension", "declination", "obliquity"}},
		{replay3(HorizontalToEquatorial), []string{"azimuth", "altitude", "latitude"}},
		{replay3(ParallacticAngle), []string{"hour_angle", "declination", "latitude"}},
	} {
		a := []float64{math.NaN(), math.NaN(), math.NaN()}
		for i, name := range c.names {
			_, err := c.call("-", a)
			if !errorMatches(err, "InvalidInput:"+name) {
				t.Errorf("input %s: %v", name, err)
			}
			a[i] = 0
		}
	}
}
