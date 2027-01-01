//go:build cgo && ricemath_capi

package skycgo

/*
#include "ricemath_sky_batch.h"
*/
import "C"

import "unsafe"

// BatchError identifies the first invalid element; the returned slice keeps all results.
// Unwrap exposes the scalar error. Index is present only when HasIndex is true.
type BatchError struct {
	Index    uint64
	HasIndex bool
	Err      error
}

func (e *BatchError) Error() string { return e.Err.Error() }

// Unwrap returns the error reported by the C batch function.
func (e *BatchError) Unwrap() error { return e.Err }

func batchError(code C.int32_t, d *C.rm_sky_error_detail) error {
	if err := statusError(code, d); err != nil {
		return &BatchError{Index: uint64(d.index), HasIndex: d.set&C.RM_SKY_DETAIL_INDEX != 0, Err: err}
	}
	return nil
}

// MeanObliquityBatch calls the C batch function, returning all results and the first error.
// Input: Julian days (TT). Output: radians. An element with invalid input (outside the finite range) gives NaN.
// Example: out, err := MeanObliquityBatch([]float64{2451545})
func MeanObliquityBatch(a []float64) ([]float64, error) {
	out := make([]float64, len(a))
	var d C.rm_sky_error_detail
	code := C.rm_sky_mean_obliquity_batch((*C.double)(unsafe.Pointer(unsafe.SliceData(a))), C.size_t(len(a)), (*C.double)(unsafe.Pointer(unsafe.SliceData(out))), C.size_t(len(out)), &d)
	return out, batchError(code, &d)
}

// GreenwichMeanSiderealTimeBatch calls the C batch function, returning all results and the first error.
// Input: Julian days (UT1). Output: radians. An element with invalid input (outside the finite range) gives NaN.
// Example: out, err := GreenwichMeanSiderealTimeBatch([]float64{2451545})
func GreenwichMeanSiderealTimeBatch(a []float64) ([]float64, error) {
	out := make([]float64, len(a))
	var d C.rm_sky_error_detail
	code := C.rm_sky_greenwich_mean_sidereal_time_batch((*C.double)(unsafe.Pointer(unsafe.SliceData(a))), C.size_t(len(a)), (*C.double)(unsafe.Pointer(unsafe.SliceData(out))), C.size_t(len(out)), &d)
	return out, batchError(code, &d)
}

// IlluminatedFractionBatch calls the C batch function, returning all results and the first error.
// Input: phase angles in radians. Output: fractions in [0, 1]. An element with invalid input (outside the finite range) gives NaN.
// Example: out, err := IlluminatedFractionBatch([]float64{0})
func IlluminatedFractionBatch(a []float64) ([]float64, error) {
	out := make([]float64, len(a))
	var d C.rm_sky_error_detail
	code := C.rm_sky_illuminated_fraction_batch((*C.double)(unsafe.Pointer(unsafe.SliceData(a))), C.size_t(len(a)), (*C.double)(unsafe.Pointer(unsafe.SliceData(out))), C.size_t(len(out)), &d)
	return out, batchError(code, &d)
}

// TtFromUt1Batch calls the C batch function, returning all results and the first error.
// Input: Julian days (UT1) and the TT-UT1 offset in seconds. Output: Julian days (TT). An element with invalid input (outside the finite range) gives NaN.
// Example: out, err := TtFromUt1Batch(jd, dt)
func TtFromUt1Batch(a, b []float64) ([]float64, error) {
	out := make([]float64, len(a))
	var d C.rm_sky_error_detail
	code := C.rm_sky_tt_from_ut1_batch((*C.double)(unsafe.Pointer(unsafe.SliceData(a))), C.size_t(len(a)), (*C.double)(unsafe.Pointer(unsafe.SliceData(b))), C.size_t(len(b)), (*C.double)(unsafe.Pointer(unsafe.SliceData(out))), C.size_t(len(out)), &d)
	return out, batchError(code, &d)
}

// Ut1FromTtBatch calls the C batch function, returning all results and the first error.
// Input: Julian days (TT) and the TT-UT1 offset in seconds. Output: Julian days (UT1). An element with invalid input (outside the finite range) gives NaN.
// Example: out, err := Ut1FromTtBatch(jd, dt)
func Ut1FromTtBatch(a, b []float64) ([]float64, error) {
	out := make([]float64, len(a))
	var d C.rm_sky_error_detail
	code := C.rm_sky_ut1_from_tt_batch((*C.double)(unsafe.Pointer(unsafe.SliceData(a))), C.size_t(len(a)), (*C.double)(unsafe.Pointer(unsafe.SliceData(b))), C.size_t(len(b)), (*C.double)(unsafe.Pointer(unsafe.SliceData(out))), C.size_t(len(out)), &d)
	return out, batchError(code, &d)
}
