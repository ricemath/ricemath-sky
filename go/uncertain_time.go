package sky

import "math"

var (
	infinite      = math.Inf(1)
	jdIn          = Input{"jd", JDCalendarMin, JDCalendarEnd}
	deltaTIn      = Input{"delta_t", -1e6, 1e6}
	ttFromUt1Spec = linearSpec([]Input{{"jd_ut1", -infinite, infinite}, deltaTIn},
		func(x []float64) (float64, error) { return TtFromUt1(x[0], x[1]) }, []float64{1, 1 / SecondsPerDay})
	ut1FromTtSpec = linearSpec([]Input{{"jd_tt", -infinite, infinite}, deltaTIn},
		func(x []float64) (float64, error) { return Ut1FromTt(x[0], x[1]) }, []float64{1, -(1 / SecondsPerDay)})
	jdFromUnixSpec = linearSpec([]Input{{"seconds", (JDCalendarMin - 2440587.5) * SecondsPerDay, (JDCalendarEnd - 2440587.5) * SecondsPerDay}},
		func(x []float64) (float64, error) { return JdFromUnix(x[0]) }, []float64{1 / SecondsPerDay})
	unixFromJdSpec = linearSpec([]Input{jdIn},
		func(x []float64) (float64, error) { return UnixFromJd(x[0]) }, []float64{SecondsPerDay})
)

// TtFromUt1U is TtFromUt1 with a Measured for each input in plain-call order: jdUt1, deltaT (seconds).
// A bad StdDev or an unavailable output is an error.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func TtFromUt1U(jdUt1, deltaT Measured) (Uncertain, error) {
	return oneU(ttFromUt1Spec, []Measured{jdUt1, deltaT})
}

// TtFromUt1Propagate takes values x, standard deviations u (same order and unit as the plain
// call) and an optional correlation matrix (nil is the identity), and returns the full gradient.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func TtFromUt1Propagate(x, u []float64, corr [][]float64) (Propagated, error) {
	return oneP(ttFromUt1Spec, x, u, corr)
}

// Ut1FromTtU is Ut1FromTt with a Measured for jdTt and deltaT (seconds).
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func Ut1FromTtU(jdTt, deltaT Measured) (Uncertain, error) {
	return oneU(ut1FromTtSpec, []Measured{jdTt, deltaT})
}

// Ut1FromTtPropagate is the slice form of Ut1FromTtU with the full gradient.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func Ut1FromTtPropagate(x, u []float64, corr [][]float64) (Propagated, error) {
	return oneP(ut1FromTtSpec, x, u, corr)
}

// JdFromUnixU is JdFromUnix with a Measured for seconds.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func JdFromUnixU(seconds Measured) (Uncertain, error) {
	return oneU(jdFromUnixSpec, []Measured{seconds})
}

// JdFromUnixPropagate is the slice form of JdFromUnixU with the full gradient.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func JdFromUnixPropagate(x, u []float64, corr [][]float64) (Propagated, error) {
	return oneP(jdFromUnixSpec, x, u, corr)
}

// UnixFromJdU is UnixFromJd with a Measured for jd.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func UnixFromJdU(jd Measured) (Uncertain, error) {
	return oneU(unixFromJdSpec, []Measured{jd})
}

// UnixFromJdPropagate is the slice form of UnixFromJdU with the full gradient.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func UnixFromJdPropagate(x, u []float64, corr [][]float64) (Propagated, error) {
	return oneP(unixFromJdSpec, x, u, corr)
}

func julianDaySpec(year int32, month uint32) callSpec {
	last := 31.0
	if month >= 1 && month <= 12 {
		last = float64(daysInMonth(year, month))
	}
	return linearSpec([]Input{{"day", 1, last + 1}},
		func(x []float64) (float64, error) { return JulianDay(year, month, x[0]) }, []float64{1})
}

// JulianDayU is JulianDay with a Measured day; year and month stay plain.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func JulianDayU(year int32, month uint32, day Measured) (Uncertain, error) {
	return oneU(julianDaySpec(year, month), []Measured{day})
}

// JulianDayPropagate is the slice form of JulianDayU (x and u hold the day) with the gradient.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func JulianDayPropagate(year int32, month uint32, x, u []float64, corr [][]float64) (Propagated, error) {
	return oneP(julianDaySpec(year, month), x, u, corr)
}

var deltaTEdges = [8]float64{1900, 1920, 1941, 1961, 1986, 2005, 2050, 2150}

var deltaTSegments = [6]struct {
	origin float64
	c      []float64
}{
	{1900, []float64{-2.79, 1.494119, -0.0598939, 0.0061966, -0.000197}},
	{1920, []float64{21.20, 0.84493, -0.076100, 0.0020936}},
	{1950, []float64{29.07, 0.407, -1.0 / 233.0, 1.0 / 2547.0}},
	{1975, []float64{45.45, 1.067, -1.0 / 260.0, -1.0 / 718.0}},
	{2000, []float64{63.86, 0.3345, -0.060374, 0.0017275, 0.000651814, 0.00002373599}},
	{2000, []float64{62.92, 0.32217, 0.005589}},
}

// deltaTPiece returns the value and derivative of piece k at y; the piece is extended past its years.
func deltaTPiece(k int, y float64) (value, slope float64) {
	if k >= 1 && k <= len(deltaTSegments) {
		s := deltaTSegments[k-1]
		t := y - s.origin
		v := 0.0
		for i := len(s.c) - 1; i >= 0; i-- {
			v = float64(v*t) + s.c[i]
		}
		d, kk, pw := 0.0, 0.0, 1.0
		for _, a := range s.c[1:] {
			kk++
			d += float64(float64(kk*a) * pw)
			pw *= t
		}
		return v, d
	}
	u := (y - 1820) / 100
	v := float64(32*u*u) - 20
	d := 64 * u / 100
	if k == 7 {
		return v + float64(0.5628*(y-2150)), d + 0.5628
	}
	return v, d
}

var deltaTSpec = callSpec{
	inputs: []Input{{"year", -9999, 9999}},
	plain: func(x []float64) ([]float64, error) {
		v, err := DeltaT(x[0])
		return []float64{v}, err
	},
	grads: func(x, u []float64, w *Warning) ([][]float64, *Warning, *UnavailableError) {
		y, sd := x[0], u[0]
		pieceAt := func(v float64) int {
			n := 0
			for _, e := range deltaTEdges {
				if v >= e {
					n++
				}
			}
			return n
		}
		first, last, own := pieceAt(y-2*sd), pieceAt(y+2*sd), pieceAt(y)
		_, d := deltaTPiece(own, y)
		best, bestK, step := math.Abs(d)*sd, own, 0.0
		for k := first; k <= last; k++ {
			_, dk := deltaTPiece(k, y)
			if g := math.Abs(dk) * sd; g > best {
				best, bestK = g, k
			}
			if k > first {
				edge := y
				if k-1 < len(deltaTEdges) {
					edge = deltaTEdges[k-1]
				}
				a, _ := deltaTPiece(k, edge)
				b, _ := deltaTPiece(k-1, edge)
				step = math.Max(step, math.Abs(a-b))
			}
		}
		grad := d
		if sd > 0 && last > first {
			if step > 0.01*best {
				return [][]float64{{d}}, w, &UnavailableError{"delta_t jumps within 2 standard deviations of year"}
			}
			_, g := deltaTPiece(bestK, y)
			grad = g
			if best > 0 {
				grad = g * (best + step) / best
			}
			if w == nil {
				w = &Warning{NearLimit, "year"}
			}
		}
		return [][]float64{{grad}}, w, nil
	},
}

// DeltaTU is DeltaT with a Measured year. A jump of the formula within 2 standard deviations
// of a piece edge (more than 0.01 u) is an UnavailableError.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func DeltaTU(year Measured) (Uncertain, error) { return oneU(deltaTSpec, []Measured{year}) }

// DeltaTPropagate is the slice form of DeltaTU with the full gradient.
//
// Units are radians, julian days or years as in the plain call; the range of each input is the
// same, and an invalid input is an error.
// Example: call it as the plain call and read the result.
func DeltaTPropagate(x, u []float64, corr [][]float64) (Propagated, error) {
	return oneP(deltaTSpec, x, u, corr)
}
