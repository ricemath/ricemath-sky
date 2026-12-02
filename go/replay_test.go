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
	if s == "-" {
		return nil
	}
	v := num(s)
	return &v
}

func intArg(v float64) int32 {
	n, err := strconv.ParseInt(strconv.FormatFloat(v, 'f', -1, 64), 10, 32)
	if err != nil {
		panic(err)
	}
	return int32(n)
}

func uintArg(v float64) uint32 {
	n, err := strconv.ParseUint(strconv.FormatFloat(v, 'f', -1, 64), 10, 32)
	if err != nil {
		panic(err)
	}
	return uint32(n)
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

// replayEvents applies O: |y-o|<=tol and X: |y-x|<=tol+|x-o|, without widening bounds.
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
		check := func(ok bool, route string) {
			if !ok {
				failures = append(failures, fmt.Sprintf("%s %s: got %v, error %v", at, route, v, err))
			}
		}
		switch want := col("error"); {
		case want == "Absent":
			r.absentRows++
			check(err == nil && v == nil, "Absent")
		case want != "-":
			r.errorRows++
			check(errorMatches(err, want), want)
		case err != nil || v == nil:
			check(false, "expected value")
		default:
			o, tol, period := num(col("o")), num(col("tol")), col("period")
			d := math.Abs(diff(*v, o, period))
			if tol > 0 {
				r.worst = math.Max(r.worst, d/tol)
			}
			check(within(d, tol), "route O")
			if x := opt(col("x")); x != nil {
				r.xRows++
				check(within(math.Abs(diff(*v, *x, period)), tol+math.Abs(diff(*x, o, period))), "route X")
			}
		}
	}
	if r.rows == 0 {
		failures = append(failures, "no rows of "+function)
	}
	return r, failures
}

func replay(t *testing.T, path, function string, f replayCall) report {
	t.Helper()
	table := must(fixture.Read(path))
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

type failureCapture func(string, ...any)

func (f failureCapture) Errorf(format string, a ...any) { f(format, a...) }
func TestReplayGuard(t *testing.T) {
	table := must(fixture.Read("../tests/fixtures/values.tsv"))
	for _, factor := range []float64{1 + 1e-6, 1 + 0x1p-40} {
		r, failures := replayEvents(table, "mean_obliquity", replay1(func(jd float64) (float64, error) { v, err := MeanObliquity(jd); return v * factor, err }))
		calls := 0
		finish(failureCapture(func(format string, _ ...any) {
			calls++
			if !strings.HasPrefix(format, "failed rows") {
				t.Error(format)
			}
		}), failures)
		if r.rows != rowCounts(table)["mean_obliquity"] || len(failures) != 28 || calls != 1 {
			t.Fatalf("mutation not detected: %+v %v", r, failures)
		}
	}
	_, failures := replayEvents(table, "missing", nil)
	if len(failures) != 1 {
		t.Fatal("missing function accepted")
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
