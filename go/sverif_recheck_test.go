package sky

import (
	"errors"
	"go/ast"
	"go/parser"
	"go/token"
	"math"
	"path/filepath"
	"reflect"
	"regexp"
	"runtime"
	"strings"
	"testing"
	"time"
)

// SVERIF F2 (D5.4, D5.13-D5.17): fresh route-O replay of the generated tuples through the pure Go surface.
// Oracle: tools/sverif/fresh_points.py (mpmath); no crate call. Reuses num, diff and must of replay_test.go.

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
	"local_solar_eclipse":  NewLocalSolarEclipse,
	"next_solar_longitude": NextSolarLongitude, "nutation": NewNutation, "parallactic_angle": ParallacticAngle, "phase_angle": PhaseAngle,
	"precess_equatorial": PrecessEquatorial, "refraction_from_apparent": RefractionFromApparent, "refraction_from_true": RefractionFromTrue,
	"rise_transit_set": RiseTransitSet, "sun_horizontal": SunHorizontal, "sun_hour_angle": SunHourAngle, "sun_position": NewSunPosition,
	"sun_rise_set": SunRiseSet, "topocentric_equatorial": TopocentricEquatorial, "tt_from_ut1": TtFromUt1, "twilight": NewTwilight,
	"unix_from_jd": UnixFromJd, "ut1_from_tt": Ut1FromTt,
}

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
		failure, ok := err.Interface().(error)
		if !ok {
			panic(name + ": last result is not an error")
		}
		panic(name + ": " + failure.Error())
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
	data := repoFile(t, "tests/sverif/generated/fresh_points.tsv")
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
	if time.Since(start) > 15*time.Second {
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
	_, err = RiseTransitSet(2451727.5, 64, 0.5, 0, func(float64) (BodyState, error) { return BodyState{}, marker })
	if !errors.Is(err, marker) {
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

// svRust reads every public Rust function (argument names and Result value type) and struct field list.
func svRust(t *testing.T) (functions map[string][2]string, structs map[string]string) {
	t.Helper()
	repoFile(t, "src/lib.rs") // skips or fails here when the repository is not present
	files, err := filepath.Glob("../src/*.rs")
	if err != nil || len(files) == 0 {
		t.Fatalf("no Rust sources: %v", err)
	}
	fn := regexp.MustCompile(`(?ms)^pub (?:const )?fn (\w+)(?:<[^(]*>)?\((.*?)\)\s*->\s*Result<(.*?), Error>`)
	// Closing brace is at the start of a line. A caret there is a redundant anchor for badRegexp.
	st := regexp.MustCompile(`(?ms)^pub struct (\w+) \{(.*?\n)\}`)
	arg := regexp.MustCompile(`(?:^|,)\s*(\w+)\s*:`)
	field := regexp.MustCompile(`(?m)^\s*pub (\w+):`)
	functions, structs = map[string][2]string{}, map[string]string{}
	names := func(re *regexp.Regexp, text string) string {
		matches := re.FindAllStringSubmatch(text, -1)
		out := make([]string, 0, len(matches))
		for _, m := range matches {
			out = append(out, strings.ReplaceAll(m[1], "_", ""))
		}
		return strings.ToLower(strings.Join(out, " "))
	}
	for _, file := range files {
		text := string(repoFile(t, "src/"+filepath.Base(file)))
		for _, m := range fn.FindAllStringSubmatch(text, -1) {
			functions[m[1]] = [2]string{names(arg, m[2]), m[3]}
		}
		for _, m := range st.FindAllStringSubmatch(text, -1) {
			structs[m[1]] = names(field, m[2])
		}
	}
	return functions, structs
}

// svParameters returns the declared parameter names of each exported function of this package.
func svParameters(t *testing.T) map[string]string {
	t.Helper()
	files, err := filepath.Glob("*.go")
	if err != nil {
		t.Fatal(err)
	}
	out := map[string]string{}
	for _, file := range files {
		if strings.HasSuffix(file, "_test.go") {
			continue
		}
		tree, err := parser.ParseFile(token.NewFileSet(), file, nil, 0)
		if err != nil {
			t.Fatal(err)
		}
		for _, decl := range tree.Decls {
			if f, ok := decl.(*ast.FuncDecl); ok && f.Recv == nil && f.Name.IsExported() {
				var names []string
				for _, group := range f.Type.Params.List {
					for _, n := range group.Names {
						names = append(names, n.Name)
					}
				}
				out[f.Name.Name] = strings.ToLower(strings.Join(names, " "))
			}
		}
	}
	return out
}

// svDropRustOnly removes a Rust function that has no Go binding yet, and fails when stale.
func svDropRustOnly[V any](t *testing.T, rust map[string]V, name string) {
	t.Helper()
	if _, ok := rust[name]; !ok || svFunctions[name] != nil {
		t.Errorf("%s: stale Rust-only name", name)
	}
	delete(rust, name)
}

// svResultShape unwraps Rust Option<T> as a Go pointer and lists the result type names.
func svResultShape(fn reflect.Value, result string) (name string, parts []string, fieldType reflect.Type, ok bool) {
	ok = true
	name = result
	optional := false
	if body, cut := strings.CutPrefix(result, "Option<"); cut && strings.HasSuffix(body, ">") {
		name = strings.TrimSuffix(body, ">")
		optional = true
	}
	for i := range fn.Type().NumOut() - 1 {
		typ := fn.Type().Out(i)
		if optional {
			if typ.Kind() != reflect.Pointer {
				return name, nil, nil, false
			}
			typ = typ.Elem()
		}
		if i == 0 {
			fieldType = typ
		}
		parts = append(parts, typ.Name())
	}
	return name, parts, fieldType, ok
}

// svCheckResult compares one Rust result type with the Go result and its struct fields.
func svCheckResult(t *testing.T, name, result, shape string, parts []string, fieldType reflect.Type, structs map[string]string) {
	t.Helper()
	switch result {
	case "f64":
		if shape != "float64" {
			t.Errorf("%s: result %s", name, shape)
		}
	case "u32":
		if shape != "uint32" {
			t.Errorf("%s: result %s", name, shape)
		}
	case "(u32, u32)", "(f64, f64)":
		if len(parts) != 2 || parts[0] != parts[1] {
			t.Errorf("%s: result %s", name, shape)
		}
	default:
		if shape != result {
			t.Errorf("%s: result %s want %s", name, shape, result)
			return
		}
		var fields []string
		for i := range fieldType.NumField() {
			fields = append(fields, strings.ToLower(fieldType.Field(i).Name))
		}
		if got := strings.Join(fields, " "); got != structs[result] {
			t.Errorf("%s: fields %q want %q", name, got, structs[result])
		}
	}
}

// Units are part of the names (Km, M, Hpa, C, jdTt, jdUt1): equal names are equal units.
func TestSverifDeclaredSignaturesPureGo(t *testing.T) {
	start := time.Now()
	rust, structs := svRust(t)
	params := svParameters(t)
	// Rust only until the Go task binds them (docs/expansion/x03-planetary-transits-planet-ap.md,
	// x06-local-circumstances-of-solar.md).
	// constellation_at and constellation_at_b1875 are bound (constellations.go, constellations_test.go) but have no oracle
	// tuples, so they stay out of svFunctions.
	for _, name := range []string{"next_apsis_kepler", "next_apsis_search", "planet_transit_search", "constellation_at", "constellation_at_b1875", "sun_times"} {
		svDropRustOnly(t, rust, name)
	}
	if len(rust) != 51 || len(svFunctions) != 51 {
		t.Fatalf("%d Rust and %d Go operations", len(rust), len(svFunctions))
	}
	for name, want := range rust {
		fn := reflect.ValueOf(svFunctions[name])
		if fn.Kind() != reflect.Func {
			t.Errorf("%s: not declared", name)
			continue
		}
		full := runtime.FuncForPC(fn.Pointer()).Name()
		if got := params[full[strings.LastIndex(full, ".")+1:]]; got != want[0] {
			t.Errorf("%s: arguments %q want %q", name, got, want[0])
		}
		result, parts, fieldType, ok := svResultShape(fn, want[1])
		if !ok {
			t.Errorf("%s: Option result is not a pointer", name)
			continue
		}
		svCheckResult(t, name, result, strings.Join(parts, ", "), parts, fieldType, structs)
	}
	if time.Since(start) > 5*time.Second {
		t.Errorf("took %v", time.Since(start))
	}
}

// Given equal distances, the isosceles triangle identity must hold near conjunction.
func TestSverifPhaseAngleNearEqualDistances(t *testing.T) {
	for _, distance := range []float64{1e-300, 384127, math.MaxFloat64} {
		for _, elongation := range []float64{1e-10, 1e-8, 1e-6, 1e-4, 0.01} {
			got, err := PhaseAngle(elongation, distance, distance)
			want := (math.Pi - elongation) / 2
			if err != nil || math.Abs(got-want) > 1e-14 {
				t.Fatalf("elongation=%g distance=%g got=%g want=%g err=%v", elongation, distance, got, want, err)
			}
		}
	}
}

// Given independent triangle references, every near-equal distance case must meet C9.
func TestSverifConjunctionOraclePureGo(t *testing.T) {
	data := repoFile(t, "tests/sverif/generated/conjunction.tsv")
	rows := 0
	for _, line := range strings.Split(string(data), "\n") {
		c := strings.Split(line, "\t")
		if len(c) != 5 || strings.HasPrefix(line, "#") || c[0] == "elongation" {
			continue
		}
		got, err := PhaseAngle(num(c[0]), num(c[1]), num(c[2]))
		if err != nil || math.IsNaN(got) || math.Abs(got-num(c[3])) > num(c[4]) {
			t.Fatalf("%s: got %g err %v", line, got, err)
		}
		rows++
	}
	if rows != 77 {
		t.Fatalf("checked %d rows, want 77", rows)
	}
}
