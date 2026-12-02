package sky

import (
	"math"
	"testing"
)

func TestHelpers(t *testing.T) {
	const eps = 0x1p-52
	if math.Abs(degToRad(540)-math.Pi) > 4*eps || math.Abs(degToRad(-90)+math.Pi/2) > 4*eps || math.Abs(wrapTau(-math.Pi/2)-1.5*math.Pi) > 8*eps || wrapTau(-1e-300) >= 2*math.Pi || wrapTau(2*math.Pi) >= 1e-15 {
		t.Fatal("angle helpers")
	}
}
