//go:build cgo

package skycgo

import (
	"errors"
	"math"
	"reflect"
	"strconv"
	"strings"
	"sync"
	"testing"

	sky "github.com/ricemath/ricemath-sky-rust/go"
	"github.com/ricemath/ricemath-sky-rust/go/internal/fixture"
)

var agreementFunctions = []struct {
	name      string
	cgo, pure any
}{
	{"calendar_date", NewCalendarDate, sky.NewCalendarDate},
	{"delta_t", DeltaT, sky.DeltaT},
	{"tt_from_ut1", TtFromUt1, sky.TtFromUt1},
	{"ut1_from_tt", Ut1FromTt, sky.Ut1FromTt},
	{"mean_obliquity", MeanObliquity, sky.MeanObliquity},
	{"nutation", NewNutation, sky.NewNutation},
	{"ecliptic_to_equatorial", EclipticToEquatorial, sky.EclipticToEquatorial},
	{"equatorial_to_horizontal", EquatorialToHorizontal, sky.EquatorialToHorizontal},
	{"greenwich_mean_sidereal_time", GreenwichMeanSiderealTime, sky.GreenwichMeanSiderealTime},
	{"greenwich_apparent_sidereal_time", GreenwichApparentSiderealTime, sky.GreenwichApparentSiderealTime},
	{"angular_separation", AngularSeparation, sky.AngularSeparation},
	{"sun_position", NewSunPosition, sky.NewSunPosition},
	{"moon_position", NewMoonPosition, sky.NewMoonPosition},
	{"geocentric_observer", GeocentricObserver, sky.GeocentricObserver},
	{"topocentric_equatorial", TopocentricEquatorial, sky.TopocentricEquatorial},
	{"refraction_from_apparent", RefractionFromApparent, sky.RefractionFromApparent},
	{"refraction_from_true", RefractionFromTrue, sky.RefractionFromTrue},
	{"phase_angle", PhaseAngle, sky.PhaseAngle},
	{"illuminated_fraction", IlluminatedFraction, sky.IlluminatedFraction},
	{"bright_limb_angle", BrightLimbAngle, sky.BrightLimbAngle},
	{"moon_illumination", NewMoonIllumination, sky.NewMoonIllumination},
	{"next_moon_quarter", NextMoonQuarter, sky.NextMoonQuarter},
	{"sun_rise_set", SunRiseSet, sky.SunRiseSet},
	{"moon_rise_set", MoonRiseSet, sky.MoonRiseSet},
	{"twilight", NewTwilight, sky.NewTwilight},
	{"rise_transit_set", RiseTransitSet, sky.RiseTransitSet},
	{"julian_day", JulianDay, sky.JulianDay},
}

func number(t testing.TB, s string) float64 {
	t.Helper()
	v, err := strconv.ParseFloat(s, 64)
	if err != nil {
		t.Fatal(err)
	}
	return v
}

func table(t testing.TB) *fixture.Table {
	t.Helper()
	v, err := fixture.Read("../../tests/fixtures/values.tsv")
	if err != nil {
		t.Fatal(err)
	}
	return v
}

func rowArgs(t testing.TB, tab *fixture.Table, row []string) []float64 {
	t.Helper()
	a := make([]float64, 0, 7)
	for _, key := range strings.Fields("a1 a2 a3 a4 a5 a6 a7") {
		if s := row[tab.Col(key)]; s != "-" {
			a = append(a, number(t, s))
		}
	}
	return a
}

func evaluate(f any, variant string, a []float64) (*float64, error) {
	fn := reflect.ValueOf(f)
	in := make([]reflect.Value, fn.Type().NumIn())
	for i := range in {
		typ := fn.Type().In(i)
		switch {
		case typ.Kind() == reflect.Func:
			state := sky.BodyState{RightAscension: a[4], Declination: a[5], StandardAltitude: a[6]}
			in[i] = reflect.ValueOf(func(float64) (sky.BodyState, error) { return state, nil })
		case typ == reflect.TypeFor[sky.Twilight]():
			kind, _, _ := strings.Cut(variant, "/")
			in[i] = reflect.ValueOf(map[string]sky.Twilight{"civil": sky.TwilightCivil, "nautical": sky.TwilightNautical, "astronomical": sky.TwilightAstronomical}[kind])
		default:
			in[i] = reflect.ValueOf(a[i]).Convert(typ)
		}
	}
	out := fn.Call(in)
	if err, ok := out[1].Interface().(error); ok {
		return nil, err
	}
	value := out[0]
	if value.Kind() == reflect.Struct {
		name := strings.ReplaceAll(variant[strings.LastIndex(variant, "/")+1:], "_", "")
		value = value.FieldByNameFunc(func(field string) bool { return strings.EqualFold(field, name) })
	}
	if value.Kind() == reflect.Pointer {
		if value.IsNil() {
			return nil, nil
		}
		value = value.Elem()
	}
	v := value.Convert(reflect.TypeFor[float64]()).Float()
	return &v, nil
}

func distance(a, b float64, period string) float64 {
	d := a - b
	if period == "tau" {
		d = math.Remainder(d, 2*math.Pi)
	}
	return math.Abs(d)
}

func matches(err error, want string) bool {
	var invalid *sky.InvalidInputError
	if strings.HasPrefix(want, "InvalidInput:") {
		return errors.As(err, &invalid) && invalid.Name == strings.TrimPrefix(want, "InvalidInput:")
	}
	return want == "NoValue" && errors.Is(err, sky.ErrNoValue) || want == "NoConvergence" && errors.Is(err, sky.ErrNoConvergence)
}

func checkRow(t *testing.T, tab *fixture.Table, row []string, v *float64, err error) {
	t.Helper()
	col := func(key string) string { return row[tab.Col(key)] }
	want := col("error")
	switch {
	case want == "Absent":
		if err != nil || v != nil {
			t.Errorf("expected absent, got %v %v", v, err)
		}
	case want != "-":
		if !matches(err, want) {
			t.Errorf("expected %s, got %v", want, err)
		}
	default:
		if err != nil || v == nil {
			t.Errorf("expected value, got %v %v", v, err)
			return
		}
		o, tol := number(t, col("o")), number(t, col("tol"))
		if !(distance(*v, o, col("period")) <= tol) {
			t.Errorf("got %.17g oracle %.17g tolerance %g", *v, o, tol)
		}
		if col("x") != "-" {
			x := number(t, col("x"))
			if !(distance(*v, x, col("period")) <= tol+distance(x, o, col("period"))) {
				t.Error("route X failed")
			}
		}
	}
}

// Given every wrapped fixture row, when both packages run, then values and typed errors agree.
func TestFixtureAgreement(t *testing.T) {
	tab := table(t)
	total, equal := 0, 0
	for _, f := range agreementFunctions {
		t.Run(f.name, func(t *testing.T) {
			rows := 0
			for _, row := range tab.Rows {
				if row[tab.Col("function")] != f.name {
					continue
				}
				rows++
				total++
				a := rowArgs(t, tab, row)
				variant := row[tab.Col("variant")]
				c, ce := evaluate(f.cgo, variant, a)
				g, ge := evaluate(f.pure, variant, a)
				checkRow(t, tab, row, c, ce)
				checkRow(t, tab, row, g, ge)
				if c != nil && g != nil {
					if math.Float64bits(*c) == math.Float64bits(*g) {
						equal++
					}
					if !(distance(*c, *g, row[tab.Col("period")]) <= 2*number(t, row[tab.Col("tol")])) {
						t.Errorf("%s %v: packages differ", variant, a)
					}
				}
			}
			if rows == 0 {
				t.Fatal("no fixture rows")
			}
		})
	}
	t.Logf("equal bits: %d; fixture rows: %d", equal, total)
}

// Given eight concurrent callers, when inputs differ, then each receives its own result and detail.
func TestConcurrentCalls(t *testing.T) {
	var wg sync.WaitGroup
	for i := range 8 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for range 20 {
				year, month := 2000+int32(i&7), uint32(i&7)+1
				if i%2 == 1 {
					month = 13
				}
				c, ce := JulianDay(year, month, 1)
				g, ge := sky.JulianDay(year, month, 1)
				if c != g || (ce == nil) != (ge == nil) {
					t.Errorf("caller %d: %v %v / %v %v", i, c, ce, g, ge)
				}
				if ge != nil && !matches(ce, "InvalidInput:month") {
					t.Errorf("caller %d: %v", i, ce)
				}
				jd := sky.J2000 + float64(i)
				if i%2 == 0 {
					jd = math.NaN()
				}
				c, ce = MeanObliquity(jd)
				g, ge = sky.MeanObliquity(jd)
				if (ce == nil) != (ge == nil) || (ce == nil && distance(c, g, "") > 1e-15) {
					t.Errorf("caller %d: %v %v", i, c, ce)
				}
				if ge != nil && !matches(ce, "InvalidInput:jd_tt") {
					t.Errorf("caller %d: %v", i, ce)
				}
			}
		}()
	}
	wg.Wait()
}

func benchmarkArgs(b *testing.B, name string) []float64 {
	b.Helper()
	tab := table(b)
	for _, row := range tab.Rows {
		if row[tab.Col("function")] == name && row[tab.Col("error")] == "-" {
			return rowArgs(b, tab, row)
		}
	}
	b.Fatal("no good fixture row")
	return nil
}

func benchObliquity(b *testing.B, f func(float64) (float64, error)) {
	a := benchmarkArgs(b, "mean_obliquity")
	b.ResetTimer()
	for range b.N {
		if _, err := f(a[0]); err != nil {
			b.Fatal(err)
		}
	}
}

func benchEvents(b *testing.B, f func(float64, float64, float64, float64) (sky.DayEvents, error)) {
	a := benchmarkArgs(b, "sun_rise_set")
	b.ResetTimer()
	for range b.N {
		if _, err := f(a[0], a[1], a[2], a[3]); err != nil {
			b.Fatal(err)
		}
	}
}
func BenchmarkMeanObliquityGo(b *testing.B)  { benchObliquity(b, sky.MeanObliquity) }
func BenchmarkMeanObliquityCgo(b *testing.B) { benchObliquity(b, MeanObliquity) }
func BenchmarkSunRiseSetGo(b *testing.B)     { benchEvents(b, sky.SunRiseSet) }
func BenchmarkSunRiseSetCgo(b *testing.B)    { benchEvents(b, SunRiseSet) }

// Given callback failures, when C returns, then errors retain identity and panics resume in Go.
func TestCallbackFailures(t *testing.T) {
	want := &sky.NoConvergenceError{Reason: "callback stopped"}
	_, err := RiseTransitSet(sky.J2000, 0, 0, 0, func(float64) (sky.BodyState, error) { return sky.BodyState{}, want })
	if !errors.Is(err, want) {
		t.Fatalf("callback error: %v", err)
	}
	for _, wantPanic := range []any{new(int), nil} {
		func() {
			returned := false
			defer func() {
				got := recover()
				if returned || (wantPanic != nil && got != wantPanic) {
					t.Errorf("callback panic: returned=%v got=%v want=%v", returned, got, wantPanic)
				}
			}()
			_, _ = RiseTransitSet(sky.J2000, 0, 0, 0, func(float64) (sky.BodyState, error) { panic(wantPanic) })
			returned = true
		}()
	}
	for _, state := range []sky.BodyState{{RightAscension: math.NaN()}, {Declination: math.Pi}, {StandardAltitude: math.Inf(1)}} {
		_, err = RiseTransitSet(sky.J2000, 0, 0, 0, func(float64) (sky.BodyState, error) { return state, nil })
		var noValue *sky.NoValueError
		if !errors.As(err, &noValue) {
			t.Errorf("invalid state %v: %v", state, err)
		}
	}
	called := false
	_, err = RiseTransitSet(math.NaN(), 0, 0, 0, func(float64) (sky.BodyState, error) { called = true; return sky.BodyState{}, nil })
	if called || !matches(err, "InvalidInput:jd_ut1_start") {
		t.Errorf("validation: called=%v error=%v", called, err)
	}
}

// Given independent callbacks, when concurrent and nested C calls run, then each handle keeps its state.
func TestConcurrentCallbacks(t *testing.T) {
	var wg sync.WaitGroup
	for i := range 8 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			state := sky.BodyState{RightAscension: float64(i) / 8, Declination: float64(i) / 16, StandardAltitude: 0}
			body := func(jd float64) (sky.BodyState, error) {
				_, err := MeanObliquity(jd)
				return state, err
			}
			c, ce := RiseTransitSet(sky.J2000, 0, 0, 0, body)
			g, ge := sky.RiseTransitSet(sky.J2000, 0, 0, 0, body)
			if ce != nil || ge != nil {
				t.Errorf("callback %d: %v %v", i, ce, ge)
				return
			}
			for j, cv := range []*float64{c.Rise, c.Transit, c.Set} {
				gv := []*float64{g.Rise, g.Transit, g.Set}[j]
				if (cv == nil) != (gv == nil) || (cv != nil && math.Abs(*cv-*gv) > 2e-9) {
					t.Errorf("callback %d event %d disagrees", i, j)
				}
			}
		}()
	}
	wg.Wait()
}
