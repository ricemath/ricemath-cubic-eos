package cubiceos

import "math"

// Abs and finite checks are exact; sqrt is correctly rounded (also to float32).
// Other wrappers use Go algorithms (float32 via float64), checked within fixture bounds.
// FMA rounds once in float64, then converts to T (float32 may double round).
func is32[T Float]() bool { return T(1)+T(0x1p-24) == T(1) }

func choose[V any](ok bool, a, b V) V {
	if ok {
		return a
	}
	return b
}
func epsilon[T Float]() T                { return choose[T](is32[T](), 0x1p-23, 0x1p-52) }
func fromF64[T Float](v float64) T       { return T(v) }
func isFinite[T Float](x T) bool         { return !math.IsNaN(float64(x)) && !math.IsInf(float64(x), 0) }
func isNaN[T Float](x T) bool            { return math.IsNaN(float64(x)) }
func abs[T Float](x T) T                 { return T(math.Abs(float64(x))) }
func sqrt[T Float](x T) T                { return T(math.Sqrt(float64(x))) }
func exp[T Float](x T) T                 { return T(math.Exp(float64(x))) }
func cbrt[T Float](x T) T                { return T(math.Cbrt(float64(x))) }
func ln[T Float](x T) T                  { return T(math.Log(float64(x))) }
func ln1p[T Float](x T) T                { return T(math.Log1p(float64(x))) }
func cos[T Float](x T) T                 { return T(math.Cos(float64(x))) }
func acos[T Float](x T) T                { return T(math.Acos(float64(x))) }
func mulAdd[T Float](x, a, b T) T        { return T(math.FMA(float64(x), float64(a), float64(b))) }
func badInput(b bool, n, r string) error { return choose[error](b, &InvalidInputError{n, r}, nil) }
func checkPositive[T Float](name string, v T) error {
	return badInput(!isFinite(v) || v <= 0, name, "must be finite and greater than 0")
}

func checkFinite[T Float](n string, v T) error { return badInput(!isFinite(v), n, "must be finite") }

func checkMinLen(n string, l, need int) error { return badInput(l < need, n, "the slice is too short") }

func checkFractions[T Float](name string, x []T, n int) (T, error) {
	var sum T
	valid := len(x) == n
	for _, v := range x {
		valid = valid && isFinite(v) && v >= 0
		sum += v
	}
	return sum, badInput(!valid || sum <= 0 || !isFinite(sum), name, "needs one finite entry >= 0 for each component and a sum > 0")
}

func value[T Float](v T) (T, error) {
	return choose(isFinite(v), v, 0), choose[error](isFinite(v), nil, &NoValueError{"the result is not a finite value of the type"})
}

func firstError(errs ...error) error {
	for _, err := range errs {
		if err != nil {
			return err
		}
	}
	return nil
}
