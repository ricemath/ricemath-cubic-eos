package cubiceos

import (
	"errors"
	"fmt"
	"math"
)

// Measured is a number with its standard deviation (in the unit of the value).
type Measured[T Float] struct{ Value, StdDev T }

// NewMeasured returns a measured number. The standard deviation must be finite and not negative.
func NewMeasured[T Float](value, stdDev T) (Measured[T], error) {
	if err := checkStdDev("", stdDev); err != nil {
		return Measured[T]{}, err
	}
	return Measured[T]{value, stdDev}, nil
}

// Exact returns a measured number with standard deviation 0.
func Exact[T Float](value T) Measured[T] { return Measured[T]{Value: value} }

// ErrBadStdDev identifies a negative, infinite or NaN standard deviation through errors.Is.
var ErrBadStdDev = errors.New("bad standard deviation")

// ErrBadCorrelation identifies an invalid correlation matrix through errors.Is.
var ErrBadCorrelation = errors.New("bad correlation matrix")

// BadStdDevError names the input whose std_dev is negative, infinite or NaN ("" when unknown).
type BadStdDevError struct{ Input string }

func (e *BadStdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return "std_dev of input `" + e.Input + "` is negative, infinite or NaN"
}

// Is reports whether target is the bad-std-dev sentinel.
func (e *BadStdDevError) Is(target error) bool { return target == ErrBadStdDev }

// BadCorrelationError describes what is wrong with a correlation matrix.
type BadCorrelationError struct{ Reason string }

func (e *BadCorrelationError) Error() string { return "correlation matrix " + e.Reason }

// Is reports whether target is the bad-correlation sentinel.
func (e *BadCorrelationError) Is(target error) bool { return target == ErrBadCorrelation }

// WarningNearLimit is the warning kind for an interval that leaves the range.
const WarningNearLimit = "near_limit"

// Warning names a kind and the input that caused it.
type Warning struct{ Kind, Input string }

func (w Warning) String() string { return w.Kind + ": " + w.Input }

// Limit is the permitted range of an input: Lo (open when LoOpen) to Hi (inclusive).
type Limit struct {
	Name   string
	Lo     float64
	LoOpen bool
	Hi     float64
}

// PositiveLimit is the range (0, +Inf) of a positive input.
func PositiveLimit(name string) Limit { return Limit{name, 0, true, math.Inf(1)} }

func (l Limit) inside(x float64) bool {
	return !math.IsNaN(x) && (x > l.Lo || (!l.LoOpen && x == l.Lo)) && x <= l.Hi
}

func (l Limit) near(x, u float64) bool {
	lo, hi := x-2*u, x+2*u
	return u > 0 && (lo < l.Lo || (l.LoOpen && lo <= l.Lo) || hi > l.Hi)
}

// Result is a propagated output: value, standard deviation, the full gradient, a Warning
// (nil when none) and Err (nil when the result is complete).
type Result[T Float] struct {
	Value, StdDev T
	Gradient      []T
	Warning       *Warning
	Err           error
}

// String shows "value +/- std_dev" and the warning when there is one.
func (r Result[T]) String() string {
	if r.Err != nil {
		return "error: " + r.Err.Error()
	}
	s := fmt.Sprintf("%v +/- %v", r.Value, r.StdDev)
	if r.Warning != nil {
		s += " (warning: " + r.Warning.String() + ")"
	}
	return s
}

func checkStdDev[T Float](input string, u T) error {
	if isFinite(u) && u >= 0 {
		return nil
	}
	return &BadStdDevError{input}
}

// Validate checks the standard deviations first, then the nominal values against their limits.
// A nominal value outside its range gives the plain-call *InvalidInputError.
func Validate[T Float](lims []Limit, in []Measured[T]) error {
	if len(lims) != len(in) {
		return &InvalidInputError{"inputs", "need one limit for each input"}
	}
	for i, m := range in {
		if err := checkStdDev(lims[i].Name, m.StdDev); err != nil {
			return err
		}
	}
	for i, m := range in {
		if !lims[i].inside(float64(m.Value)) {
			return &InvalidInputError{lims[i].Name, "is outside the permitted range"}
		}
	}
	return nil
}

// checkCorrelation validates symmetry, unit diagonal, finite entries and positive semidefiniteness.
func checkCorrelation(n int, corr [][]float64) error {
	bad := func(r string) error { return &BadCorrelationError{r} }
	if len(corr) != n {
		return bad("does not have one row for each input")
	}
	for i, row := range corr {
		if len(row) != n {
			return bad("is not square")
		}
		for j, v := range row {
			if math.IsNaN(v) || math.IsInf(v, 0) {
				return bad("has an entry that is not finite")
			}
			if v != corr[j][i] {
				return bad("is not symmetric")
			}
		}
		if row[i] != 1 {
			return bad("has a diagonal entry other than 1")
		}
	}
	a := make([][]float64, n)
	for i := range corr {
		a[i] = append([]float64(nil), corr[i]...)
	}
	const tol = 1e-12
	for k := 0; k < n; k++ {
		p := a[k][k]
		if p < -tol {
			return bad("is not positive semidefinite")
		}
		if p <= tol {
			for i := k + 1; i < n; i++ {
				if math.Abs(a[i][k]) > 1e-9 {
					return bad("is not positive semidefinite")
				}
			}
			continue
		}
		for i := k + 1; i < n; i++ {
			f := a[i][k] / p
			for j := k; j < n; j++ {
				a[i][j] -= f * a[k][j]
			}
		}
	}
	return nil
}

// Propagate builds the result for an output value with its gradient (one entry per input, in
// the order of in). corr is nil for independent inputs, else the full correlation matrix.
// The result's Err holds any validation error; Value is then 0 and Gradient nil.
func Propagate[T Float](value T, lims []Limit, in []Measured[T], grad []T, corr [][]T) Result[T] {
	if err := Validate(lims, in); err != nil {
		return Result[T]{Err: err}
	}
	n := len(in)
	if len(grad) != n {
		return Result[T]{Err: &InvalidInputError{"gradient", "need one entry for each input"}}
	}
	r := make([][]float64, n)
	for i := range r {
		r[i] = make([]float64, n)
		r[i][i] = 1
	}
	if corr != nil {
		c := make([][]float64, len(corr))
		for i, row := range corr {
			c[i] = make([]float64, len(row))
			for j, v := range row {
				c[i][j] = float64(v)
			}
		}
		if err := checkCorrelation(n, c); err != nil {
			return Result[T]{Err: err}
		}
		r = c
	}
	var variance float64
	for i := 0; i < n; i++ {
		for j := 0; j < n; j++ {
			variance += float64(grad[i]) * float64(grad[j]) * float64(in[i].StdDev) * float64(in[j].StdDev) * r[i][j]
		}
	}
	std := 0.0
	if variance > 0 {
		std = math.Sqrt(variance)
	}
	res := Result[T]{Value: value, StdDev: T(std), Gradient: append([]T(nil), grad...)}
	if !isFinite(res.StdDev) {
		return Result[T]{Err: &NoValueError{"std_dev or gradient is not finite"}}
	}
	for i, m := range in {
		if lims[i].near(float64(m.Value), float64(m.StdDev)) {
			res.Warning = &Warning{WarningNearLimit, lims[i].Name}
			break
		}
	}
	return res
}
