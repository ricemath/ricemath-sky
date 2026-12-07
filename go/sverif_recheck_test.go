package sky

import (
	"errors"
	"math"
	"os"
	"reflect"
	"strings"
	"testing"
	"time"
)

// SVERIF F2 (D5.4, D5.13-D5.17): fresh route-O replay of the generated tuples through the pure Go surface.
// The oracle file comes from tools/sverif/fresh_points.py (mpmath); nothing here calls the crate.
// The replay reuses num, diff and must of replay_test.go.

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

// svRun calls one operation and returns the field that the variant names; ok is false for an absent time.
func svRun(name, variant string, a []float64) (float64, bool) {
	fn := reflect.ValueOf(svFunctions[name])
	in := make([]reflect.Value, fn.Type().NumIn())
	kind, _, _ := strings.Cut(variant, "/")
	a = append(a, float64(map[string]int{"nautical": 1, "astronomical": 2}[kind]))
	for i := range in {
		if typ := fn.Type().In(i); typ.Kind() == reflect.Func {
			state := BodyState{a[4], a[5], a[6]}
			in[i] = reflect.ValueOf(func(float64) (BodyState, error) { return state, nil })
		} else {
			in[i] = reflect.ValueOf(a[i]).Convert(typ)
		}
	}
	out := fn.Call(in)
	if err := out[len(out)-1]; !err.IsNil() {
		panic(name + ": " + err.Interface().(error).Error())
	}
	field := strings.ReplaceAll(variant[strings.LastIndex(variant, "/")+1:], "_", "")
	value := out[0]
	if len(out) == 3 { // two results: (month, day) or (umbra, penumbra)
		value = out[map[string]int{"day": 1, "penumbra": 1}[field]]
	}
	if value.Kind() == reflect.Struct {
		value = value.FieldByNameFunc(func(f string) bool { return strings.EqualFold(f, field) })
	}
	if value.Kind() == reflect.Pointer {
		if value.IsNil() {
			return 0, false
		}
		value = value.Elem()
	}
	if value.Kind() == reflect.Bool {
		return map[bool]float64{true: 1}[value.Bool()], true
	}
	return value.Convert(reflect.TypeFor[float64]()).Float(), true
}

func TestSverifFreshOracleFieldsPureGo(t *testing.T) {
	start := time.Now()
	data := must(os.ReadFile("../tests/sverif/generated/fresh_points.tsv"))
	covered := map[string]bool{}
	rows := 0
	for _, line := range strings.Split(string(data), "\n") {
		c := strings.Split(line, "\t")
		if len(c) < 14 || strings.HasPrefix(line, "#") || c[0] == "function" || c[0] == "phase_angle_extreme" {
			continue
		}
		var a []float64
		for _, x := range c[2:9] {
			if x != "-" {
				a = append(a, num(x))
			}
		}
		got, ok := svRun(c[0], c[1], a)
		if !ok || math.IsNaN(got) || math.Abs(diff(got, num(c[10]), c[13])) > num(c[12]) {
			t.Errorf("%s/%s: got %v (present %v) want %s bound %s", c[0], c[1], got, ok, c[10], c[12])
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
