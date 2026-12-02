package sky

import (
	"errors"
	"fmt"
	"math"
	"reflect"
	"strconv"
	"strings"

	"github.com/ricemath/ricemath-sky-rust/go/internal/fixture"
)

type (
	replayCall func(string, []float64) (*float64, error)
	report     struct {
		rows, errorRows, absentRows, xRows int
		worst                              float64
	}
)

func argInt[T ~int32 | ~uint32](v float64) T {
	n := T(v)
	return must(n, inputCheck("integer", float64(n) == v, "must be whole and in range"))
}
func intArg(v float64) int32   { return argInt[int32](v) }
func uintArg(v float64) uint32 { return argInt[uint32](v) }
func num(s string) float64     { return must(strconv.ParseFloat(s, 64)) }
func opt(s string) *float64 {
	if s == "-" {
		return nil
	}
	v := num(s)
	return &v
}

func diff(y, o float64, period string) float64 {
	d := y - o
	if period == "tau" {
		d = math.Mod(d, 2*math.Pi)
		if d < 0 {
			d += 2 * math.Pi
		}
		if d > math.Pi {
			d -= 2 * math.Pi
		}
	}
	return d
}
func within(err, bound float64) bool { return err <= bound }
func finish(t interface{ Errorf(string, ...any) }, failures []string) {
	if len(failures) > 0 {
		t.Errorf("failed rows (%d):\n%s", len(failures), strings.Join(failures, "\n"))
	}
}

func args(table *fixture.Table, row []string) []float64 {
	var a []float64
	for _, c := range strings.Fields("a1 a2 a3 a4 a5 a6 a7") {
		if i := table.Col(c); i >= 0 && row[i] != "-" {
			a = append(a, num(row[i]))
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

func replay(table *fixture.Table, function string, f replayCall) (report, []string) {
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

func replayFunction[F any](f F) replayCall {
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
			name := strings.ReplaceAll(variant[strings.LastIndex(variant, "/")+1:], "_", "")
			value = value.FieldByNameFunc(func(field string) bool { return strings.EqualFold(field, name) })
		}
		y := value.Float()
		return &y, nil
	}
}

func must[T any](v T, err error) T {
	if err != nil {
		panic(err)
	}
	return v
}
