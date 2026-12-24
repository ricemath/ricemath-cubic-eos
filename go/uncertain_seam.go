package cubiceos

import (
	"errors"
	"math"
)

// ErrUnavailable identifies an output that cannot be given because of a formula jump.
var ErrUnavailable = errors.New("unavailable output")

// UnavailableError says why an output is not available.
type UnavailableError struct{ Reason string }

func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

// Is reports whether target is the unavailable sentinel.
func (e *UnavailableError) Is(target error) bool { return target == ErrUnavailable }

// seam holds the complete gradient of each side of a formula boundary and the output step.
// Each side gradient is complete, so no gradient mixes slopes of different sides.
type seam struct {
	input string
	grads [][]float64
	step  float64
}

// prepared holds the validated inputs in float64 and the correlation matrix.
type prepared struct {
	x, u []float64
	r    [][]float64
}

func prepare[T Float](names []string, x, u []T, corr [][]T) (prepared, error) {
	n := len(names)
	if len(x) != n || len(u) != n {
		return prepared{}, &InvalidInputError{"inputs", "need one value and one std_dev for each input"}
	}
	p := prepared{x: make([]float64, n), u: make([]float64, n), r: make([][]float64, n)}
	for i := range names {
		if err := checkStdDev(names[i], u[i]); err != nil {
			return p, err
		}
		p.x[i], p.u[i] = float64(x[i]), float64(u[i])
		p.r[i] = make([]float64, n)
		p.r[i][i] = 1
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
			return p, err
		}
		p.r = c
	}
	return p, nil
}

func stdOf(g []float64, p prepared) float64 {
	var v float64
	for i := range g {
		for j := range g {
			v += g[i] * g[j] * p.u[i] * p.u[j] * p.r[i][j]
		}
	}
	if v > 0 {
		return math.Sqrt(v)
	}
	return 0
}

// assemble builds the result. A seam replaces the gradient by the complete gradient of the
// side with the larger std_dev u, scaled to u + step, when step <= 0.01 u; else the output is
// unavailable (NaN with an UnavailableError).
func assemble[T Float](v T, p prepared, grad []float64, lims []Limit, sm *seam) Result[T] {
	grad = append([]float64(nil), grad...)
	var warn *Warning
	for i, l := range lims {
		if l.near(p.x[i], p.u[i]) {
			warn = &Warning{WarningNearLimit, l.Name}
			break
		}
	}
	std := stdOf(grad, p)
	if sm != nil {
		best, side := -1.0, 0
		for k, g := range sm.grads {
			if s := stdOf(g, p); s > best {
				best, side = s, k
			}
		}
		if !(sm.step <= 0.01*best) {
			return Result[T]{
				Value: T(math.NaN()), StdDev: T(math.NaN()),
				Err: &UnavailableError{"the formula changes within 2 standard deviations and the output steps"},
			}
		}
		total := best + sm.step
		scale := 1.0
		if best > 0 {
			scale = total / best
		}
		for i, s := range sm.grads[side] {
			grad[i] = s * scale
		}
		std, warn = total, &Warning{WarningNearLimit, sm.input}
	}
	res := Result[T]{Value: v, StdDev: T(std), Gradient: make([]T, len(grad)), Warning: warn}
	ok := isFinite(res.StdDev)
	for i, g := range grad {
		res.Gradient[i] = T(g)
		ok = ok && isFinite(res.Gradient[i])
	}
	if !ok {
		return Result[T]{Err: &NoValueError{"std_dev or gradient is not finite"}}
	}
	return res
}
