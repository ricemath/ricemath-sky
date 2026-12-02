package sky

import (
	"testing"

	"github.com/ricemath/ricemath-sky-rust/go/internal/fixture"
)

func TestReplayFrames(t *testing.T) {
	for _, c := range []struct {
		path, name string
		call       replayCall
		rows       int
	}{
		{"fixtures/values", "mean_obliquity", replayFunction(MeanObliquity), 32},
		{"fixtures/values", "nutation", replayFunction(NewNutation), 64},
		{"fixtures/values", "ecliptic_to_equatorial", replayFunction(EclipticToEquatorial), 332},
		{"fixtures/values", "equatorial_to_horizontal", replayFunction(EquatorialToHorizontal), 564},
		{"fixtures/values", "greenwich_mean_sidereal_time", replayFunction(GreenwichMeanSiderealTime), 42},
		{"fixtures/values", "greenwich_apparent_sidereal_time", replayFunction(GreenwichApparentSiderealTime), 44},
		{"fixtures/values", "angular_separation", replayFunction(AngularSeparation), 33},
		{"data/frame_inverses", "equatorial_to_ecliptic", replayFunction(EquatorialToEcliptic), 81},
		{"data/frame_inverses", "horizontal_to_equatorial", replayFunction(HorizontalToEquatorial), 81},
		{"data/frame_inverses", "parallactic_angle", replayFunction(ParallacticAngle), 31},
		{"data/precession", "precess_equatorial", replayFunction(PrecessEquatorial), 486},
		{"data/precession", "equatorial_to_galactic", replayFunction(EquatorialToGalactic), 29},
		{"data/precession", "galactic_to_equatorial", replayFunction(GalacticToEquatorial), 29},
	} {
		t.Run(c.name, func(t *testing.T) {
			r, failures := replay(must(fixture.Read("../tests/"+c.path+".tsv")), c.name, c.call)
			finish(t, failures)
			t.Logf("%s: %+v", c.name, r)
			if r.rows != c.rows {
				t.Errorf("counts: %+v", r)
			}
		})
	}
}
