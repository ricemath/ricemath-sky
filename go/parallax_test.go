package sky

import (
	"math"
	"testing"
)

func TestReplayGeocentricObserver(t *testing.T) {
	replayGeometry(t, "geocentric_observer", GeocentricObserver, 90, 10)
}

func TestReplayTopocentricEquatorial(t *testing.T) {
	replayGeometry(t, "topocentric_equatorial", TopocentricEquatorial, 254, 14)
}

func TestObserverPositionHeightZeroLiesOnEllipsoid(t *testing.T) {
	for _, latitude := range []float64{-math.Pi / 2, -1, 0, 0.7, math.Pi / 2} {
		var o ObserverPosition = must(GeocentricObserver(latitude, 0))
		scaled := o.RhoSin / (1 - EarthFlattening)
		ellipse := scaled*scaled + o.RhoCos*o.RhoCos
		if math.Abs(ellipse-1) >= 1e-15 {
			t.Errorf("latitude %g: %g", latitude, ellipse)
		}
	}
}

func TestTopocentricEquatorialFarBodyKeepsItsDirection(t *testing.T) {
	parallax := EarthEquatorialRadiusKm / 1e12
	q := must(TopocentricEquatorial(1, 0, 1e12, 0, 0, 1+math.Pi/2))
	shift := must(AngularSeparation(1, 0, q.RightAscension, q.Declination))
	if shift <= parallax*0.5 || shift >= parallax+1e-12 {
		t.Errorf("shift %g, parallax %g", shift, parallax)
	}
}

func TestTopocentricEquatorialMoonDeclinationShiftIsUnder1Point1Degrees(t *testing.T) {
	q := must(TopocentricEquatorial(0.5, 0, 384400, 0.9, 0, 0.5))
	shift := math.Abs(q.Declination)
	if shift >= 1.1*math.Pi/180 || shift <= 0.5*math.Pi/180 || math.Abs(q.Declination-0.9) <= 0.9 {
		t.Errorf("declination %g, shift %g", q.Declination, shift)
	}
}

func TestTopocentricEquatorialZenithObjectKeepsItsDirection(t *testing.T) {
	for _, latitude := range []float64{-1.4, -0.2, 0, 0.9, math.Pi / 2} {
		for _, height := range []float64{0, 1500} {
			o := must(GeocentricObserver(latitude, height))
			dec := math.Atan2(o.RhoSin, o.RhoCos)
			q := must(TopocentricEquatorial(1.3, dec, 15000, latitude, height, 1.3))
			shift := must(AngularSeparation(1.3, dec, q.RightAscension, q.Declination))
			if shift >= 1e-12 {
				t.Errorf("latitude %g height %g: shift %g", latitude, height, shift)
			}
		}
	}
}
