//go:build cgo && ricemath_capi

package skycgo

import (
	"errors"
	"math"
	"testing"

	sky "ricemath.com/sky"
)

func TestBatch(t *testing.T) {
	cases := []struct {
		name   string
		batch  func([]float64, []float64) ([]float64, error)
		scalar func(float64, float64) (float64, error)
		base   float64
	}{
		{"mean_obliquity", func(a, _ []float64) ([]float64, error) { return MeanObliquityBatch(a) }, func(a, _ float64) (float64, error) { return MeanObliquity(a) }, 2451545},
		{"greenwich_mean_sidereal_time", func(a, _ []float64) ([]float64, error) { return GreenwichMeanSiderealTimeBatch(a) }, func(a, _ float64) (float64, error) { return GreenwichMeanSiderealTime(a) }, 2451545},
		{"illuminated_fraction", func(a, _ []float64) ([]float64, error) { return IlluminatedFractionBatch(a) }, func(a, _ float64) (float64, error) { return IlluminatedFraction(a) }, 0.5},
		{"tt_from_ut1", TtFromUt1Batch, TtFromUt1, 2451545},
		{"ut1_from_tt", Ut1FromTtBatch, Ut1FromTt, 2451545},
	}
	for _, tc := range cases {
		t.Run(tc.name, func(t *testing.T) {
			if tc.name == "tt_from_ut1" || tc.name == "ut1_from_tt" {
				_, err := tc.batch([]float64{2451545}, nil)
				var batchErr *BatchError
				if !errors.As(err, &batchErr) || batchErr.HasIndex {
					t.Fatalf("length error: %v", err)
				}
			}
			for _, n := range []int{0, 1, 64, 65} {
				a, b := make([]float64, n), make([]float64, n)
				for i := range a {
					a[i] = tc.base + float64(i)/1024
					b[i] = 64
				}
				for _, invalid := range []bool{false, true} {
					if invalid && n == 0 {
						continue
					}
					bad := n / 2
					if invalid {
						a[bad] = math.NaN()
					}
					out, err := tc.batch(a, b)
					if len(out) != n {
						t.Fatal("output length", len(out), n)
					}
					if invalid {
						var batchErr *BatchError
						var inputErr *sky.InvalidInputError
						if !errors.As(err, &batchErr) || !batchErr.HasIndex || (bad < 0 || batchErr.Index != uint64(bad)) || !errors.As(err, &inputErr) {
							t.Fatalf("first error: %v", err)
						}
					} else if err != nil {
						t.Fatal(err)
					}
					checkBatchOutputs(t, out, a, b, tc.scalar, invalid, bad)
				}
			}
		})
	}
}

func checkBatchOutputs(t *testing.T, out, a, b []float64, scalar func(float64, float64) (float64, error), invalid bool, bad int) {
	t.Helper()
	for i := range out {
		if invalid && i == bad {
			if !math.IsNaN(out[i]) {
				t.Fatal("invalid result")
			}
			continue
		}
		want, e := scalar(a[i], b[i])
		if e != nil || math.Float64bits(out[i]) != math.Float64bits(want) {
			t.Fatalf("bits at %d", i)
		}
	}
}
