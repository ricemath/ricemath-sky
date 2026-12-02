package sky

import (
	"math"
	"testing"

	"github.com/ricemath/ricemath-sky-rust/go/internal/fixture"
)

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
		if r.rows != counts[name][0] || r.errorRows != counts[name][1] {
			t.Errorf("counts: %+v", r)
		}
	}
}

func calendarCall(c []string) (float64, uint32, error) {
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
	case "jd_from_unix":
		v, e := JdFromUnix(num(c[1]))
		return v, 0, e
	default:
		v, e := UnixFromJd(num(c[1]))
		return v, 0, e
	}
}

// Given calendar references, when all rows run, then both reference routes and errors match.
func TestDayOfWeekDayOfYearGregorianEasterJdFromUnixReplay(t *testing.T) {
	table := must(fixture.Read("../tests/data/calendar.tsv"))
	// This table has a commented header; the reader places its first data row in Columns.
	rows := append([][]string{table.Columns}, table.Rows...)
	errors := 0
	for _, c := range rows {
		v, d, e := calendarCall(c)
		if c[4] != "-" {
			errors++
			if !errorMatches(e, c[4]) {
				t.Errorf("%v: %v", c, e)
			}
			continue
		}
		if e != nil {
			t.Errorf("%v: %v", c, e)
			continue
		}
		for _, i := range []int{5, 8} {
			if c[i] != "-" && math.Abs(v-num(c[i])) > num(c[7]) {
				t.Errorf("%v: %g", c, v)
			}
		}
		for _, i := range []int{6, 9} {
			if c[i] != "-" && float64(d) != num(c[i]) {
				t.Errorf("%v: day %d", c, d)
			}
		}
	}
	t.Logf("calendar: rows=%d errorRows=%d", len(rows), errors)
	if len(rows) != 186 {
		t.Errorf("rows: %d", len(rows))
	}
}

func TestCalendarDateConsecutiveDaysRoundTrip(t *testing.T) {
	for _, year := range []int32{-4713, -1, 0, 1582, 1900, 2000, 2023, 2024, 9999} {
		last := must(JulianDay(year, 1, 1)) - 1
		for month := uint32(1); month <= 12; month++ {
			for day := uint32(1); day <= 31; day++ {
				jd, e := JulianDay(year, month, float64(day)+0.25)
				if e != nil {
					if day < 28 {
						t.Fatal(e)
					}
					continue
				}
				c := must(NewCalendarDate(jd))
				if math.Abs(jd-0.25-last-1) >= 1e-9 || c.Year != year || c.Month != month || math.Abs(c.Day-(float64(day)+0.25)) >= 1e-9 {
					t.Fatalf("%d-%d-%d: %+v", year, month, day, c)
				}
				last = jd - 0.25
			}
		}
	}
}

func TestDayOfYearCalendarProperties(t *testing.T) {
	for year := int32(-9999); year <= 9999; year++ {
		want := uint32(365)
		if year%4 == 0 && (year%100 != 0 || year%400 == 0) {
			want++
		}
		if must(DayOfYear(year, 12, 31)) != want {
			t.Fatalf("ordinal: %d", year)
		}
		jd := must(JulianDay(year, 1, 1))
		weekday := must(DayOfWeek(jd))
		for offset := uint32(0); offset < 7; offset++ {
			if must(DayOfWeek(jd+float64(offset))) != (weekday+offset)%7 {
				t.Fatalf("weekday: %d", year)
			}
		}
		if year >= 1583 {
			m, d, e := GregorianEaster(year)
			valid := m == 3 && d >= 22 && d <= 31 || m == 4 && d >= 1 && d <= 25
			if e != nil || !valid || must(DayOfWeek(must(JulianDay(year, m, float64(d))))) != 0 {
				t.Fatalf("Easter %d: %d/%d %v", year, m, d, e)
			}
		}
	}
}

func TestCalendarDateLeapYearsAndSomeDates(t *testing.T) {
	for _, year := range []int32{2000, 2024, 1900, 2100, 0} {
		_, e := JulianDay(year, 2, 29.5)
		if (e == nil) != (year != 1900 && year != 2100) {
			t.Errorf("leap %d: %v", year, e)
		}
	}
	for _, c := range []CalendarDate{{1582, 10, 15.25}, {-4713, 11, 24}, {9999, 12, 31.5}, {0, 2, 29}} {
		got := must(NewCalendarDate(must(JulianDay(c.Year, c.Month, c.Day))))
		if got.Year != c.Year || got.Month != c.Month || math.Abs(got.Day-c.Day) > 1e-9 {
			t.Errorf("%+v: %+v", c, got)
		}
	}
}

func TestDeltaTJoinsAndScalesAreInverse(t *testing.T) {
	for _, join := range []float64{1920, 1941, 1961, 1986, 2005, 2050, 2150} {
		if math.Abs(must(DeltaT(join-1e-9))-must(DeltaT(join))) >= 0.06 {
			t.Errorf("join %g", join)
		}
	}
	if math.Abs(must(DeltaT(1900))-must(DeltaT(1900-1e-9))+3.27) >= 1e-6 {
		t.Error("1900 step")
	}
	for _, c := range [][2]float64{{2451545, 63.86}, {2460000.5, 69.2}, {2300000.25, -5}} {
		if math.Abs(must(Ut1FromTt(must(TtFromUt1(c[0], c[1])), c[1]))-c[0]) > 2*0x1p-52*c[0] {
			t.Errorf("inverse: %v", c)
		}
	}
}

func TestCalendarDateFloorAndDayNumbers(t *testing.T) {
	for _, v := range []float64{-0.5, 2, 2451545} {
		if float64(floorToInt(v)) != math.Floor(v) {
			t.Errorf("floor %g", v)
		}
	}
	if dayNumber(2000, 1, 1) != 2451545 || dayNumber(-4713, 11, 24) != 0 {
		t.Error("day numbers")
	}
}

// Given simultaneous invalid arguments, when called, then errors name the first input.
func TestCalendarDateValidationOrderAndLimits(t *testing.T) {
	for _, c := range []struct {
		year  int32
		month uint32
		day   float64
		name  string
	}{
		{-10000, 0, math.NaN(), "year"},
		{2000, 0, math.NaN(), "month"},
		{2000, math.MaxUint32, 1, "month"},
		{1900, 2, 29, "day"},
		{2000, 1, math.Inf(1), "day"},
	} {
		_, e := JulianDay(c.year, c.month, c.day)
		if !errorMatches(e, "InvalidInput:"+c.name) {
			t.Errorf("%+v: %v", c, e)
		}
	}
	for _, jd := range []float64{math.NaN(), math.Inf(1), math.Nextafter(JDCalendarMin, math.Inf(-1)), JDCalendarEnd} {
		_, e := NewCalendarDate(jd)
		if !errorMatches(e, "InvalidInput:jd") {
			t.Errorf("jd %g: %v", jd, e)
		}
	}
	for _, jd := range []float64{JDCalendarMin, math.Nextafter(JDCalendarEnd, math.Inf(-1))} {
		if _, e := NewCalendarDate(jd); e != nil {
			t.Errorf("endpoint %g: %v", jd, e)
		}
	}
	for _, c := range []struct {
		call func(float64, float64) (float64, error)
		name string
	}{{TtFromUt1, "jd_ut1"}, {Ut1FromTt, "jd_tt"}} {
		_, e := c.call(math.NaN(), math.NaN())
		if !errorMatches(e, "InvalidInput:"+c.name) {
			t.Errorf("%s: %v", c.name, e)
		}
		_, e = c.call(0, math.Nextafter(1e6, math.Inf(1)))
		if !errorMatches(e, "InvalidInput:delta_t") {
			t.Errorf("delta_t: %v", e)
		}
	}
}

func TestDeltaTNamedCheck(t *testing.T) {
	if !errorMatches(checkDeltaT("offset", math.NaN()), "InvalidInput:offset") {
		t.Error("delta T check must preserve its input name")
	}
}
