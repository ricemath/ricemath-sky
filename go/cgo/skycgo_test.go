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

func require(t testing.TB, ok bool, context ...any) {
	t.Helper()
	if !ok {
		t.Fatal(context...)
	}
}

func number(t testing.TB, s string) float64 {
	v, err := strconv.ParseFloat(s, 64)
	require(t, err == nil, s, err)
	return v
}

func table(t testing.TB) *fixture.Table {
	tab, err := fixture.Read("../../tests/fixtures/values.tsv")
	require(t, err == nil, err)
	return tab
}

func rowArgs(t testing.TB, tab *fixture.Table, row []string) []float64 {
	var a []float64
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
	if period == "tau" {
		return math.Abs(math.Remainder(a-b, 2*math.Pi))
	}
	return math.Abs(a - b)
}

func matches(err error, want string) bool {
	var invalid *sky.InvalidInputError
	if strings.HasPrefix(want, "InvalidInput:") {
		return errors.As(err, &invalid) && invalid.Name == strings.TrimPrefix(want, "InvalidInput:")
	}
	return want == "NoValue" && errors.Is(err, sky.ErrNoValue) || want == "NoConvergence" && errors.Is(err, sky.ErrNoConvergence)
}

// Given every wrapped fixture row, when both packages run, then oracle, X and agreement bounds hold.
func TestFixtureAgreement(t *testing.T) {
	tab := table(t)
	total, equal := 0, 0
	for _, f := range agreementFunctions {
		rows := 0
		for _, row := range tab.Rows {
			col := func(k string) string { return row[tab.Col(k)] }
			if col("function") != f.name {
				continue
			}
			rows++
			total++
			c, ce := evaluate(f.cgo, col("variant"), rowArgs(t, tab, row))
			g, ge := evaluate(f.pure, col("variant"), rowArgs(t, tab, row))
			for _, pair := range []struct {
				value *float64
				err   error
			}{{c, ce}, {g, ge}} {
				v, err := pair.value, pair.err
				switch want := col("error"); want {
				case "Absent":
					require(t, v == nil && err == nil, f.name, row, v, err)
				case "-":
					require(t, v != nil && err == nil, f.name, row, err)
					o, tol := number(t, col("o")), number(t, col("tol"))
					require(t, distance(*v, o, col("period")) <= tol, f.name, row, *v)
					if col("x") != "-" {
						x := number(t, col("x"))
						require(t, distance(*v, x, col("period")) <= tol+distance(x, o, col("period")), f.name, row, "X")
					}
				default:
					require(t, matches(err, want), f.name, row, err)
				}
			}
			if c != nil && g != nil {
				require(t, distance(*c, *g, col("period")) <= 2*number(t, col("tol")), f.name, row, "agreement")
				if math.Float64bits(*c) == math.Float64bits(*g) {
					equal++
				}
			}
		}
		require(t, rows > 0, f.name, "no fixtures")
	}
	t.Logf("equal bits: %d; fixture rows: %d", equal, total)
}

// Given eight callers, when valid and invalid calls overlap, then values and fields stay local.
func TestConcurrentCalls(t *testing.T) {
	var wg sync.WaitGroup
	for i := range 8 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for range 20 {
				month := uint32(i + 1)
				if i%2 == 1 {
					month = 13
				}
				c, ce := JulianDay(int32(2000+i), month, 1)
				g, ge := sky.JulianDay(int32(2000+i), month, 1)
				if c != g || (ce == nil) != (ge == nil) || (ge != nil && !matches(ce, "InvalidInput:month")) {
					t.Errorf("caller %d: %v %v / %v %v", i, c, ce, g, ge)
				}
			}
		}()
	}
	wg.Wait()
}

func benchmarkArgs(b *testing.B, name string) []float64 {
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
		_, err := f(a[0])
		require(b, err == nil, err)
	}
}

func benchEvents(b *testing.B, f func(float64, float64, float64, float64) (sky.DayEvents, error)) {
	a := benchmarkArgs(b, "sun_rise_set")
	b.ResetTimer()
	for range b.N {
		_, err := f(a[0], a[1], a[2], a[3])
		require(b, err == nil, err)
	}
}
func BenchmarkMeanObliquityGo(b *testing.B)  { benchObliquity(b, sky.MeanObliquity) }
func BenchmarkMeanObliquityCgo(b *testing.B) { benchObliquity(b, MeanObliquity) }
func BenchmarkSunRiseSetGo(b *testing.B)     { benchEvents(b, sky.SunRiseSet) }
func BenchmarkSunRiseSetCgo(b *testing.B)    { benchEvents(b, SunRiseSet) }

// Given callback failures, when C returns, then the Go error or panic resumes.
func TestCallbackFailures(t *testing.T) {
	want := errors.New("callback stopped")
	_, err := RiseTransitSet(sky.J2000, 0, 0, 0, func(float64) (sky.BodyState, error) { return sky.BodyState{}, want })
	require(t, errors.Is(err, want), err)
	returned := false
	defer func() { require(t, !returned && recover() == want, "callback panic did not resume") }()
	_, _ = RiseTransitSet(sky.J2000, 0, 0, 0, func(float64) (sky.BodyState, error) { panic(want) })
	returned = true
}
