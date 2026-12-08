//go:build cgo

package skycgo

import (
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
	"time"

	sky "github.com/ricemath/ricemath-sky-rust/go"
	"github.com/ricemath/ricemath-sky-rust/go/internal/fixture"
)

// SVERIF F2 (D5.5, D5.13-D5.17): fresh route-O replay through the cgo surface (27 declared operations).
// Operations that the cgo package does not declare are listed as absent, not graded as defects.
// The replay reuses evaluate and distance of skycgo_test.go.

func TestSverifFreshOracleFieldsCgo(t *testing.T) {
	start := time.Now()
	table := map[string]any{"rise_transit_set": RiseTransitSet}
	for i := 0; i+2 < len(agreementFunctions); i += 3 {
		name, ok := agreementFunctions[i].(string)
		require(t, ok, "function name is not a string at", i)
		table[name] = agreementFunctions[i+1]
	}
	data := must(os.ReadFile("../../tests/sverif/generated/fresh_points.tsv"))
	covered, absent := map[string]bool{}, map[string]bool{}
	rows := 0
	for _, line := range strings.Split(string(data), "\n") {
		c := strings.Split(line, "\t")
		if len(c) < 14 || strings.HasPrefix(line, "#") || c[0] == "function" || c[0] == "phase_angle_extreme" {
			continue
		}
		f, present := table[c[0]]
		if !present {
			absent[c[0]] = true
			continue
		}
		a := must(fixture.Floats(strings.TrimRight(strings.Join(c[2:9], ","), ",-"), ","))
		got, err := evaluate(f, c[1], a)
		want, bound := must(strconv.ParseFloat(c[10], 64)), must(strconv.ParseFloat(c[12], 64))
		if err != nil || math.IsNaN(got) || distance(got, want, c[13]) > bound {
			t.Errorf("%s/%s: got %v want %v bound %v err %v", c[0], c[1], got, want, bound, err)
		}
		covered[c[0]] = true
		rows++
	}
	if len(covered) != 27 || len(absent) != 23 || rows < 100 {
		t.Errorf("covered %d, absent %d, rows %d; the cgo package declares 27 oracle operations", len(covered), len(absent), rows)
	}
	if time.Since(start) > 5*time.Second {
		t.Errorf("took %v", time.Since(start))
	}
}

func TestSverifErrorsAndAbsentEventsCgo(t *testing.T) {
	for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1)} {
		_, err := PhaseAngle(0.7, bad, 1)
		var e *sky.InvalidInputError
		if !errors.As(err, &e) || e.Name != "sun_distance_km" || e.Reason == "" || !errors.Is(err, sky.ErrInvalidInput) {
			t.Errorf("phase_angle(%v): %v", bad, err)
		}
	}
	ev, err := SunRiseSet(2451727.5, 64, math.Pi/2, 0)
	if err != nil || ev.Rise != nil || ev.Set != nil {
		t.Errorf("polar day: %+v %v", ev, err)
	}
	marker := errors.New("callback failure")
	_, err = RiseTransitSet(2451727.5, 64, 0.5, 0, func(float64) (sky.BodyState, error) { return sky.BodyState{}, marker })
	if !errors.Is(err, marker) {
		t.Errorf("callback error lost: %v", err)
	}
	_, err = RiseTransitSet(2451727.5, 64, 0.5, 0, func(float64) (sky.BodyState, error) { return sky.BodyState{RightAscension: math.NaN()}, nil })
	if !errors.Is(err, sky.ErrNoValue) {
		t.Errorf("NaN body state: %v", err)
	}
	if _, err := NewTwilight(2451727.5, 64, 0.5, 0, sky.Twilight(9)); err == nil {
		t.Error("twilight kind 9 accepted")
	}
}
