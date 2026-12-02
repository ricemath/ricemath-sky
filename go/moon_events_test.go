package sky

import (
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
