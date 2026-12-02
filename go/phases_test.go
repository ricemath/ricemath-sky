package sky

import (
	"errors"
	"math"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-sky-rust/go/internal/fixture"
)

// phaseReplay supports the enum and boolean fields absent from the scalar replay helper.
func phaseReplay(fn any) replayCall {
	return func(variant string, args []float64) (*float64, error) {
		out := reflect.ValueOf(fn).Call([]reflect.Value{reflect.ValueOf(args[0])})
		if err, ok := out[len(out)-1].Interface().(error); ok {
			return nil, err
		}
		value := out[0]
		if len(out) == 3 {
			if variant == "penumbra" {
				value = out[1]
			}
		} else if value.Kind() == reflect.Struct {
			names := map[string]string{"phase_angle": "PhaseAngle", "illuminated_fraction": "IlluminatedFraction", "jd_tt": "JdTt", "umbral_magnitude": "UmbralMagnitude", "penumbral_magnitude": "PenumbralMagnitude", "axis_distance": "AxisDistance"}
			name := names[variant]
			if name == "" {
				for _, field := range []string{"Elongation", "Quarter", "Perigee", "Distance", "Ascending", "Kind", "Separation"} {
					if strings.EqualFold(field, variant) {
						name = field
					}
				}
			}
			value = value.FieldByName(name)
		}
		var y float64
		switch {
		case value.Kind() == reflect.Bool:
			if value.Bool() {
				y = 1
			}
		case value.Kind() == reflect.Int:
			y = float64(value.Int())
		default:
			y = value.Float()
		}
		return &y, nil
	}
}

// Given generated tables, when all seven APIs run, then O/X values and named errors match.
func TestMoonIlluminationMoonQuarterMoonApsisMoonNodeLunarEclipseSolarEclipseReplay(t *testing.T) {
	for _, c := range []struct {
		file, function string
		fn             any
		rows, errors   int
	}{
		{"fixtures/values.tsv", "moon_illumination", NewMoonIllumination, 123, 12},
		{"fixtures/values.tsv", "next_moon_quarter", NextMoonQuarter, 64, 8},
		{"data/moon_apsides.tsv", "next_moon_apsis", NextMoonApsis, 98, 8},
		{"data/moon_apsides.tsv", "next_moon_node", NextMoonNode, 67, 7},
		{"data/lunar_eclipse.tsv", "lunar_shadow_radii", LunarShadowRadii, 25, 5},
		{"data/lunar_eclipse.tsv", "next_lunar_eclipse", NextLunarEclipse, 157, 7},
		{"data/solar_eclipse.tsv", "next_solar_eclipse", NextSolarEclipse, 81, 6},
	} {
		t.Run(c.function, func(t *testing.T) {
			seen := make(map[float64]bool)
			call := phaseReplay(c.fn)
			r, failures := replay(must(fixture.Read("../tests/"+c.file)), c.function, func(v string, a []float64) (*float64, error) {
				y, err := call(v, a)
				if v == "kind" && err == nil {
					seen[*y] = true
				}
				return y, err
			})
			if c.function == "next_lunar_eclipse" {
				checkPort(t, seen[0] && seen[1] && seen[2], seen)
			}
			if c.function == "next_solar_eclipse" {
				checkPort(t, len(seen) > 0, seen)
			}
			finish(t, failures)
			t.Logf("%s: %+v", c.function, r)
			checkPort(t, r.rows == c.rows && r.errorRows == c.errors && r.absentRows == 0, r)
		})
	}
}

// Given invalid instants, when illumination runs, then errors.As exposes the Rust input name.
func TestNewMoonIlluminationInvalidInput(t *testing.T) {
	for _, jd := range []float64{math.NaN(), math.Inf(1), math.Inf(-1), J2000 - JDSpan - 1, J2000 + JDSpan + 1} {
		_, err := NewMoonIllumination(jd)
		var invalid *InvalidInputError
		checkPort(t, errors.As(err, &invalid) && invalid.Name == "jd_tt" && errors.Is(err, ErrInvalidInput), jd, err)
	}
}

// Given consecutive phases, when advancing past each event, then all four occur cyclically and the initial quarter is within eight days.
func TestMoonQuarterCyclicallyAndWithinEightDays(t *testing.T) {
	for _, start := range []float64{J2000, 2460000} {
		from := start
		first := must(NextMoonQuarter(from))
		checkPort(t, first.JdTt > start && first.JdTt-start < 8, first)
		for offset := 0; offset < 4; offset++ {
			q := must(NextMoonQuarter(from))
			checkPort(t, q.Quarter == Quarter((int(first.Quarter)+offset)%4) && q.JdTt > from, q)
			from = q.JdTt + 1e-3
		}
	}
}

// Given new and full phases, when illumination is computed, then geometric bounds and synodic months agree.
func TestMoonIlluminationNewFullAndSynodicMonth(t *testing.T) {
	for _, start := range []float64{J2000, 2460000} {
		from, previous := start, 0.0
		newCount, fullCount := 0, 0
		for i := 0; i < 8; i++ {
			q := must(NextMoonQuarter(from))
			fraction := must(NewMoonIllumination(q.JdTt)).IlluminatedFraction
			if q.Quarter == QuarterNew {
				checkPort(t, fraction < .01, q, fraction)
				if previous != 0 {
					checkPort(t, q.JdTt-previous >= 29.2 && q.JdTt-previous < 29.9, q)
				}
				previous = q.JdTt
				newCount++
			}
			if q.Quarter == QuarterFull {
				checkPort(t, fraction > .99, q, fraction)
				fullCount++
			}
			from = q.JdTt + 1e-3
		}
		checkPort(t, newCount == 2 && fullCount == 2, newCount, fullCount)
	}
}

// Given each quarter time, when searching just before it, then the same phase is recovered across the wrap.
func TestMoonQuarterSearchesJustBeforeEachQuarter(t *testing.T) {
	from := J2000
	for i := 0; i < 4; i++ {
		q := must(NextMoonQuarter(from))
		before := must(NextMoonQuarter(q.JdTt - 1e-3))
		checkPort(t, before.Quarter == q.Quarter && math.Abs(before.JdTt-q.JdTt) < 1e-8, q, before)
		from = q.JdTt + 1e-3
	}
}

// Given successive apsides and nodes, when advancing beyond each, then directions and distance extrema alternate.
func TestMoonApsisMoonNodeEventsAlternate(t *testing.T) {
	a, n := must(NextMoonApsis(J2000)), must(NextMoonNode(J2000))
	for i := 0; i < 2; i++ {
		b, m := must(NextMoonApsis(a.JdTt+.001)), must(NextMoonNode(n.JdTt+.001))
		checkPort(t, a.Perigee != b.Perigee && b.JdTt-a.JdTt >= 12 && b.JdTt-a.JdTt < 17 && b.Perigee == (b.Distance < 370000), a, b)
		checkPort(t, n.Ascending != m.Ascending && m.JdTt-n.JdTt >= 12.5 && m.JdTt-n.JdTt < 15, n, m)
		a, n = b, m
	}
}

// Given successive eclipse searches, when geometry is evaluated, then shadow radii and lunation spacing agree.
func TestLunarEclipseGeometryAndSequence(t *testing.T) {
	start := J2000
	for i := 0; i < 18; i++ {
		e := must(NextLunarEclipse(start))
		m := must(NewMoonPosition(e.JdTt))
		u, p, err := LunarShadowRadii(e.JdTt)
		checkPort(t, err == nil && e.JdTt > start && math.Abs(m.Latitude) < 1.6*math.Pi/180, e, err)
		checkPort(t, e.UmbralMagnitude < e.PenumbralMagnitude && e.PenumbralMagnitude > 0 && u > 0 && u < p && e.Separation < p+math.Asin(1737.4/m.Distance), e, u, p)
		next := must(NextLunarEclipse(e.JdTt + 1))
		months := math.Round((next.JdTt - e.JdTt) / 29.5)
		checkPort(t, months >= 1 && months <= 8 && math.Abs(next.JdTt-e.JdTt-29.5*months) < 1.5, e, next)
		start = e.JdTt + 1
	}
}

// Given historical eclipse days, when searching from twenty days earlier, then date and kind agree.
func TestSolarEclipseKnown(t *testing.T) {
	for _, c := range []struct {
		day  float64
		kind SolarEclipseKind
	}{
		{2457986.5, SolarEclipseKindTotal},
		{2458666.5, SolarEclipseKindTotal},
		{2459021.5, SolarEclipseKindAnnular},
		{2460231.5, SolarEclipseKindAnnular},
		{2460408.5, SolarEclipseKindTotal},
	} {
		e := must(NextSolarEclipse(c.day - 20))
		checkPort(t, e.JdTt >= c.day && e.JdTt < c.day+1 && e.Kind == c.kind, c, e)
	}
}

// Given successive solar eclipses, when compared with new Moons, then each is within 0.3 day.
func TestSolarEclipseNearNewMoon(t *testing.T) {
	start := J2000
	for i := 0; i < 12; i++ {
		e := must(NextSolarEclipse(start))
		cursor := e.JdTt - 3
		for {
			q := must(NextMoonQuarter(cursor))
			cursor = q.JdTt + 1e-7
			if q.Quarter == QuarterNew {
				checkPort(t, math.Abs(q.JdTt-e.JdTt) < .3 && e.AxisDistance < 1.6, q, e)
				break
			}
		}
		start = e.JdTt + 1
	}
}

// Given public enum values, when formatted, then names and unknown values remain distinct.
func TestMoonQuarterLunarEclipseKindSolarEclipseKindStrings(t *testing.T) {
	for _, c := range []struct{ got, want string }{
		{QuarterNew.String(), "New"},
		{QuarterFirstQuarter.String(), "FirstQuarter"},
		{QuarterFull.String(), "Full"},
		{QuarterLastQuarter.String(), "LastQuarter"},
		{LunarEclipseKindPenumbral.String(), "Penumbral"},
		{LunarEclipseKindPartial.String(), "Partial"},
		{LunarEclipseKindTotal.String(), "Total"},
		{SolarEclipseKindPartial.String(), "Partial"},
		{SolarEclipseKindAnnular.String(), "Annular"},
		{SolarEclipseKindTotal.String(), "Total"},
		{Quarter(-1).String(), "Unknown"},
		{LunarEclipseKind(3).String(), "Unknown"},
		{SolarEclipseKind(3).String(), "Unknown"},
	} {
		checkPort(t, c.got == c.want, c)
	}
}
