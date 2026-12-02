package sky

import (
	"errors"
	"fmt"
	"go/constant"
	"go/token"
	"go/types"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"regexp"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-sky-rust/go/internal/fixture"
)

func TestVersionAndModule(t *testing.T) {
	data, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	match := regexp.MustCompile(`(?m)^version = "([^"]+)"$`).FindSubmatch(data)
	if len(match) != 2 || string(match[1]) != Version {
		t.Fatal("version differs from Cargo.toml")
	}
	data, err = os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(data) != "module github.com/ricemath/ricemath-sky-rust/go\n\ngo 1.24\n" {
		t.Fatal("unexpected module declaration")
	}
	if _, err = os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatal("go.sum must not exist", err)
	}
}

func TestConstantsMatchTheRust(t *testing.T) {
	values := map[string]float64{
		"J2000": J2000, "DAYS_PER_JULIAN_CENTURY": DaysPerJulianCentury,
		"SECONDS_PER_DAY": SecondsPerDay, "JD_SPAN": JDSpan,
		"JD_CALENDAR_MIN": JDCalendarMin, "JD_CALENDAR_END": JDCalendarEnd,
		"EARTH_EQUATORIAL_RADIUS_KM": EarthEquatorialRadiusKm, "EARTH_FLATTENING": EarthFlattening,
		"ASTRONOMICAL_UNIT_KM": AstronomicalUnitKm, "SUN_RISE_SET_ALTITUDE": SunRiseSetAltitude,
	}
	data, err := os.ReadFile("../src/constants.rs")
	if err != nil {
		t.Fatal(err)
	}
	matches := regexp.MustCompile(`pub const (\w+): f64 = ([^;]+);`).FindAllSubmatch(data, -1)
	if len(matches) != 10 || len(values) != 10 {
		t.Fatal("expected ten constants")
	}
	number := regexp.MustCompile(`[0-9]+(?:\.[0-9]+)?`)
	for _, match := range matches {
		name := string(match[1])
		expr := strings.ReplaceAll(string(match[2]), "_", "")
		expr = strings.ReplaceAll(expr, "core::f64::consts::PI", strconv.FormatFloat(math.Pi, 'g', -1, 64))
		// Typed operands reproduce Rust's rounding at every arithmetic operation.
		expr = number.ReplaceAllString(expr, "float64($0)")
		result, err := types.Eval(token.NewFileSet(), nil, token.NoPos, expr)
		if err != nil {
			t.Fatal(err)
		}
		want, _ := constant.Float64Val(result.Value)
		got, ok := values[name]
		if !ok || math.Float64bits(got) != math.Float64bits(want) {
			t.Errorf("%s: got %.17g, want %.17g", name, got, want)
		}
	}
}

func TestErrors(t *testing.T) {
	input := &InvalidInputError{Name: "jd_tt", Reason: "must be finite"}
	noValue := &NoValueError{Reason: "non-finite position"}
	noConvergence := &NoConvergenceError{Reason: "iteration limit"}
	sentinels := []error{ErrInvalidInput, ErrNoValue, ErrNoConvergence}
	for i, tc := range []struct {
		err  error
		text string
	}{
		{input, "invalid input jd_tt: must be finite"},
		{noValue, "no value: non-finite position"},
		{noConvergence, "no convergence: iteration limit"},
	} {
		if tc.err.Error() != tc.text {
			t.Errorf("unexpected text: %s", tc.err)
		}
		wrapped := fmt.Errorf("context: %w", tc.err)
		for j, target := range sentinels {
			if errors.Is(wrapped, target) != (i == j) {
				t.Errorf("sentinel mismatch %d/%d", i, j)
			}
		}
		var a *InvalidInputError
		var b *NoValueError
		var c *NoConvergenceError
		if errors.As(wrapped, &a) != (i == 0) || errors.As(wrapped, &b) != (i == 1) || errors.As(wrapped, &c) != (i == 2) {
			t.Fatal("errors.As mismatch")
		}
		if i == 0 && *a != *input || i == 1 && *b != *noValue || i == 2 && *c != *noConvergence {
			t.Fatal("lost error fields")
		}
	}
}

func TestFixtureReader(t *testing.T) {
	table, err := fixture.Read("../tests/fixtures/values.tsv")
	if err != nil {
		t.Fatal(err)
	}
	columns := strings.Split("function variant a1 a2 a3 a4 a5 a6 a7 error o o_dec tol period x", " ")
	if len(table.Rows) != 3484 || !reflect.DeepEqual(table.Columns, columns) {
		t.Fatal("unexpected fixture shape")
	}
	for i, name := range columns {
		if table.Col(name) != i {
			t.Fatalf("column %s", name)
		}
	}
	if table.Col("absent") != -1 {
		t.Fatal("missing column found")
	}
	for _, content := range []string{"a\tb\n1\n", "a\tb\n1\t2\t3\n"} {
		path := filepath.Join(t.TempDir(), "bad.tsv")
		if err := os.WriteFile(path, []byte(content), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatal("accepted incorrect field count")
		}
	}
	if _, err := fixture.Read(filepath.Join(t.TempDir(), "missing")); err == nil {
		t.Fatal("accepted missing file")
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, field := range []string{"-", "nan", "inf", "-inf", "1.25", "bad"} {
		v, ok, err := fixture.Float(field)
		if ok != (field != "-") || (err != nil) != (field == "bad") {
			t.Fatalf("Float(%q): %v %v", field, ok, err)
		}
		if field == "nan" && !math.IsNaN(v) || field == "inf" && !math.IsInf(v, 1) || field == "-inf" && !math.IsInf(v, -1) || field == "1.25" && v != 1.25 {
			t.Fatalf("Float(%q) = %v", field, v)
		}
	}
	values, err := fixture.Floats("1.25,-2", ",")
	if err != nil || !reflect.DeepEqual(values, []float64{1.25, -2}) {
		t.Fatal("list parse", values, err)
	}
	values, err = fixture.Floats("-", ",")
	if err != nil || len(values) != 0 {
		t.Fatal("missing list", values, err)
	}
	for _, field := range []string{"1,bad", "1,-"} {
		if _, err := fixture.Floats(field, ","); err == nil {
			t.Fatal("accepted invalid list", field)
		}
	}
}
