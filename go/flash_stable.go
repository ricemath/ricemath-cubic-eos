package cubiceos

import "math"

// FlashStableWork returns the scratch entries that PtFlashStable needs for n components: n*n+12*n.
func FlashStableWork(n int) int { return n*n + 12*n }

func stableNorm[T Float](r []T) T {
	var a T
	for _, b := range r {
		if abs(b) > a {
			a = abs(b)
		}
	}
	return a
}

// stableEvaluate fills r with ln phi(L) - ln phi(V) - u for the split that K = exp(u) gives.
func stableEvaluate[T Float](mix *Mixture[T], z []T, t, p T, u, r, work, x, y []T) (Flash[T], error) {
	n := mix.Count()
	mw, k, pl, pv := work[:3*n], work[3*n:4*n], work[4*n:5*n], work[5*n:6*n]
	for i, ui := range u {
		var err error
		if k[i], err = value(exp(ui)); err != nil {
			return Flash[T]{}, err
		}
	}
	v, err := RachfordRice(z, k)
	if err != nil {
		return Flash[T]{}, err
	}
	if compositionErr := PhaseCompositions(z, k, v, x, y); compositionErr != nil {
		return Flash[T]{}, compositionErr
	}
	lp, err := MixtureParams(mix, x, t, mw)
	if err != nil {
		return Flash[T]{}, err
	}
	l := lp.Reduced(t, p)
	zl, err := ZPhase(mix.Family(), l.A, l.B, PhaseLiquid)
	if err != nil {
		return Flash[T]{}, err
	}
	vp, err := MixtureParams(mix, y, t, mw)
	if err != nil {
		return Flash[T]{}, err
	}
	vr := vp.Reduced(t, p)
	zv, err := ZPhase(mix.Family(), vr.A, vr.B, PhaseVapor)
	if err != nil {
		return Flash[T]{}, err
	}
	if fugacityErr := firstError(LnPhi(mix, x, t, p, zl, mw, pl), LnPhi(mix, y, t, p, zv, mw, pv)); fugacityErr != nil {
		return Flash[T]{}, fugacityErr
	}
	for i := range r {
		if r[i], err = value(T(pl[i]-pv[i]) - u[i]); err != nil {
			return Flash[T]{}, err
		}
	}
	return Flash[T]{Phase: FlashPhaseTwoPhase, V: v, ZLiquid: zl, ZVapor: zv}, nil
}

// stableSolve solves a*x = b by partial pivoting; b receives x. It reports false for a singular system.
func stableSolve[T Float](a, b, pivot []T) bool {
	n := len(b)
	for i := range n {
		row, best := i, abs(a[i*n+i])
		for c := i + 1; c < n; c++ {
			if v := abs(a[c*n+i]); best <= v || isNaN(best) || isNaN(v) {
				row, best = c, v
			}
		}
		for j := range n {
			a[i*n+j], a[row*n+j] = a[row*n+j], a[i*n+j]
		}
		b[i], b[row] = b[row], b[i]
		copy(pivot, a[i*n:i*n+n])
		diagonal := pivot[i]
		if diagonal == 0 || !isFinite(diagonal) {
			return false
		}
		for c := i + 1; c < n; c++ {
			ratio := a[c*n+i] / diagonal
			for j := i; j < n; j++ {
				a[c*n+j] -= T(ratio * pivot[j])
			}
			b[c] -= T(ratio * b[i])
		}
	}
	for i := n - 1; i >= 0; i-- {
		var tail T
		for j := i + 1; j < n; j++ {
			tail = T(tail) + T(a[i*n+j]*b[j])
		}
		v := (b[i] - tail) / a[i*n+i]
		if !isFinite(v) {
			return false
		}
		b[i] = v
	}
	return true
}

type stableScratch[T Float] struct{ candidate, trialR, eval, x, y []T }

func stableNewton[T Float](mix *Mixture[T], z []T, t, p T, u, r, a, step, prev []T, s stableScratch[T]) {
	n := len(u)
	for j := range n {
		copy(s.candidate, u)
		h := sqrt(epsilon[T]()) * (1 + abs(u[j]))
		s.candidate[j] += h
		if _, err := stableEvaluate(mix, z, t, p, s.candidate, s.trialR, s.eval, s.x, s.y); err != nil {
			return
		}
		for i := range n {
			a[i*n+j] = (s.trialR[i] - r[i]) / h
		}
	}
	for i, ri := range r {
		step[i] = -ri
	}
	if !stableSolve(a, step, prev) {
		copy(step, r)
	}
}

func stableSearch[T Float](mix *Mixture[T], z []T, t, p T, u, r, step []T, s stableScratch[T]) error {
	size := stableNorm(r)
	for _, accelerated := range []bool{true, false} {
		for damping := T(1); damping >= epsilon[T](); damping /= 2 {
			for i := range u {
				d := choose(accelerated, step[i], r[i])
				s.candidate[i] = u[i] + T(damping*d)
			}
			trial, err := stableEvaluate(mix, z, t, p, s.candidate, s.trialR, s.eval, s.x, s.y)
			if err == nil && stableNorm(s.trialR) < size && trial.V > 0 && trial.V < 1 {
				copy(u, s.candidate)
				return nil
			}
		}
	}
	return &NoConvergenceError{"stable flash line search failed"}
}

func stableInitial[T Float](mix *Mixture[T], z []T, t, p, distance T, u, seed, work, trial []T) error {
	fp, err := MixtureParams(mix, z, t, work)
	if err != nil {
		return err
	}
	feed := fp.Reduced(t, p)
	tp, err := MixtureParams(mix, trial, t, work)
	if err != nil {
		return err
	}
	tr := tp.Reduced(t, p)
	feedRoot, err := ZPhase(mix.Family(), feed.A, feed.B, PhaseStable)
	if err != nil {
		return err
	}
	trialRoot, err := ZPhase(mix.Family(), tr.A, tr.B, PhaseStable)
	if err != nil {
		return err
	}
	sign := T(1)
	if trialRoot < feedRoot {
		sign = -1
	}
	var sum T
	for _, v := range z {
		sum += v
	}
	for i := range u {
		if u[i], err = WilsonLnK(&mix.comps[i], t, p); err != nil {
			return err
		}
	}
	for i := range seed {
		seed[i] = 0
		if z[i] > 0 {
			seed[i] = sign * ln(T(trial[i]*(1-distance))/(z[i]/sum))
		}
	}
	return nil
}

func stableSplit[T Float](mix *Mixture[T], z []T, t, p, distance T, work, x, y []T) (Flash[T], error) {
	n := mix.Count()
	a, rest := work[:n*n], work[n*n:]
	u, r, prev, candidate, trialR, step, eval := rest[:n], rest[n:2*n], rest[2*n:3*n], rest[3*n:4*n], rest[4*n:5*n], rest[5*n:6*n], rest[6*n:]
	s := stableScratch[T]{candidate, trialR, eval, x, y}
	if err := stableInitial(mix, z, t, p, distance, u, step, eval, x); err != nil {
		return Flash[T]{}, err
	}
	if f, err := stableEvaluate(mix, z, t, p, u, r, eval, x, y); err != nil || f.V <= 0 || f.V >= 1 || isNaN(f.V) {
		copy(u, step)
	}
	clear(prev)
	tol := 4096 * epsilon[T]()
	for iterations := uint32(1); iterations <= 500; iterations++ {
		state, err := stableEvaluate(mix, z, t, p, u, r, eval, x, y)
		if err != nil {
			return Flash[T]{}, err
		}
		size := stableNorm(r)
		if size <= tol && state.V > 0 && state.V < 1 {
			state.Iterations = iterations
			return state, nil
		}
		var denominator, dot T
		for i := range prev {
			denominator = T(denominator) + T(prev[i]*prev[i])
			dot = T(dot) + T(r[i]*prev[i])
		}
		scale, lambda := T(1), T(0)
		if denominator > 0 {
			lambda = dot / denominator
		}
		if lambda > 0 && lambda < 1 {
			scale = 1 / (1 - lambda)
		}
		for i, ri := range r {
			step[i] = ri * scale
		}
		if size < sqrt(sqrt(epsilon[T]())) {
			stableNewton(mix, z, t, p, u, r, a, step, prev, s)
		}
		copy(prev, r)
		if err := stableSearch(mix, z, t, p, u, r, step, s); err != nil {
			return Flash[T]{}, err
		}
	}
	return Flash[T]{}, &NoConvergenceError{"stable PT flash exceeded 500 steps"}
}

// PtFlashStable is a stability-screened isothermal flash at t in K and p in Pa. z has n finite amounts
// >= 0 with a positive sum. work needs FlashStableWork(n) entries; x and y need n entries and receive
// the normalized phase compositions. If the stability test of StabilityTest is not negative, the result
// is FlashPhaseSingle with V = NaN and the stable feed root. Else a safeguarded accelerated substitution
// with Newton steps solves the split (budget 4096 eps, 500 steps).
// InvalidInputError names z, t, p, work, x or y in that order; component errors pass on;
// NoValueError marks nonfinite arithmetic; NoConvergenceError marks a failed stability test,
// a failed line search or more than 500 steps. The outputs are unspecified on error.
func PtFlashStable[T Float](mix *Mixture[T], z []T, t, p T, work, x, y []T) (Flash[T], error) {
	n := mix.Count()
	sum, err := checkFractions("z", z, n)
	err = firstError(err, checkPositive("t", t), checkPositive("p", p), checkMinLen("work", len(work), FlashStableWork(n)),
		checkMinLen("x", len(x), n), checkMinLen("y", len(y), n))
	if err != nil {
		return Flash[T]{}, err
	}
	x, y, work = x[:n], y[:n], work[:FlashStableWork(n)]
	distance, err := StabilityTest(mix, z, t, p, work[:6*n], x)
	if err != nil {
		return Flash[T]{}, err
	}
	if distance >= 0 {
		fp, err := MixtureParams(mix, z, t, work[:6*n])
		if err != nil {
			return Flash[T]{}, err
		}
		feed := fp.Reduced(t, p)
		root, err := ZPhase(mix.Family(), feed.A, feed.B, PhaseStable)
		if err != nil {
			return Flash[T]{}, err
		}
		for i, zi := range z {
			x[i] = zi / sum
			y[i] = x[i]
		}
		return Flash[T]{FlashPhaseSingle, fromF64[T](math.NaN()), root, root, 0}, nil
	}
	return stableSplit(mix, z, t, p, distance, work, x, y)
}
