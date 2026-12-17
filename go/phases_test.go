package sky

import (
	"math"
	"reflect"
	"strings"
	"testing"

	"ricemath.com/sky/internal/fixture"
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
			r, failures := replay(must(fixture.Read(tablePath(t, c.file))), c.function, phaseReplay(c.fn))
			finish(t, failures)
			t.Logf("%s: %+v", c.function, r)
			checkPort(t, r.rows == c.rows && r.errorRows == c.errors && r.absentRows == 0, r)
		})
	}
}

func localSolarField(e *LocalSolarEclipse, name string) (float64, bool) {
	if name == "kind" {
		if e == nil {
			return 0, true
		}
		return float64(e.Kind) + 1, true
	}
	if e == nil {
		return 0, false
	}
	alt := strings.HasSuffix(name, "_alt")
	contact := func(c *LocalContact) (float64, bool) {
		if c == nil {
			return 0, false
		}
		if alt {
			return c.SunAltitude, true
		}
		return c.JdTt, true
	}
	switch strings.TrimSuffix(name, "_alt") {
	case "max":
		return contact(&e.Maximum)
	case "c1":
		return contact(&e.FirstContact)
	case "c2":
		return contact(e.SecondContact)
	case "c3":
		return contact(e.ThirdContact)
	case "c4":
		return contact(&e.FourthContact)
	case "magnitude":
		return e.Magnitude, true
	case "ratio":
		return e.MoonSunRatio, true
	default:
		return 0, false
	}
}

// Given the mpmath and numpy references, when LocalSolarEclipse runs, then each field is within its row tolerance.
func TestLocalSolarEclipseAgreesWithRustReference(t *testing.T) {
	table := must(fixture.Read(repoPath(t, "tests/reference/local_solar_eclipse.tsv")))
	type args struct{ jd, dt, lat, lon, h float64 }
	cache := map[args]struct {
		e   *LocalSolarEclipse
		err error
	}{}
	rows := 0
	for _, row := range table.Rows {
		col := func(name string) string { return row[table.Col(name)] }
		if col("function") != "local_solar_eclipse" {
			continue
		}
		key := args{num(col("jd_tt")), num(col("delta_t")), num(col("latitude")), num(col("longitude")), num(col("height_m"))}
		got, ok := cache[key]
		if !ok {
			e, err := NewLocalSolarEclipse(key.jd, key.dt, key.lat, key.lon, key.h)
			got = struct {
				e   *LocalSolarEclipse
				err error
			}{e, err}
			cache[key] = got
		}
		if got.err != nil {
			t.Fatalf("%s: %v", col("variant"), got.err)
		}
		y, present := localSolarField(got.e, col("variant"))
		o, tol, x := num(col("o")), num(col("tol")), num(col("x"))
		if !present || math.Abs(y-o) > tol || math.Abs(y-x) > tol+math.Abs(x-o) {
			t.Errorf("%s: got %v present %v o %v x %v tol %v", col("variant"), y, present, o, x, tol)
		}
		rows++
	}
	checkPort(t, rows > 50, rows)
}

// Given the greatest eclipse after 2024-01-01, when circumstances at Dallas are asked, then it is total, ordered, and the Sun is up.
func TestLocalSolarEclipseDallasIsTotalAndOrdered(t *testing.T) {
	greatest := must(NextSolarEclipse(2_460_310.5))
	lat, lon := 32.78*math.Pi/180, -96.80*math.Pi/180
	e := must(NewLocalSolarEclipse(greatest.JdTt, 69, lat, lon, 150))
	checkPort(t, e != nil && e.Kind == LocalSolarEclipseKindTotal && e.Magnitude >= 1 && e.MoonSunRatio > 1, e)
	checkPort(t, e.SecondContact != nil && e.ThirdContact != nil, e)
	times := []LocalContact{e.FirstContact, *e.SecondContact, e.Maximum, *e.ThirdContact, e.FourthContact}
	for i := 1; i < len(times); i++ {
		checkPort(t, times[i-1].JdTt < times[i].JdTt && times[i].SunAltitude > 0, times)
	}
	checkPort(t, times[0].SunAltitude > 0, times)
	checkPort(t, e.Kind.String() == "Total" && LocalSolarEclipseKind(-1).String() == "Unknown", e.Kind)
}

// Given one input out of range, when LocalSolarEclipse runs, then the error names it; the latitude edges are accepted.
func TestLocalSolarEclipseRejectsInvalidInputs(t *testing.T) {
	good := [5]float64{2_460_409.26, 69, 0.5, -1.7, 100}
	for _, tc := range []struct {
		index int
		value float64
		name  string
	}{
		{0, math.NaN(), "jd_tt"},
		{0, J2000 + 365_251, "jd_tt"},
		{1, 2e6, "delta_t"},
		{2, 1.6, "latitude"},
		{3, math.Inf(1), "longitude"},
		{4, 2e5, "height_m"},
	} {
		a := good
		a[tc.index] = tc.value
		_, err := NewLocalSolarEclipse(a[0], a[1], a[2], a[3], a[4])
		checkPort(t, errorMatches(err, "InvalidInput:"+tc.name), tc, err)
	}
	for _, latitude := range []float64{-math.Pi / 2, math.Pi / 2} {
		_, err := NewLocalSolarEclipse(good[0], 69, latitude, 0, 0)
		checkPort(t, err == nil, latitude, err)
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
		// JdTt is a float instant inside [day, day+1), not an integer day index.
		end := day + 1
		checkPort(t, e.JdTt >= day && e.JdTt < end && e.Kind == kind, day, e)
	}
}
