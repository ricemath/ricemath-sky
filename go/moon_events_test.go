package sky

import (
	"math"
	"testing"

	"github.com/ricemath/ricemath-sky-rust/go/internal/fixture"
)

func greenwich2024(offset int) DayEvents {
	start := must(JulianDay(2024, 1, 1)) + float64(offset)
	return must(MoonRiseSet(start, must(DeltaT(2024)), 51.48*math.Pi/180, 0))
}

// Given values.tsv, when moon_rise_set is replayed, then events, absences and named errors match.
func TestMoonRiseSetReplay(t *testing.T) {
	r, f := replay(must(fixture.Read("../tests/fixtures/values.tsv")), "moon_rise_set", func(v string, a []float64) (*float64, error) {
		e, err := MoonRiseSet(a[0], a[1], a[2], a[3])
		return map[string]*float64{"rise": e.Rise, "transit": e.Transit, "set": e.Set}[v], err
	})
	finish(t, f)
	t.Logf("moon_rise_set: %+v", r)
	checkPort(t, r.rows == 144 && r.errorRows == 12 && r.absentRows == 16, r)
}

// Given 10 consecutive days, when the transit is found, then it comes 0.6 h to 1.2 h later each day.
func TestMoonRiseSetTransitComesLaterEachDay(t *testing.T) {
	var prev float64
	for d := 0; d < 10; d++ {
		tr := greenwich2024(d).Transit
		checkPort(t, tr != nil, "transit", d)
		if d > 0 {
			delay := (*tr - prev - 1) * 24
			checkPort(t, delay >= 0.6 && delay <= 1.2, d, delay)
		}
		prev = *tr
	}
}

// Given January 2024 at 51.48 N, when searched, then some day has no moonrise.
func TestMoonRiseSetSomeDayOfJanuaryHasNoMoonrise(t *testing.T) {
	for d := 0; d < 31; d++ {
		if greenwich2024(d).Rise == nil {
			return
		}
	}
	t.Fatal("every day has a moonrise")
}

// Given rise before set, when one pass is found, then the transit is between them.
func TestMoonRiseSetOnePassIsOrdered(t *testing.T) {
	passes := 0
	for d := 0; d < 31; d++ {
		e := greenwich2024(d)
		if e.Rise != nil && e.Transit != nil && e.Set != nil && *e.Rise < *e.Set {
			passes++
			checkPort(t, *e.Rise < *e.Transit && *e.Transit < *e.Set, d, e)
		}
	}
	checkPort(t, passes > 0, "no pass")
}
