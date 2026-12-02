package sky

import "testing"

func TestReplayFrames(t *testing.T) {
	for _, c := range []struct {
		path, name string
		call       replayCall
		rows       int
	}{
		{"fixtures/values", "mean_obliquity", replay1(MeanObliquity), 32},
		{"fixtures/values", "nutation", replay1(NewNutation), 64},
		{"fixtures/values", "ecliptic_to_equatorial", replay3(EclipticToEquatorial), 332},
		{"fixtures/values", "equatorial_to_horizontal", replay3(EquatorialToHorizontal), 564},
		{"fixtures/values", "greenwich_mean_sidereal_time", replay1(GreenwichMeanSiderealTime), 42},
		{"fixtures/values", "greenwich_apparent_sidereal_time", replay2(GreenwichApparentSiderealTime), 44},
		{"fixtures/values", "angular_separation", replay4(AngularSeparation), 33},
		{"data/frame_inverses", "equatorial_to_ecliptic", replay3(EquatorialToEcliptic), 81},
		{"data/frame_inverses", "horizontal_to_equatorial", replay3(HorizontalToEquatorial), 81},
		{"data/frame_inverses", "parallactic_angle", replay3(ParallacticAngle), 31},
		{"data/precession", "precess_equatorial", replay4(PrecessEquatorial), 486},
		{"data/precession", "equatorial_to_galactic", replay2(EquatorialToGalactic), 29},
		{"data/precession", "galactic_to_equatorial", replay2(GalacticToEquatorial), 29},
	} {
		t.Run(c.name, func(t *testing.T) {
			if r := replay(t, "../tests/"+c.path+".tsv", c.name, c.call); r.rows != c.rows {
				t.Errorf("counts: %+v", r)
			}
		})
	}
}
