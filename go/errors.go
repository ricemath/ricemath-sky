package sky

import "errors"

var (
	// ErrInvalidInput identifies an input outside its domain.
	ErrInvalidInput = errors.New("invalid input")
	// ErrNoValue identifies a quantity with no finite value.
	ErrNoValue = errors.New("no value")
	// ErrNoConvergence identifies an iteration that exceeded its limit.
	ErrNoConvergence = errors.New("no convergence")
)

// InvalidInputError describes an invalid named input.
type InvalidInputError struct{ Name, Reason string }

// Error returns the Rust Display text.
func (e *InvalidInputError) Error() string { return "invalid input " + e.Name + ": " + e.Reason }

// Is matches ErrInvalidInput.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// NoValueError describes a quantity with no finite value.
type NoValueError struct{ Reason string }

// Error returns the Rust Display text.
func (e *NoValueError) Error() string { return "no value: " + e.Reason }

// Is matches ErrNoValue.
func (e *NoValueError) Is(target error) bool { return target == ErrNoValue }

// NoConvergenceError describes an iteration that exceeded its limit.
type NoConvergenceError struct{ Reason string }

// Error returns the Rust Display text.
func (e *NoConvergenceError) Error() string { return "no convergence: " + e.Reason }

// Is matches ErrNoConvergence.
func (e *NoConvergenceError) Is(target error) bool { return target == ErrNoConvergence }
