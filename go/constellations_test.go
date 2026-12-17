package sky

import (
	"errors"
	"math"
	"testing"
)

func cRow(lo, hi, dec float64, name string) ConstellationBoundary {
	return ConstellationBoundary{lo, hi, dec, [3]byte([]byte(name))}
}

// Made-up rows, as in tests/constellations.rs: north cap, two halves of a band, the rest.
func cTable() []ConstellationBoundary {
	return []ConstellationBoundary{cRow(0, 2*math.Pi, 1, "Cap"), cRow(0, 3, -0.5, "Eas"), cRow(3, 2*math.Pi, -0.5, "Wes"), cRow(0, 2*math.Pi, -math.Pi/2, "Sou")}
}

// Given made-up rows, when looking up B1875.0 places, then the first row with included low edges wins and the right ascension wraps.
func TestConstellationAtB1875Rows(t *testing.T) {
	cases := []struct {
		ra, dec float64
		want    string
	}{{2, 1.2, "Cap"}, {2, 1, "Cap"}, {2, 0.9, "Eas"}, {0, 0, "Eas"}, {3, 0, "Wes"}, {2.999, -0.5, "Eas"}, {5, -0.6, "Sou"}, {2*math.Pi + 4, 0, "Wes"}, {-1, 0, "Wes"}}
	for _, c := range cases {
		got, err := ConstellationAtB1875(c.ra, c.dec, cTable())
		if err != nil || got == nil || string(got[:]) != c.want {
			t.Errorf("%v: %v %v want %s", c, got, err, c.want)
		}
	}
	if got, err := ConstellationAtB1875(1, 0, nil); got != nil || err != nil {
		t.Errorf("empty table: %v %v", got, err)
	}
}

// Given a direction of J2000.0 and one row for the whole sky, when looking up, then the label returns; a narrow row at the precessed place holds it.
func TestConstellationAtPrecesses(t *testing.T) {
	all := []ConstellationBoundary{cRow(0, 2*math.Pi, -math.Pi/2, "Aaa")}
	if got, err := ConstellationAt(1, 0.5, J2000, all); err != nil || got == nil || string(got[:]) != "Aaa" {
		t.Errorf("%v %v", got, err)
	}
	place, err := PrecessEquatorial(1, 0.5, J2000, JdB1875)
	if err != nil {
		t.Fatal(err)
	}
	row := []ConstellationBoundary{cRow(place.RightAscension-1e-6, place.RightAscension+1e-6, place.Declination-1e-6, "Hit")}
	got, err := ConstellationAt(1, 0.5, J2000, row)
	if err != nil || got == nil || string(got[:]) != "Hit" {
		t.Errorf("precessed place not found: %v %v", got, err)
	}
	got, err = ConstellationAt(1, 0.5, JdB1875, row)
	if err != nil || got != nil {
		t.Errorf("unprecessed place found: %v %v", got, err)
	}
	if want := 2415020.31352 - 25*365.242198781; math.Abs(JdB1875-want) > 1e-6 {
		t.Errorf("JdB1875 %v", JdB1875)
	}
}

// Given bad inputs, when looking up, then the named InvalidInputError follows the argument order.
func TestConstellationInvalidInputs(t *testing.T) {
	bad := []ConstellationBoundary{cRow(0, 1, 0, "Aaa"), cRow(0, 1, 0.5, "Bbb")}
	cases := []struct {
		ra, dec, jd float64
		rows        []ConstellationBoundary
		name        string
	}{
		{math.NaN(), 9, J2000, bad, "right_ascension"},
		{0, 2, J2000, bad, "declination"},
		{0, 0, J2000 + 1e9, bad, "jd_tt"},
		{0, 0, J2000, bad, "boundaries"},
		{0, 0, J2000, []ConstellationBoundary{cRow(1, 1, 0, "Aaa")}, "boundaries"},
		{0, 0, J2000, []ConstellationBoundary{cRow(0, 7, 0, "Aaa")}, "boundaries"},
		{0, 0, J2000, []ConstellationBoundary{cRow(0, 1, -2, "Aaa")}, "boundaries"},
	}
	for _, c := range cases {
		_, err := ConstellationAt(c.ra, c.dec, c.jd, c.rows)
		var e *InvalidInputError
		if !errors.As(err, &e) || e.Name != c.name {
			t.Errorf("%v: %v", c, err)
		}
	}
	if _, err := ConstellationAtB1875(0, 0, bad); !errors.Is(err, ErrInvalidInput) {
		t.Error(err)
	}
}
