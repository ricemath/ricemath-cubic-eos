package cubiceos

import "errors"

// Sentinels identify error categories through errors.Is.
var (
	ErrInvalidInput  = errors.New("invalid input")
	ErrNoValue       = errors.New("no value")
	ErrNoConvergence = errors.New("no convergence")
)

// InvalidInputError identifies an invalid argument and its cause.
type InvalidInputError struct{ Name, Reason string }

func (e *InvalidInputError) Error() string { return "invalid input " + e.Name + ": " + e.Reason }

// Is reports whether target is the invalid-input sentinel.
func (e *InvalidInputError) Is(target error) bool { return target == ErrInvalidInput }

// NoValueError describes why valid arguments produced no value.
type NoValueError struct{ Reason string }

func (e *NoValueError) Error() string { return "no value: " + e.Reason }

// Is reports whether target is the no-value sentinel.
func (e *NoValueError) Is(target error) bool { return target == ErrNoValue }

// NoConvergenceError describes an iteration that did not converge.
type NoConvergenceError struct{ Reason string }

func (e *NoConvergenceError) Error() string { return "no convergence: " + e.Reason }

// Is reports whether target is the no-convergence sentinel.
func (e *NoConvergenceError) Is(target error) bool { return target == ErrNoConvergence }
