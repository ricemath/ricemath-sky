package sky

import (
	"errors"
	"math"
	"os"
	"reflect"
	"strconv"
	"strings"
	"testing"
	"time"
)

// SVERIF F2 (D5.4, D5.13-D5.17): fresh route-O replay of the generated tuples through the pure Go surface.
// The oracle file comes from tools/sverif/fresh_points.py (mpmath); nothing here calls the crate.

var svFunctions = map[string]any{
	"angular_separation": AngularSeparation, "bright_limb_angle": BrightLimbAngle, "calendar_date": NewCalendarDate,
	"day_of_week": DayOfWeek, "day_of_year": DayOfYear, "delta_t": DeltaT, "ecliptic_to_equatorial": EclipticToEquatorial,
	"equation_of_time": EquationOfTime, "equatorial_to_ecliptic": EquatorialToEcliptic, "equatorial_to_galactic": EquatorialToGalactic,
	"equatorial_to_horizontal": EquatorialToHorizontal, "equinox_solstice": EquinoxSolstice, "galactic_to_equatorial": GalacticToEquatorial,
	"geocentric_observer": GeocentricObserver, "greenwich_apparent_sidereal_time": GreenwichApparentSiderealTime,
	"greenwich_mean_sidereal_time": GreenwichMeanSiderealTime, "gregorian_easter": GregorianEaster,
	"horizontal_to_equatorial": HorizontalToEquatorial, "illuminated_fraction": IlluminatedFraction, "jd_from_unix": JdFromUnix,
	"julian_day": JulianDay, "lunar_shadow_radii": LunarShadowRadii, "mean_obliquity": MeanObliquity, "moon_horizontal": MoonHorizontal,
	"moon_illumination": NewMoonIllumination, "moon_position": NewMoonPosition, "moon_rise_set": MoonRiseSet,
	"moon_topocentric": MoonTopocentric, "next_lunar_eclipse": NextLunarEclipse, "next_moon_apsis": NextMoonApsis,
	"next_moon_node": NextMoonNode, "next_moon_quarter": NextMoonQuarter, "next_solar_eclipse": NextSolarEclipse,
	"next_solar_longitude": NextSolarLongitude, "nutation": NewNutation, "parallactic_angle": ParallacticAngle, "phase_angle": PhaseAngle,
	"precess_equatorial": PrecessEquatorial, "refraction_from_apparent": RefractionFromApparent, "refraction_from_true": RefractionFromTrue,
	"rise_transit_set": RiseTransitSet, "sun_horizontal": SunHorizontal, "sun_hour_angle": SunHourAngle, "sun_position": NewSunPosition,
	"sun_rise_set": SunRiseSet, "topocentric_equatorial": TopocentricEquatorial, "tt_from_ut1": TtFromUt1, "twilight": NewTwilight,
	"unix_from_jd": UnixFromJd, "ut1_from_tt": Ut1FromTt,
}

func svCamel(s string) string {
	var b strings.Builder
	for _, p := range strings.Split(s, "_") {
		b.WriteString(strings.ToUpper(p[:1]) + p[1:])
	}
	return b.String()
}

func svConvert(t reflect.Type, v float64) reflect.Value {
	out := reflect.New(t).Elem()
	switch t.Kind() { //nolint:exhaustive // only the parameter kinds of the API occur; the default panics
	case reflect.Float64:
		out.SetFloat(v)
	case reflect.Int32, reflect.Int:
		out.SetInt(int64(v))
	case reflect.Uint32:
		out.SetUint(uint64(v))
	default:
		panic("unsupported parameter " + t.String())
	}
	return out
}

func svNumber(v reflect.Value, field string) (float64, bool) {
	switch v.Kind() { //nolint:exhaustive // only the result kinds of the API occur; the code after panics
	case reflect.Float64:
		return v.Float(), true
	case reflect.Int, reflect.Int32, reflect.Int64:
		return float64(v.Int()), true
	case reflect.Uint32:
		return float64(v.Uint()), true
	case reflect.Bool:
		if v.Bool() {
			return 1, true
		}
		return 0, true
	case reflect.Pointer:
		if v.IsNil() {
			return 0, false
		}
		return v.Elem().Float(), true
	case reflect.Struct:
		f := v.FieldByName(svCamel(field))
		if !f.IsValid() {
			panic("missing field " + field + " of " + v.Type().String())
		}
		return svNumber(f, field)
	}
	panic("unsupported result " + v.Type().String())
}

// svRun calls one operation; the result is the single value, the named field or the member at index.
func svRun(name, variant string, a []float64) (float64, bool) {
	fn := reflect.ValueOf(svFunctions[name])
	t := fn.Type()
	in := make([]reflect.Value, 0, t.NumIn())
	if name == "twilight" {
		a = append(a, float64(map[string]int{"civil": 0, "nautical": 1, "astronomical": 2}[strings.Split(variant, "/")[0]]))
	}
	for i := 0; i < t.NumIn(); i++ {
		if t.In(i).Kind() == reflect.Func {
			state := BodyState{a[4], a[5], a[6]}
			in = append(in, reflect.ValueOf(func(float64) (BodyState, error) { return state, nil }))
			continue
		}
		in = append(in, svConvert(t.In(i), a[i]))
	}
	out := fn.Call(in)
	if err := out[len(out)-1]; !err.IsNil() {
		panic(name + ": " + err.Interface().(error).Error())
	}
	field := variant[strings.LastIndex(variant, "/")+1:]
	if len(out) == 3 { // two results: (month, day) or (umbra, penumbra)
		order := map[string]int{"month": 0, "day": 1, "umbra": 0, "penumbra": 1}
		return svNumber(out[order[field]], field)
	}
	return svNumber(out[0], field)
}

func TestSverifFreshOracleFieldsPureGo(t *testing.T) {
	start := time.Now()
	data, err := os.ReadFile("../tests/sverif/generated/fresh_points.tsv")
	if err != nil {
		t.Fatal(err)
	}
	covered := map[string]bool{}
	rows := 0
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" || strings.HasPrefix(line, "#") || strings.HasPrefix(line, "function\t") {
			continue
		}
		c := strings.Split(line, "\t")
		if c[0] == "phase_angle_extreme" {
			continue
		}
		var a []float64
		for _, x := range c[2:9] {
			if x != "-" {
				v, _ := strconv.ParseFloat(x, 64)
				a = append(a, v)
			}
		}
		want, _ := strconv.ParseFloat(c[10], 64)
		bound, _ := strconv.ParseFloat(c[12], 64)
		got, ok := svRun(c[0], c[1], a)
		if !ok {
			t.Errorf("%s/%s: unexpected absent time", c[0], c[1])
			continue
		}
		d := got - want
		if c[13] == "tau" {
			d = math.Atan2(math.Sin(d), math.Cos(d))
		}
		if math.IsNaN(got) || math.Abs(d) > bound {
			t.Errorf("%s/%s: got %v want %v bound %v", c[0], c[1], got, want, bound)
		}
		covered[c[0]] = true
		rows++
	}
	if len(covered) != 50 || rows < 300 {
		t.Errorf("covered %d operations and %d rows; the oracle lists 50 operations", len(covered), rows)
	}
	if time.Since(start) > 5*time.Second {
		t.Errorf("took %v", time.Since(start))
	}
}

func TestSverifErrorsAndAbsentEventsPureGo(t *testing.T) {
	for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
		_, err := PhaseAngle(0.7, bad, 1)
		var e *InvalidInputError
		if !errors.As(err, &e) || e.Name != "sun_distance_km" || e.Reason == "" || !errors.Is(err, ErrInvalidInput) {
			t.Errorf("phase_angle(%v): %v", bad, err)
		}
	}
	ev, err := SunRiseSet(2451727.5, 64, math.Pi/2, 0)
	if err != nil || ev.Rise != nil || ev.Set != nil {
		t.Errorf("polar day: %+v %v", ev, err)
	}
	marker := errors.New("callback failure")
	if _, err := RiseTransitSet(2451727.5, 64, 0.5, 0, func(float64) (BodyState, error) { return BodyState{}, marker }); !errors.Is(err, marker) {
		t.Errorf("callback error lost: %v", err)
	}
	_, err = RiseTransitSet(2451727.5, 64, 0.5, 0, func(float64) (BodyState, error) { return BodyState{RightAscension: math.NaN()}, nil })
	if !errors.Is(err, ErrNoValue) {
		t.Errorf("NaN body state: %v", err)
	}
	if _, err := NewTwilight(2451727.5, 64, 0.5, 0, Twilight(9)); err == nil {
		t.Error("twilight kind 9 accepted")
	}
}
