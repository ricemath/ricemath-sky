package sky

import (
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-sky-rust/go/internal/fixture"
)

// Given values.tsv, when moon_position is replayed, then values and named errors match.
func TestNewMoonPositionReplay(t *testing.T) {
	r, f := replay(must(fixture.Read("../tests/fixtures/values.tsv")), "moon_position", replayFunction(NewMoonPosition))
	finish(t, f)
	t.Logf("moon_position: %+v", r)
	checkPort(t, r.rows == 308 && r.errorRows == 28 && r.absentRows == 0, r)
}

// Given generated moon_local.tsv, when both lunar local functions run, then O/X values and named errors match.
func TestMoonTopocentricMoonHorizontalReplay(t *testing.T) {
	data := must(os.ReadFile("../tests/data/moon_local.tsv"))
	rows := map[string]int{}
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" || strings.HasPrefix(line, "#") || strings.HasPrefix(line, "function\t") {
			continue
		}
		c := strings.Split(line, "\t")
		if len(c) != 12 {
			t.Fatalf("expected 12 columns: %q", line)
		}
		var a [5]float64
		for i := range a {
			a[i] = must(strconv.ParseFloat(c[i+2], 64))
		}
		y, err := replayMoonLocal(t, c[0], c[1], a)
		rows[c[0]]++
		if c[7] != "-" {
			var invalid *InvalidInputError
			checkPort(t, errors.As(err, &invalid) && invalid.Name == c[7], line, err)
			continue
		}
		checkPort(t, err == nil, line, err)
		tol := must(strconv.ParseFloat(c[10], 64))
		for _, reference := range c[8:10] {
			diff := y - must(strconv.ParseFloat(reference, 64))
			if c[11] == "tau" {
				diff = math.Remainder(diff, 2*math.Pi)
			}
			checkPort(t, math.Abs(diff) <= tol, line, y, diff)
		}
	}
	checkPort(t, rows["moon_topocentric"] == 2172 && rows["moon_horizontal"] == 2172, rows)
	t.Logf("moon_local O/X replay: %+v", rows)
}

// Given dates of 2024, when the Moon is computed, then distance, parallax and latitude hold.
func TestNewMoonPositionProperties(t *testing.T) {
	for d := uint32(0); d < 30; d++ {
		jd := must(JulianDay(2024, d/3+1, float64(d%3*10+1)))
		m := must(NewMoonPosition(jd))
		checkPort(t, m.Distance >= 356000 && m.Distance <= 407000 && math.Abs(m.Latitude) <= 5.4*math.Pi/180, jd, m)
		checkPort(t, math.Abs(m.Parallax-math.Asin(EarthEquatorialRadiusKm/m.Distance)) < 1e-15, jd)
		next := must(NewMoonPosition(jd + 1))
		step := wrapTau(next.Longitude-m.Longitude) * 180 / math.Pi
		checkPort(t, step >= 10 && step <= 16, jd, step)
	}
}

// Given a date 400000 days after J2000, when NewMoonPosition runs, then jd_tt is named.
func TestNewMoonPositionRejectsJdOutsideSpan(t *testing.T) {
	_, err := NewMoonPosition(J2000 + 400000)
	var invalid *InvalidInputError
	checkPort(t, errors.As(err, &invalid) && invalid.Name == "jd_tt", err)
}

func replayMoonLocal(t *testing.T, function, variant string, a [5]float64) (float64, error) {
	t.Helper()
	var y float64
	var err error
	switch function {
	case "moon_topocentric":
		var q Equatorial
		q, err = MoonTopocentric(a[0], a[1], a[2], a[3], a[4])
		y = q.RightAscension
		if variant == "declination" {
			y = q.Declination
		}
	case "moon_horizontal":
		var q Horizontal
		q, err = MoonHorizontal(a[0], a[1], a[2], a[3], a[4])
		y = q.Azimuth
		if variant == "altitude" {
			y = q.Altitude
		}
	default:
		t.Fatalf("unknown function: %q", function)
	}
	return y, err
}
