package cubiceos

func checkK[T Float](k []T, n int) error {
	if len(k) != n {
		return &InvalidInputError{"k", "needs one K value per component"}
	}
	for _, ki := range k {
		if err := checkPositive("k", ki); err != nil {
			return err
		}
	}
	return nil
}

func rrBounds[T Float](z, k []T) (T, T, error) {
	kmin, kmax := T(1), T(1)
	for i, zi := range z {
		if zi > 0 {
			kmin = min(kmin, k[i])
			kmax = max(kmax, k[i])
		}
	}
	if kmin >= 1 || kmax <= 1 {
		return 0, 0, &InvalidInputError{"k", "positive feed entries need K values both above and below 1"}
	}
	return 1 / (1 - kmax), 1 / (1 - kmin), nil
}

func rrTerms[T Float](z, k []T, sum, v T) (T, T) {
	var g, gp T
	for i, zi := range z {
		if zi > 0 {
			delta := k[i] - 1
			den := mulAdd(delta, v, 1)
			term := (zi / sum) * delta / den
			g = T(g) + T(term)
			gp = T(gp) - T((term*delta)/den)
		}
	}
	return g, gp
}

// RachfordRice solves sum_i (zi/sum(z))*(Ki-1)/(1+v*(Ki-1))=0 for
// dimensionless v, including negative flashes and v>1, using guarded Newton steps.
// InvalidInputError checks nonempty finite nonnegative z with finite positive sum,
// then positive finite k of matching length straddling 1 on positive feed entries.
// NoValueError marks a nonfinite result; NoConvergenceError follows 200 iterations.
func RachfordRice[T Float](z, k []T) (T, error) {
	sum, err := checkFractions("z", z, len(z))
	if err != nil {
		return 0, err
	}
	if err = checkK(k, len(z)); err != nil {
		return 0, err
	}
	lo, hi, err := rrBounds(z, k)
	if err != nil {
		return 0, err
	}
	v, tol := T(.5), 4*epsilon[T]()
	for range 200 {
		g, gp := rrTerms(z, k, sum, v)
		switch {
		case g > 0:
			lo = v
		case g < 0:
			hi = v
		default:
			return value(v)
		}
		vn := v - g/gp
		inside := vn > lo && vn < hi
		if !inside {
			vn = (lo + hi) / 2
		}
		if abs(vn-v) <= tol*abs(vn) {
			return value(vn)
		}
		scale := max(abs(lo), abs(hi))
		if hi-lo <= tol*scale {
			return value(vn)
		}
		v = vn
	}
	return 0, &NoConvergenceError{"Rachford-Rice exceeded 200 iterations"}
}

// PhaseCompositions writes xi=(zi/sum(z))/(1+v*(Ki-1)), yi=Ki*xi,
// dimensionless, using one fused multiply-add for each denominator.
// InvalidInputError checks z, k as in RachfordRice (without straddling), finite v,
// output lengths x then y, and positive denominators on positive feed (v), in order.
// NoValueError marks nonfinite output. Zero feeds give zero; output tails are untouched.
func PhaseCompositions[T Float](z, k []T, v T, x, y []T) error {
	sum, err := checkFractions("z", z, len(z))
	if err != nil {
		return err
	}
	if err = checkK(k, len(z)); err != nil {
		return err
	}
	if err = firstError(checkFinite("v", v), checkMinLen("x", len(x), len(z)), checkMinLen("y", len(y), len(z))); err != nil {
		return err
	}
	for i, zi := range z {
		if zi > 0 && mulAdd(k[i]-1, v, 1) <= 0 {
			return &InvalidInputError{"v", "1 + V (K - 1) must be positive for positive feed entries"}
		}
	}
	for i, zi := range z {
		var xi T
		if zi > 0 {
			xi = (zi / sum) / mulAdd(k[i]-1, v, 1)
		}
		x[i], err = value(xi)
		if err != nil {
			return err
		}
		var ey error
		y[i], ey = value(k[i] * x[i])
		if ey != nil {
			return ey
		}
	}
	return nil
}
