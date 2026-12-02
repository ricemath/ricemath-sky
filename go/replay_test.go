package sky

import (
	"errors"
	"fmt"
	"math"
	"reflect"
	"strconv"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-sky-rust/go/internal/fixture"
)

type (
	replayCall func(string, []float64) (*float64, error)
	report     struct {
		rows, errorRows, absentRows, xRows int
		worst                              float64
	}
)

func num(s string) float64 { return must(strconv.ParseFloat(s, 64)) }
func opt(s string) *float64 {
	v, ok, err := fixture.Float(s)
	if err != nil {
		panic(err)
	}
	if !ok {
		return nil
	}
	return &v
}

func intArg(v float64) int32 {
	return int32(must(strconv.ParseInt(strconv.FormatFloat(v, 'f', -1, 64), 10, 32)))
}

func uintArg(v float64) uint32 {
	return uint32(must(strconv.ParseUint(strconv.FormatFloat(v, 'f', -1, 64), 10, 32)))
}

func pick(v string, fields map[string]float64) float64 {
	name := v[strings.LastIndex(v, "/")+1:]
	if y, ok := fields[name]; ok {
		return y
	}
	panic("no field " + v)
}

// diff reduces periodic differences to (-pi, pi], as in the Rust replay helper.
func diff(y, o float64, period string) float64 {
	d := y - o
	if period != "tau" {
		return d
	}
	r := math.Mod(d, 2*math.Pi)
	if r < 0 {
		r += 2 * math.Pi
	}
	if r > math.Pi {
		return r - 2*math.Pi
	}
	return r
}
func within(err, bound float64) bool { return err <= bound }
func finish(t interface{ Errorf(string, ...any) }, failures []string) {
	if len(failures) > 0 {
		t.Errorf("failed rows (%d):\n%s", len(failures), strings.Join(failures, "\n"))
	}
}

func args(table *fixture.Table, row []string) []float64 {
	var a []float64
	for i := 1; i <= 7; i++ {
		c := table.Col(fmt.Sprintf("a%d", i))
		if c >= 0 && row[c] != "-" {
			a = append(a, num(row[c]))
		}
	}
	return a
}

func errorMatches(err error, want string) bool {
	var invalid *InvalidInputError
	if strings.HasPrefix(want, "InvalidInput:") {
		return errors.As(err, &invalid) && invalid.Name == strings.TrimPrefix(want, "InvalidInput:")
	}
	return want == "NoValue" && errors.Is(err, ErrNoValue)
}

// checkValue applies O: |y-o|<=tol and X: |y-x|<=tol+|x-o|, without widening bounds.
func checkValue(r *report, y float64, col func(string) string, at string) []string {
	o, tol := num(col("o")), num(col("tol"))
	period := col("period")
	d := math.Abs(diff(y, o, period))
	var failures []string
	if tol > 0 {
		r.worst = math.Max(r.worst, d/tol)
	}
	if !within(d, tol) {
		failures = append(failures, fmt.Sprintf("%s route O: got %g oracle %g error %g bound %g", at, y, o, d, tol))
	}
	if x := opt(col("x")); x != nil {
		r.xRows++
		if !within(math.Abs(diff(y, *x, period)), tol+math.Abs(diff(*x, o, period))) {
			failures = append(failures, at+" route X")
		}
	}
	return failures
}

// replayEvents also accepts nil successful values for rows marked Absent.
// It collects every failure, rejects empty replays and logs all report counts.
func replayEvents(table *fixture.Table, function string, f replayCall) (report, []string) {
	var r report
	var failures []string
	for _, row := range table.Rows {
		col := func(name string) string { return row[table.Col(name)] }
		if col("function") != function {
			continue
		}
		r.rows++
		a := args(table, row)
		v, err := f(col("variant"), a)
		at := fmt.Sprintf("%s variant=%s args=%v", function, col("variant"), a)
		want := col("error")
		switch {
		case want == "Absent":
			r.absentRows++
			if err != nil || v != nil {
				failures = append(failures, at+": expected absent event")
			}
		case want != "-":
			r.errorRows++
			if !errorMatches(err, want) {
				failures = append(failures, fmt.Sprintf("%s: expected %s got %v", at, want, err))
			}
		case err != nil || v == nil:
			failures = append(failures, fmt.Sprintf("%s: expected value got %v", at, err))
		default:
			failures = append(failures, checkValue(&r, *v, col, at)...)
		}
	}
	if r.rows == 0 {
		failures = append(failures, "no rows of "+function)
	}
	return r, failures
}

func replay(t *testing.T, path, function string, f replayCall) report {
	t.Helper()
	table, err := fixture.Read(path)
	if err != nil {
		t.Fatal(err)
	}
	r, failures := replayEvents(table, function, f)
	finish(t, failures)
	t.Logf("%s %s: %+v", path, function, r)
	return r
}

// replayFunction adapts float argument lists and selects snake_case result fields.
// Reflection keeps the fixture adapter independent of the growing public result types.
func replayFunction(f any) replayCall {
	return func(variant string, a []float64) (*float64, error) {
		in := make([]reflect.Value, len(a))
		for i, x := range a {
			in[i] = reflect.ValueOf(x)
		}
		out := reflect.ValueOf(f).Call(in)
		if err, ok := out[1].Interface().(error); ok {
			return nil, err
		}
		value := out[0]
		if value.Kind() == reflect.Struct {
			names := strings.Split(variant[strings.LastIndex(variant, "/")+1:], "_")
			for i, name := range names {
				names[i] = strings.ToUpper(name[:1]) + name[1:]
			}
			value = value.FieldByName(strings.Join(names, ""))
		}
		y := value.Float()
		return &y, nil
	}
}
func replay1[T any](f func(float64) (T, error)) replayCall          { return replayFunction(f) }
func replay2[T any](f func(float64, float64) (T, error)) replayCall { return replayFunction(f) }
func replay3[T any](f func(float64, float64, float64) (T, error)) replayCall {
	return replayFunction(f)
}

func replay4[T any](f func(float64, float64, float64, float64) (T, error)) replayCall {
	return replayFunction(f)
}

type failureCapture struct {
	message string
	calls   int
}

func (c *failureCapture) Errorf(format string, a ...any) {
	c.calls++
	c.message = fmt.Sprintf(format, a...)
}

func TestReplayGuard(t *testing.T) {
	table, err := fixture.Read("../tests/fixtures/values.tsv")
	if err != nil {
		t.Fatal(err)
	}
	for _, factor := range []float64{1 + 1e-6, 1 + 0x1p-40} {
		r, failures := replayEvents(table, "mean_obliquity", replay1(func(jd float64) (float64, error) { v, err := MeanObliquity(jd); return v * factor, err }))
		capture := &failureCapture{}
		finish(capture, failures)
		if r.rows != rowCounts(table)["mean_obliquity"] || len(failures) != 28 || capture.calls != 1 || !strings.HasPrefix(capture.message, "failed rows") {
			t.Fatalf("mutation not detected: %+v %s", r, capture.message)
		}
	}
	_, failures := replayEvents(table, "missing", nil)
	if len(failures) != 1 {
		t.Fatal("missing function accepted")
	}
	if intArg(-4713) != -4713 || uintArg(12) != 12 || pick("civil/rise", map[string]float64{"rise": 2}) != 2 || opt("-") != nil || !math.IsNaN(num("nan")) || !within(0, 0) || within(math.NaN(), 1) || diff(.1, 2*math.Pi-.1, "tau") <= 0 {
		t.Fatal("helper semantics")
	}
	for _, c := range []struct {
		want  string
		value *float64
		err   error
		pass  bool
	}{
		{"Absent", nil, nil, true},
		{"Absent", opt("0"), nil, false},
		{"NoValue", nil, &NoValueError{"test"}, true},
		{"InvalidInput:x", nil, &InvalidInputError{"x", "test"}, true},
		{"InvalidInput:x", nil, &InvalidInputError{"y", "test"}, false},
		{"-", opt("0"), nil, true},
		{"-", opt("nan"), nil, false},
		{"-", opt("1"), nil, false},
	} {
		table := &fixture.Table{Columns: strings.Fields("function variant error o tol period x"), Rows: [][]string{{"guard", "-", c.want, "0", "0", "-", "0"}}}
		_, failures := replayEvents(table, "guard", func(string, []float64) (*float64, error) { return c.value, c.err })
		if (len(failures) == 0) != c.pass {
			t.Errorf("guard %+v: %v", c, failures)
		}
	}
}

func rowCounts(table *fixture.Table) map[string]int {
	counts := make(map[string]int)
	for _, row := range table.Rows {
		counts[row[table.Col("function")]]++
	}
	return counts
}

func must[T any](v T, err error) T {
	if err != nil {
		panic(err)
	}
	return v
}
