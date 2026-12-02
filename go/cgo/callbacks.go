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
	// The C bridge owns this uintptr_t for the duration of the synchronous call.
	handle := *(*C.uintptr_t)(ctx)
	state := cgo.Handle(handle).Value().(*callbackState)
	out.right_ascension = C.double(math.NaN())
	completed := false
	defer func() {
		if !completed {
			state.panicked = true
			state.panicValue = recover()
		}
	}()
	value, err := state.body(float64(jd))
	completed = true
	if err != nil {
		state.err = err
		return 0
	}
	*out = C.rm_sky_body_state{right_ascension: C.double(value.RightAscension), declination: C.double(value.Declination), standard_altitude: C.double(value.StandardAltitude)}
	return 0
}
