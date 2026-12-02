package sky

import (
	"math"
	"testing"
)

func TestHelpers(t *testing.T) {
	const eps = 0x1p-52
	for _, c := range [][3]float64{{degToRad(540), math.Pi, 4 * eps}, {degToRad(-90), -math.Pi / 2, 4 * eps}, {wrapTau(-math.Pi / 2), 1.5 * math.Pi, 8 * eps}} {
		if !within(math.Abs(c[0]-c[1]), c[2]) {
			t.Errorf("helper: %v", c)
		}
	}
	if wrapTau(-1e-300) >= 2*math.Pi || wrapTau(2*math.Pi) >= 1e-15 || intArg(-4713) != -4713 || uintArg(12) != 12 || pick("civil/rise", map[string]float64{"rise": 2}) != 2 || within(math.NaN(), 1) || diff(.1, 2*math.Pi-.1, "tau") <= 0 {
		t.Fatal("helper semantics")
	}
	if checkDeltaT("delta_t", 1e6) != nil || !errorMatches(checkDeltaT("delta_t", math.Inf(1)), "InvalidInput:delta_t") {
		t.Fatal("delta T bounds")
	}
}
