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
			name := strings.ReplaceAll(variant, "_", "")
			value = value.FieldByNameFunc(func(field string) bool { return strings.EqualFold(field, name) })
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
			r, failures := replay(must(fixture.Read("../tests/"+c.file)), c.function, phaseReplay(c.fn))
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
