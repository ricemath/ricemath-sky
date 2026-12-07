package sky

import (
	"math"
	"testing"

	"github.com/ricemath/ricemath-sky-rust/go/internal/fixture"
)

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

// Given January 2024 at Greenwich, when lunar events are searched, then transit delays, absent rises and pass order match the model.
func TestMoonRiseSetProperties(t *testing.T) {
	start, dt := must(JulianDay(2024, 1, 1)), must(DeltaT(2024))
	var previous float64
	var missingRise bool
	passes := 0
	for day := 0; day < 31; day++ {
		e := must(MoonRiseSet(start+float64(day), dt, 51.48*math.Pi/180, 0))
		if day < 10 {
			if e.Transit == nil {
				t.Fatalf("day %d: missing transit", day)
			}
			if day > 0 {
				delay := (*e.Transit - previous - 1) * 24
				checkPort(t, delay >= 0.6 && delay <= 1.2, day, delay)
			}
			previous = *e.Transit
		}
		missingRise = missingRise || e.Rise == nil
		if e.Rise != nil && e.Transit != nil && e.Set != nil && *e.Rise < *e.Set {
			passes++
			checkPort(t, *e.Rise < *e.Transit && *e.Transit < *e.Set, day, e)
		}
	}
	checkPort(t, missingRise && passes > 0, missingRise, passes)
}
