//go:build cgo

package skycgo

/*
#include "ricemath_sky.h"
*/
import "C"

import (
	"math"
	"runtime/cgo"
	"unsafe"

	sky "github.com/ricemath/ricemath-sky-rust/go"
)

type callbackState struct {
	body       func(float64) (sky.BodyState, error)
	err        error
	panicValue any
	panicked   bool
}

// goSkyBody never unwinds into C; NaN makes the Rust search stop.
//
//export goSkyBody
func goSkyBody(ctx unsafe.Pointer, jd C.double, out *C.rm_sky_body_state) (code C.int32_t) {
	state := cgo.Handle(*(*C.uintptr_t)(ctx)).Value().(*callbackState)
	out.right_ascension = C.double(math.NaN())
	state.panicked = true
	defer func() { state.panicValue = recover() }()
	value, err := state.body(float64(jd))
	state.panicked = false
	state.err = err
	if err == nil {
		*out = C.rm_sky_body_state{right_ascension: C.double(value.RightAscension), declination: C.double(value.Declination), standard_altitude: C.double(value.StandardAltitude)}
	}
	return 0
}
