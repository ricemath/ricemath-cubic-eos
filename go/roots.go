package cubiceos

import "slices"

// Roots holds dimensionless real cubic roots Z>B in ascending order.
// Count is 1..3; unused entries of Z are zero. ZRoots reports construction errors.
type Roots[T Float] struct {
	Count int
	Z     [3]T
}

// ZRoots solves Z^3+c2 Z^2+c1 Z+c0=0 for dimensionless real Z>B.
// InvalidInputError checks finite a>=0, then finite b>0; NoValueError means
// nonfinite roots or no root greater than B. Backward deflation preserves small roots.
func ZRoots[T Float](family Family, a, b T) (Roots[T], error) {
	var roots Roots[T]
	if err := badInput(!isFinite(a) || a < 0, "a", "must be finite and at least 0"); err != nil {
		return roots, err
	}
	if err := checkPositive("b", b); err != nil {
		return roots, err
	}
	d1, d2 := deltas[T](family)
	u, w := d1+d2, d1*d2
	c2 := T((u-1)*b) - 1
	c1 := (a + T(w*b*b)) - T(u*b*(b+1))
	c0 := -(T(a*b) + T(w*b*b*(b+1)))
	z1, err := value(polishRoot(largestRoot(c2, c1, c0), c2, c1, c0))
	if err != nil {
		return roots, err
	}
	e1, e0 := c2, c1
	if z1 != 0 {
		e0 = -c0 / z1
		e1 = (e0 - c1) / z1
	}
	candidates := [3]T{z1, 0, 0}
	d := T(e1*e1) - T(4*e0)
	if d >= 0 {
		sd := sqrt(d)
		if e1 < 0 {
			sd = -sd
		}
		qq := -(e1 + sd) / 2
		var other T
		if qq != 0 {
			other = e0 / qq
		}
		candidates = [3]T{z1, polishRoot(qq, c2, c1, c0), polishRoot(other, c2, c1, c0)}
	}
	slices.Sort(candidates[:])
	for _, z := range candidates {
		if z > b {
			z, err = value(z)
			if err != nil {
				return Roots[T]{}, err
			}
			roots.Z[roots.Count] = z
			roots.Count++
		}
	}
	if roots.Count == 0 {
		return roots, &NoValueError{"no real root greater than B"}
	}
	return roots, nil
}

func largestRoot[T Float](c2, c1, c0 T) T {
	c23 := c2 / 3
	p := c1 - T(c2*c23)
	q := (T(2*c23*c23*c23) - T(c23*c1)) + c0
	h, p3 := q/2, p/3
	disc := T(h*h) + T(p3*p3*p3)
	var t T
	if disc > 0 {
		sd := sqrt(disc)
		w3 := cbrt(-h + sd)
		if h >= 0 {
			w3 = cbrt(-h - sd)
		}
		if w3 != 0 {
			t = w3 - p3/w3
		}
	} else {
		r := sqrt(-p3)
		if r != 0 {
			arg := -h / (r * r * r)
			arg = max(T(-1), min(T(1), arg))
			t = 2 * r * cos(acos(arg)/3)
		}
	}
	return t - c23
}

func polishRoot[T Float](z, c2, c1, c0 T) T {
	for range 4 {
		f := T(T(T(T(z+c2)*z)+c1)*z) + c0
		derivative := T(T(T(3*z)+T(2*c2))*z) + c1
		if derivative == 0 {
			break
		}
		step := f / derivative
		z -= step
		if abs(step) <= epsilon[T]()*abs(z) {
			break
		}
	}
	return z
}

// ZPhase selects the dimensionless liquid, vapor, or stable root Z>B.
// Stable minimizes (Z-1)-ln(Z-B)-(A/B)L, choosing the first on a tie.
// Errors match ZRoots; NoValueError also reports nonfinite Gibbs energy.
func ZPhase[T Float](family Family, a, b T, phase Phase) (T, error) {
	roots, err := ZRoots(family, a, b)
	if err != nil {
		return 0, err
	}
	chosen := roots.Z[0]
	if phase == PhaseVapor {
		return value(roots.Z[roots.Count-1])
	}
	if phase == PhaseStable {
		r := Reduced[T]{a, b}
		gibbs := func(z T) (T, error) { return value(((z - 1) - r.LnZMinusB(z)) - T((a/b)*r.LogTerm(family, z))) }
		best, err := gibbs(chosen)
		if err != nil {
			return 0, err
		}
		for _, z := range roots.Z[1:roots.Count] {
			g, err := gibbs(z)
			if err != nil {
				return 0, err
			}
			if g < best {
				chosen, best = z, g
			}
		}
	}
	return value(chosen)
}
