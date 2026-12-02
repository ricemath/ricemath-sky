package sky

import (
	"math"
	"testing"
)

func TestHelpers(t *testing.T) {
	for _, c := range [][3]float64{{degToRad(540), math.Pi, 4}, {degToRad(-90), -math.Pi / 2, 4}, {wrapTau(-math.Pi / 2), 1.5 * math.Pi, 8}} {
		if math.Abs(c[0]-c[1]) > c[2]*math.Nextafter(1, 2)-c[2] {
			t.Errorf("helper: %v", c)
		}
	}
	if wrapTau(-1e-300) >= 2*math.Pi || wrapTau(2*math.Pi) >= 1e-15 {
		t.Fatal("wrap range")
	}
}
