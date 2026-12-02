package sky

import (
	"strings"
	"testing"

	"github.com/ricemath/ricemath-sky-rust/go/internal/fixture"
)

func TestReplayFrames(t *testing.T) {
	total := 0
	for key, f := range map[string]any{
		"fixtures/values:mean_obliquity":                   MeanObliquity,
		"fixtures/values:nutation":                         NewNutation,
		"fixtures/values:ecliptic_to_equatorial":           EclipticToEquatorial,
		"fixtures/values:equatorial_to_horizontal":         EquatorialToHorizontal,
		"fixtures/values:greenwich_mean_sidereal_time":     GreenwichMeanSiderealTime,
		"fixtures/values:greenwich_apparent_sidereal_time": GreenwichApparentSiderealTime,
		"fixtures/values:angular_separation":               AngularSeparation,
		"data/frame_inverses:equatorial_to_ecliptic":       EquatorialToEcliptic,
		"data/frame_inverses:horizontal_to_equatorial":     HorizontalToEquatorial,
		"data/frame_inverses:parallactic_angle":            ParallacticAngle,
		"data/precession:precess_equatorial":               PrecessEquatorial,
		"data/precession:equatorial_to_galactic":           EquatorialToGalactic,
		"data/precession:galactic_to_equatorial":           GalacticToEquatorial,
	} {
		path, name, _ := strings.Cut(key, ":")
		r, failures := replay(must(fixture.Read("../tests/"+path+".tsv")), name, replayFunction(f))
		finish(t, failures)
		t.Logf("%s: %+v", name, r)
		total += r.rows
	}
	if total != 1111+193+544 || intArg(-4713) != -4713 || uintArg(12) != 12 || checkDeltaT("delta_t", 0) != nil {
		t.Errorf("rows: %d", total)
	}
}
