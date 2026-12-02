package cubiceos

import "math"

// Abs and finite checks are exact; sqrt is correctly rounded (also to float32).
// Other math wrappers use Go algorithms rather than Rust libm; float32 inputs
// are evaluated in float64 then rounded, with agreement checked by fixtures.
// FMA rounds once in float64, then converts to T (float32 may double round).
func is32[T Float]() bool { return T(1)+T(0x1p-24) == T(1) }

func epsilon[T Float]() T {
	if is32[T]() {
		return 0x1p-23
	}
	return 0x1p-52
}
func fromF64[T Float](v float64) T { return T(v) }
func isFinite[T Float](x T) bool   { return !math.IsNaN(float64(x)) && !math.IsInf(float64(x), 0) }
func abs[T Float](x T) T           { return T(math.Abs(float64(x))) }
func sqrt[T Float](x T) T          { return T(math.Sqrt(float64(x))) }
func exp[T Float](x T) T           { return T(math.Exp(float64(x))) }
func cbrt[T Float](x T) T          { return T(math.Cbrt(float64(x))) }
func ln[T Float](x T) T            { return T(math.Log(float64(x))) }
func ln1p[T Float](x T) T          { return T(math.Log1p(float64(x))) }
func cos[T Float](x T) T           { return T(math.Cos(float64(x))) }
func acos[T Float](x T) T          { return T(math.Acos(float64(x))) }
func mulAdd[T Float](x, a, b T) T  { return T(math.FMA(float64(x), float64(a), float64(b))) }
func invalidWhen(bad bool, name, reason string) error {
	if bad {
		return &InvalidInputError{name, reason}
	}
	return nil
}

func checkPositive[T Float](name string, v T) error {
	return invalidWhen(!isFinite(v) || v <= 0, name, "must be finite and greater than 0")
}

func checkFinite[T Float](name string, v T) error {
	return invalidWhen(!isFinite(v), name, "must be finite")
}

func checkMinLen(name string, length, need int) error {
	return invalidWhen(length < need, name, "the slice is too short")
}

func checkFractions[T Float](name string, x []T, n int) (T, error) {
	bad := &InvalidInputError{name, "needs one finite entry >= 0 for each component and a sum > 0"}
	if len(x) != n {
		return 0, bad
	}
	var sum T
	for _, v := range x {
		if !isFinite(v) || v < 0 {
			return 0, bad
		}
		sum += v
	}
	if sum > 0 && isFinite(sum) {
		return sum, nil
	}
	return 0, bad
}

func value[T Float](v T) (T, error) {
	if isFinite(v) {
		return v, nil
	}
	return 0, &NoValueError{"the result is not a finite value of the type"}
}

func firstError(errs ...error) error {
	for _, err := range errs {
		if err != nil {
			return err
		}
	}
	return nil
}
