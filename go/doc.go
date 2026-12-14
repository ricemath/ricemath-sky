// Package sky ports the Rust crate ricemath-sky in this repository for practical astronomy.
//
// The package calculates the positions of the Sun and the Moon, time and calendar
// conversions, coordinate changes, parallax, refraction, rise, transit and set times,
// twilight, Moon phases and illumination, and the times of equinoxes and solstices.
// It is pure Go. It uses the standard library only and needs no cgo and no other module.
//
// # Units
//
// Angles are radians. Right ascension, azimuth and sidereal time are in [0, 2 pi).
// Times are Julian days, with TT or UT1 named in the argument. Delta T is in seconds.
// Distances are kilometers (Moon and observer) or astronomical units (Sun).
// Longitudes are positive eastward.
//
// # Types
//
// Real values are float64. Calendar years are int32. Months and integer days are uint32.
// A result with several parts is a struct. Choices are named integer types, such as
// [Twilight] and [Quarter]. A time that may not happen is a *float64, which is nil when
// the event does not happen.
//
// # Errors
//
// A function that can fail returns an error as its last value. The error is
// [ErrInvalidInput], [ErrNoValue] or [ErrNoConvergence], or a pointer to one of
// [InvalidInputError], [NoValueError] or [NoConvergenceError]. Use errors.Is to find the
// kind and errors.As to read the details.
//
// # Examples
//
// See [MeanObliquity] and the examples in example_test.go. The README of this module
// and https://github.com/ricemath/ricemath-sky/blob/HEAD/docs/go.md hold more.
package sky
