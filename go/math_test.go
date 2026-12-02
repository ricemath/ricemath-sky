package sky

import (
	"math"
	"testing"
)

func TestHelpers(t *testing.T) {
	const eps = 0x1p-52
	near(t, degToRad(540), math.Pi, 4*eps, "")
	near(t, degToRad(-90), -math.Pi/2, 4*eps, "")
	near(t, wrapTau(-math.Pi/2), 1.5*math.Pi, 8*eps, "")
	if wrapTau(-1e-300) >= 2*math.Pi || wrapTau(2*math.Pi) >= 1e-15 {
		t.Fatal("wrap range")
	}
	for _, c := range []struct {
		check     func(string, float64) error
		good, bad float64
		reason    string
	}{
		{checkFinite, -1e300, math.NaN(), "must be finite"},
		{checkLatitude, math.Pi / 2, 1.6, "must be finite and in [-pi/2, pi/2]"},
		{checkJd, J2000 + JDSpan, J2000 - JDSpan - 1, "must be finite and within 365250 days of J2000.0"},
		{checkDeltaT, -1e6, 1.5e6, "must be finite and at most 1e6 seconds in magnitude"},
	} {
		if err := c.check("x", c.good); err != nil {
			t.Fatal(err)
		}
		for _, bad := range []float64{c.bad, math.NaN(), math.Inf(1), math.Inf(-1)} {
			err := c.check("x", bad)
			if !errorMatches(err, "InvalidInput:x") || err.Error() != "invalid input x: "+c.reason {
				t.Errorf("check %g: %v", bad, err)
			}
		}
	}
}
