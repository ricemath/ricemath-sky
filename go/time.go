package sky

import "math"

// CalendarDate is a proleptic Gregorian date with astronomical Year (-9999..9999),
// Month (1..12), and fractional Day (1.5 means noon). NewCalendarDate validates JD.
type CalendarDate struct {
	Year  int32
	Month uint32
	Day   float64
}

func daysInMonth(year, month int32) int32 {
	switch month {
	case 2:
		if year%4 == 0 && (year%100 != 0 || year%400 == 0) {
			return 29
		}
		return 28
	case 4, 6, 9, 11:
		return 30
	default:
		return 31
	}
}

func floorDiv(a, b int32) int32 {
	q := a / b
	if a%b < 0 {
		q--
	}
	return q
}

func dayNumber(year, month, day int32) int32 {
	a := floorDiv(14-month, 12)
	y := year + 4800 - a
	m := month + 12*a - 3
	return day + floorDiv(153*m+2, 5) + 365*y + floorDiv(y, 4) - floorDiv(y, 100) + floorDiv(y, 400) - 32045
}

func floorToInt(x float64) int32 { return int32(math.Floor(x)) }

// JulianDay returns JDN(year, month, floor(day))-0.5+fraction(day), in days.
// InvalidInputError checks year (-9999..9999), month (1..12), then finite day
// in [1, daysInMonth+1). The input time scale is preserved.
func JulianDay(year int32, month uint32, day float64) (float64, error) {
	if e := inputCheck("year", year >= -9999 && year <= 9999, "must be in -9999 ..= 9999"); e != nil {
		return 0, e
	}
	if month < 1 || month > 12 {
		return 0, &InvalidInputError{"month", "must be in 1 ..= 12"}
	}
	last := float64(daysInMonth(year, int32(month)))
	if e := inputCheck("day", day >= 1 && day < last+1, "must be finite, at least 1 and below the days of the month plus 1"); e != nil {
		return 0, e
	}
	whole := floorToInt(day)
	fraction := day - float64(whole)
	return float64(dayNumber(year, int32(month), whole)) - 0.5 + fraction, nil
}

// NewCalendarDate inverts the Gregorian Julian day number using floor division.
// JD and fractional Day are in days. InvalidInputError names jd for nonfinite JD
// or JD outside [JDCalendarMin, JDCalendarEnd).
func NewCalendarDate(jd float64) (CalendarDate, error) {
	if e := inputCheck("jd", jd >= JDCalendarMin && jd < JDCalendarEnd, "must be finite and in the years -9999 ..= 9999"); e != nil {
		return CalendarDate{}, e
	}
	shifted := jd + 0.5
	z := floorToInt(shifted)
	fraction := shifted - float64(z)
	a := z + 32044
	b := floorDiv(4*a+3, 146097)
	c := a - floorDiv(146097*b, 4)
	d := floorDiv(4*c+3, 1461)
	e := c - floorDiv(1461*d, 4)
	m := floorDiv(5*e+2, 153)
	day := e - floorDiv(153*m+2, 5) + 1
	month := m + 3 - 12*floorDiv(m, 10)
	year := 100*b + d - 4800 + floorDiv(m, 10)
	return CalendarDate{year, uint32(month & 0x7fffffff), float64(day) + fraction}, nil
}

// DeltaT estimates TT-UT1 in seconds using Horner polynomials (1900..2050),
// a blend to 2150, and -20+32*((year-1820)/100)^2 elsewhere.
// InvalidInputError names year for nonfinite input or years outside [-9999,9999].
func DeltaT(year float64) (float64, error) {
	if e := inputCheck("year", year >= -9999 && year <= 9999, "must be finite and in [-9999, 9999]"); e != nil {
		return 0, e
	}
	segments := []struct {
		first, end, origin float64
		coefficients       []float64
	}{
		{1900, 1920, 1900, []float64{-2.79, 1.494119, -0.0598939, 0.0061966, -0.000197}},
		{1920, 1941, 1920, []float64{21.20, 0.84493, -0.076100, 0.0020936}},
		{1941, 1961, 1950, []float64{29.07, 0.407, -1.0 / 233.0, 1.0 / 2547.0}},
		{1961, 1986, 1975, []float64{45.45, 1.067, -1.0 / 260.0, -1.0 / 718.0}},
		{1986, 2005, 2000, []float64{63.86, 0.3345, -0.060374, 0.0017275, 0.000651814, 0.00002373599}},
		{2005, 2050, 2000, []float64{62.92, 0.32217, 0.005589}},
	}
	for _, s := range segments {
		if year >= s.first && year < s.end {
			t := year - s.origin
			acc := 0.0
			for i := len(s.coefficients) - 1; i >= 0; i-- {
				acc = float64(acc*t) + s.coefficients[i]
			}
			return acc, nil
		}
	}
	u := (year - 1820) / 100
	parabola := float64(32*u*u) - 20
	if year >= 2050 && year < 2150 {
		return parabola + float64(0.5628*(year-2150)), nil
	}
	return parabola, nil
}

// TtFromUt1 returns jdUt1+deltaT/86400, a TT Julian day.
// InvalidInputError checks finite jd_ut1, then finite delta_t (seconds, |delta_t|<=1e6).
func TtFromUt1(jdUt1, deltaT float64) (float64, error) {
	if e := firstError(checkFinite("jd_ut1", jdUt1), checkDeltaT("delta_t", deltaT)); e != nil {
		return 0, e
	}
	return jdUt1 + deltaT/SecondsPerDay, nil
}

// Ut1FromTt returns jdTt-deltaT/86400, a UT1 Julian day.
// InvalidInputError checks finite jd_tt, then finite delta_t (seconds, |delta_t|<=1e6).
func Ut1FromTt(jdTt, deltaT float64) (float64, error) {
	if e := firstError(checkFinite("jd_tt", jdTt), checkDeltaT("delta_t", deltaT)); e != nil {
		return 0, e
	}
	return jdTt - deltaT/SecondsPerDay, nil
}

// DayOfWeek returns floor(jd+1.5) modulo 7: Sunday=0 through Saturday=6.
// InvalidInputError names jd for nonfinite days or JD outside the calendar range.
func DayOfWeek(jd float64) (uint32, error) {
	if _, e := NewCalendarDate(jd); e != nil {
		return 0, e
	}
	n := floorToInt(jd+1.5) % 7
	if n < 0 {
		n += 7
	}
	return uint32(n & 0x7fffffff), nil
}

// DayOfYear sums preceding Gregorian month lengths and day, returning 1..366.
// InvalidInputError checks year, month, day in order, as for JulianDay (integer days).
func DayOfYear(year int32, month, day uint32) (uint32, error) {
	if _, e := JulianDay(year, month, float64(day)); e != nil {
		return 0, e
	}
	total := day
	for m := uint32(1); m < month; m++ {
		total += uint32(daysInMonth(year, int32(m&15)) & 0x7fffffff)
	}
	return total, nil
}

// GregorianEaster returns month and day of Easter Sunday by integer Gregorian
// computus. InvalidInputError names year outside 1583..9999; outputs are calendar units.
func GregorianEaster(year int32) (uint32, uint32, error) {
	if e := inputCheck("year", year >= 1583 && year <= 9999, "must be in 1583 ..= 9999"); e != nil {
		return 0, 0, e
	}
	a := year % 19
	b := year / 100
	c := year % 100
	h := (19*a + b - b/4 - (b-(b+8)/25+1)/3 + 15) % 30
	l := (32 + 2*(b%4) + 2*(c/4) - h - c%4) % 7
	m := (a + 11*h + 22*l) / 451
	n := h + l - 7*m + 114
	return uint32(n / 31), uint32(n%31 + 1), nil
}

// JdFromUnix returns 2440587.5+seconds/86400, excluding leap seconds.
// InvalidInputError names seconds for nonfinite input or seconds outside the
// calendar years -9999..9999 (upper endpoint excluded).
func JdFromUnix(seconds float64) (float64, error) {
	start := (JDCalendarMin - 2440587.5) * SecondsPerDay
	end := (JDCalendarEnd - 2440587.5) * SecondsPerDay
	if e := inputCheck("seconds", seconds >= start && seconds < end, "must be finite and in the years -9999 ..= 9999"); e != nil {
		return 0, e
	}
	return 2440587.5 + seconds/SecondsPerDay, nil
}

// UnixFromJd returns (jd-2440587.5)*86400, Unix seconds excluding leap seconds.
// InvalidInputError names jd for nonfinite input or JD outside the calendar range.
func UnixFromJd(jd float64) (float64, error) {
	if _, e := NewCalendarDate(jd); e != nil {
		return 0, e
	}
	return (jd - 2440587.5) * SecondsPerDay, nil
}
