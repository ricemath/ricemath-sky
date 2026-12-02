package sky

import (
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
			name := strings.ReplaceAll(variant, "_", "")
			value = value.FieldByNameFunc(func(field string) bool { return strings.EqualFold(field, name) })
		}
		if value.Kind() == reflect.Bool {
			value = reflect.ValueOf(map[bool]float64{true: 1}[value.Bool()])
		}
		y := value.Convert(reflect.TypeFor[float64]()).Float()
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
			r, failures := replay(must(fixture.Read("../tests/"+c.file)), c.function, phaseReplay(c.fn))
			finish(t, failures)
			t.Logf("%s: %+v", c.function, r)
			checkPort(t, r.rows == c.rows && r.errorRows == c.errors && r.absentRows == 0, r)
		})
	}
}

func TestSolarEclipseKnown(t *testing.T) {
	for day, kind := range map[float64]SolarEclipseKind{
		2457986.5: SolarEclipseKindTotal,
		2458666.5: SolarEclipseKindTotal,
		2459021.5: SolarEclipseKindAnnular,
		2460231.5: SolarEclipseKindAnnular,
		2460408.5: SolarEclipseKindTotal,
	} {
		e := must(NextSolarEclipse(day - 20))
		checkPort(t, e.JdTt >= day && e.JdTt < day+1 && e.Kind == kind, day, e)
	}
}
