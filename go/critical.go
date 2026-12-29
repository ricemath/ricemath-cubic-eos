package cubiceos

import "math"

// CriticalResult is the critical point of a feed: t in K, p in Pa, v in m^3/mol of one mole of feed.
type CriticalResult[T Float] struct{ T, P, V T }

// CriticalWorkSize gives the work entries that CriticalPoint and CriticalPointFrom need for n
// components. Overflow gives the largest int.
func CriticalWorkSize(n int) int {
	if n < 0 || n > math.MaxInt32 {
		return math.MaxInt
	}
	return n*(mixWork+7) + 2*n*n
}

func criticalFailed() error {
	return &NoConvergenceError{"the critical point iteration did not converge"}
}

type critWork[T Float] struct{ mw, z, nv, xs, m0, mp, mm, u, s, vecs []T }

func splitCritical[T Float](work []T, n int) (*critWork[T], error) {
	if err := checkMinLen("work", len(work), CriticalWorkSize(n)); err != nil {
		return nil, err
	}
	w := &critWork[T]{}
	rest := work
	for _, p := range []struct {
		dst *[]T
		len int
	}{{&w.mw, mixWork * n}, {&w.z, n}, {&w.nv, n}, {&w.xs, n}, {&w.m0, n}, {&w.mp, n}, {&w.mm, n}, {&w.u, n}, {&w.s, n * n}, {&w.vecs, n * n}} {
		*p.dst, rest = rest[:p.len:p.len], rest[p.len:]
	}
	return w, nil
}

func biggerOf[T Float](a, b T) T { return choose(b > a, b, a) }

// chem writes ln(phi_i x_i P) at fixed total volume for the amounts nv.
func chem[T Float](mix *Mixture[T], nv []T, t, vol T, xs, mw, out []T) error {
	var tot T
	for _, v := range nv {
		tot += v
	}
	for i, v := range nv {
		xs[i] = v / tot
	}
	vm := vol / tot
	p := fromF64[T](GasConstant) * t / vm
	if err := LnPhi(mix, xs, t, p, 1, mw, out); err != nil {
		return err
	}
	lp := ln(p)
	for i := range out[:len(xs)] {
		v, err := value(out[i] + ln(xs[i]) + lp)
		if err != nil {
			return err
		}
		out[i] = v
	}
	return nil
}

// jacobi rotates the symmetric a to diagonal; the columns of v are the eigenvectors.
func jacobi[T Float](a, v []T, n int) {
	for i := range v {
		v[i] = 0
	}
	for i := 0; i < n; i++ {
		v[i*n+i] = 1
	}
	for sweep := 0; sweep < 64; sweep++ {
		var off T
		for p := 0; p < n; p++ {
			for q := p + 1; q < n; q++ {
				off += abs(a[p*n+q])
			}
		}
		if off <= epsilon[T]()*epsilon[T]() {
			return
		}
		for p := 0; p < n; p++ {
			for q := p + 1; q < n; q++ {
				apq := a[p*n+q]
				if apq == 0 {
					continue
				}
				theta := (a[q*n+q] - a[p*n+p]) / (apq + apq)
				sign := choose[T](theta < 0, -1, 1)
				t := sign / (abs(theta) + sqrt(theta*theta+1))
				c := 1 / sqrt(t*t+1)
				s := t * c
				for _, m := range [][]T{a, v} {
					for k := 0; k < n; k++ {
						kp, kq := m[k*n+p], m[k*n+q]
						m[k*n+p] = c*kp - s*kq
						m[k*n+q] = s*kp + c*kq
					}
				}
				for k := 0; k < n; k++ {
					pk, qk := a[p*n+k], a[q*n+k]
					a[p*n+k] = c*pk - s*qk
					a[q*n+k] = s*pk + c*qk
				}
			}
		}
	}
}

// criticalResiduals gives the smallest eigenvalue of the scaled Hessian and the cubic form along it.
func criticalResiduals[T Float](mix *Mixture[T], t, vol T, w *critWork[T]) (eig, cub T, failure error) {
	n := len(w.z)
	h0 := cbrt(epsilon[T]())
	chemAt := func(dst []T) error { return chem(mix, w.nv, t, vol, w.xs, w.mw, dst) }
	for j := 0; j < n; j++ {
		zj := w.z[j]
		h := h0 * zj
		copy(w.nv, w.z)
		w.nv[j] = zj + h
		if err := chemAt(w.mp); err != nil {
			return 0, 0, err
		}
		w.nv[j] = zj - h
		if err := chemAt(w.mm); err != nil {
			return 0, 0, err
		}
		for i := 0; i < n; i++ {
			w.s[i*n+j] = (w.mp[i] - w.mm[i]) / (h + h)
		}
	}
	for i := 0; i < n; i++ {
		for j := i; j < n; j++ {
			v := (w.s[i*n+j] + w.s[j*n+i]) * 0.5 * sqrt(w.z[i]*w.z[j])
			w.s[i*n+j], w.s[j*n+i] = v, v
		}
	}
	return criticalCubic(mix, t, vol, w)
}

// criticalCubic diagonalises the scaled Hessian in w.s and gives its smallest eigenvalue and the
// cubic form along the matching eigenvector.
func criticalCubic[T Float](mix *Mixture[T], t, vol T, w *critWork[T]) (eig, cub T, failure error) {
	n := len(w.z)
	chemAt := func(dst []T) error { return chem(mix, w.nv, t, vol, w.xs, w.mw, dst) }
	jacobi(w.s, w.vecs, n)
	k := 0
	for i := 1; i < n; i++ {
		if w.s[i*n+i] < w.s[k*n+k] {
			k = i
		}
	}
	lambda := w.s[k*n+k]
	bigRel, bigSign := T(0), T(1)
	for i := 0; i < n; i++ {
		u := w.vecs[i*n+k] * sqrt(w.z[i])
		w.u[i] = u
		if rel := abs(u / w.z[i]); rel > bigRel {
			bigRel, bigSign = rel, choose[T](u < 0, -1, 1)
		}
	}
	scale := bigSign / bigRel
	for i := range w.u {
		w.u[i] *= scale
	}
	eps := sqrt(sqrt(epsilon[T]()))
	for _, side := range []struct {
		sign T
		dst  []T
	}{{1, w.mp}, {-1, w.mm}} {
		for i := range w.nv {
			w.nv[i] = w.z[i] + side.sign*eps*w.u[i]
		}
		if err := chemAt(side.dst); err != nil {
			return 0, 0, err
		}
	}
	copy(w.nv, w.z)
	if err := chemAt(w.m0); err != nil {
		return 0, 0, err
	}
	var cubic T
	for i := 0; i < n; i++ {
		second := w.mp[i] - (w.m0[i] + w.m0[i]) + w.mm[i]
		cubic += w.u[i] * second / (eps * eps)
	}
	l, err := value(lambda)
	if err != nil {
		return 0, 0, err
	}
	c, err := value(cubic)
	return l, c, err
}

// jacobian2 gives the forward-difference Jacobian of res at x.
func jacobian2[T Float](res func([2]T) (T, T, error), x [2]T, f1, f2, h T) (j11, j12, j21, j22 T, err error) {
	a1, a2, err := res([2]T{x[0] + h, x[1]})
	if err != nil {
		return 0, 0, 0, 0, err
	}
	b1, b2, err := res([2]T{x[0], x[1] + h})
	if err != nil {
		return 0, 0, 0, 0, err
	}
	return (a1 - f1) / h, (b1 - f1) / h, (a2 - f2) / h, (b2 - f2) / h, nil
}

func newtonCritical[T Float](mix *Mixture[T], x *[2]T, w *critWork[T]) error {
	res := func(x [2]T) (T, T, error) { return criticalResiduals(mix, exp(x[0]), exp(x[1]), w) }
	f1, f2, err := res(*x)
	if err != nil {
		return err
	}
	floor := sqrt(epsilon[T]())
	s1, s2 := biggerOf(abs(f1), floor), biggerOf(abs(f2), floor)
	merit := func(a, b T) T { return abs(a)/s1 + abs(b)/s2 }
	h := sqrt(sqrt(epsilon[T]()))
	tol := cbrt(epsilon[T]())
	const limit = 0.1
	for iter := 0; iter < 200; iter++ {
		j11, j12, j21, j22, err := jacobian2(res, *x, f1, f2, h)
		if err != nil {
			return err
		}
		det := j11*j22 - j12*j21
		if det == 0 || !isFinite(det) {
			return criticalFailed()
		}
		d := [2]T{-(j22*f1 - j12*f2) / det, -(j11*f2 - j21*f1) / det}
		size := biggerOf(abs(d[0]), abs(d[1]))
		if !isFinite(size) {
			return criticalFailed()
		}
		if size <= tol {
			x[0] += d[0]
			x[1] += d[1]
			return nil
		}
		if size > limit {
			d = [2]T{d[0] * limit / size, d[1] * limit / size}
		}
		scale, accepted := T(1), false
		for try := 0; try < 12 && !accepted; try++ {
			trial := [2]T{x[0] + scale*d[0], x[1] + scale*d[1]}
			if g1, g2, err := res(trial); err == nil && merit(g1, g2) < merit(f1, f2) {
				*x, f1, f2, accepted = trial, g1, g2, true
			}
			scale *= 0.5
		}
		if !accepted {
			return criticalFailed()
		}
	}
	return criticalFailed()
}

// CriticalPoint solves for the critical point of the feed z from a default guess: the weighted
// critical temperature of the components and 3.9 b of the feed for the volume. work needs
// CriticalWorkSize(n) entries. Errors are those of CriticalPointFrom.
func CriticalPoint[T Float](mix *Mixture[T], z, work []T) (CriticalResult[T], error) {
	n := mix.Count()
	sum, err := checkFractions("z", z, n)
	if err == nil {
		err = checkMinLen("work", len(work), CriticalWorkSize(n))
	}
	if err != nil {
		return CriticalResult[T]{}, err
	}
	var t0 T
	for i, c := range mix.Components() {
		t0 += c.Tc * z[i] / sum
	}
	params, err := MixtureParams(mix, z, t0, work)
	if err != nil {
		return CriticalResult[T]{}, err
	}
	return CriticalPointFrom(mix, z, t0, fromF64[T](3.9)*params.B, work)
}

// CriticalPointFrom solves for the critical point of the feed z (n finite positive amounts,
// normalized inside) from the guess (t0 in K, v0 in m^3/mol). A damped Newton method on
// (ln T, ln V) solves lambda_min = 0 and the cubic condition; accuracy is about sqrt(eps)
// relative. InvalidInputError names z, guess or work; a failed iteration is NoConvergenceError.
func CriticalPointFrom[T Float](mix *Mixture[T], z []T, t0, v0 T, work []T) (CriticalResult[T], error) {
	n := mix.Count()
	sum, err := checkFractions("z", z, n)
	if err != nil {
		return CriticalResult[T]{}, err
	}
	for _, v := range z {
		if v <= 0 {
			return CriticalResult[T]{}, &InvalidInputError{"z", "critical point needs positive amounts"}
		}
	}
	if guessErr := firstError(checkPositive("guess", t0), checkPositive("guess", v0)); guessErr != nil {
		return CriticalResult[T]{}, guessErr
	}
	w, err := splitCritical(work, n)
	if err != nil {
		return CriticalResult[T]{}, err
	}
	for i, v := range z {
		w.z[i] = v / sum
	}
	x := [2]T{ln(t0), ln(v0)}
	if newtonErr := newtonCritical(mix, &x, w); newtonErr != nil {
		return CriticalResult[T]{}, newtonErr
	}
	t, v := exp(x[0]), exp(x[1])
	p, err := Pressure(mix, w.z, t, v, w.mw)
	if err != nil {
		return CriticalResult[T]{}, err
	}
	return CriticalResult[T]{t, p, v}, nil
}
