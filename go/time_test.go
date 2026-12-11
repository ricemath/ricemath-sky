package sky

import (
	"math"
	"testing"

	"github.com/ricemath/ricemath-sky-rust/go/internal/fixture"
)

func checkPort(t *testing.T, ok bool, context ...any) {
	t.Helper()
	if !ok {
		t.Fatal(context...)
	}
}

// Given generated time rows, when replayed, then values and named errors match O and X.
func TestCalendarDateReplayTime(t *testing.T) {
	table := must(fixture.Read("../tests/fixtures/values.tsv"))
	calls := map[string]replayCall{
		"julian_day": func(_ string, a []float64) (*float64, error) {
			v, e := JulianDay(intArg(a[0]), uintArg(a[1]), a[2])
			return &v, e
		},
		"calendar_date": func(v string, a []float64) (*float64, error) {
			c, e := NewCalendarDate(a[0])
			n := map[string]float64{"year": float64(c.Year), "month": float64(c.Month), "day": c.Day}[v]
			return &n, e
		},
		"delta_t": replayFunction(DeltaT), "tt_from_ut1": replayFunction(TtFromUt1), "ut1_from_tt": replayFunction(Ut1FromTt),
	}
	counts := map[string][2]int{"julian_day": {68, 10}, "calendar_date": {303, 12}, "delta_t": {32, 4}, "tt_from_ut1": {10, 4}, "ut1_from_tt": {10, 4}}
	for name, call := range calls {
		r, f := replay(table, name, call)
		finish(t, f)
		t.Logf("%s: %+v", name, r)
		checkPort(t, r.rows == counts[name][0] && r.errorRows == counts[name][1], name, r)
	}
}

func calendarCall(c []string) (value float64, extra uint32, err error) {
	switch c[0] {
	case "day_of_week":
		v, e := DayOfWeek(num(c[1]))
		return float64(v), 0, e
	case "day_of_year":
		v, e := DayOfYear(intArg(num(c[1])), uintArg(num(c[2])), uintArg(num(c[3])))
		return float64(v), 0, e
	case "gregorian_easter":
		m, d, e := GregorianEaster(intArg(num(c[1])))
		return float64(m), d, e
	default:
		v, e := map[string]func(float64) (float64, error){"jd_from_unix": JdFromUnix, "unix_from_jd": UnixFromJd}[c[0]](num(c[1]))
		return v, 0, e
	}
}

// Given calendar references, when all rows run, then both reference routes and errors match.
func TestDayOfWeekDayOfYearGregorianEasterJdFromUnixReplay(t *testing.T) {
	table := must(fixture.Read("../tests/data/calendar.tsv"))
	// This table has a commented header; the reader places its first data row in Columns.
	rows := append([][]string{table.Columns}, table.Rows...)
	errorRows := 0
	for _, c := range rows {
		v, d, e := calendarCall(c)
		if c[4] != "-" {
			errorRows++
			checkPort(t, errorMatches(e, c[4]), c, e)
			continue
		}
		checkPort(t, e == nil, c, e)
		for _, i := range []int{5, 8} {
			checkPort(t, c[i] == "-" || math.Abs(v-num(c[i])) <= num(c[7]), c, v)
		}
		for _, i := range []int{6, 9} {
			checkPort(t, c[i] == "-" || float64(d) == num(c[i]), c, d)
		}
	}
	t.Logf("calendar: rows=%d errorRows=%d", len(rows), errorRows)
	checkPort(t, len(rows) == 186, len(rows))
}
