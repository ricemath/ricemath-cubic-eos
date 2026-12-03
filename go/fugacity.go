package cubiceos

import "math"

const mixWork = 3

// SaturationWork is the scratch length per component for BubblePressure and DewPressure.
const SaturationWork = mixWork + 3

func maxValue[T Float]() T { return fromF64[T](choose(is32[T](), math.MaxFloat32, math.MaxFloat64)) }

// LnPhi writes ln phi_i = (b_i q - ln(Z-B)) - (A/B)(2 sum_j x_j a_ij/a - b_i) L, with
// q = B/(Z-B) - A Z/((Z+d1 B)(Z+d2 B)) and x normalized, for any dimensionless z > B.
// t is in K, p in Pa; work needs 3*n entries and out n; out holds natural logarithms.
// InvalidInputError names x, t, p, z, work, out in that order; mixture errors pass on; then
// z <= B gives z. NoValueError means a nonfinite coefficient.
func LnPhi[T Float](mix *Mixture[T], x []T, t, p, z T, work, out []T) error {
	n := mix.Count()
	_, err := checkFractions("x", x, n)
	if err = firstError(err, checkPositive("t", t), checkPositive("p", p), checkPositive("z", z),
		checkMinLen("work", len(work), mixWork*n), checkMinLen("out", len(out), n)); err != nil {
		return err
	}
	params, err := MixtureParams(mix, x, t, work)
	if err != nil {
		return err
	}
	r := params.Reduced(t, p)
	if z <= r.B {
		return &InvalidInputError{"z", "must be greater than B"}
	}
	f := mix.Family()
	d1, d2 := deltas[T](f)
	l, lzb := r.LogTerm(f, z), r.LnZMinusB(z)
	q := T(r.B/(z-r.B)) - (r.A*z)/(T(z+T(d1*r.B))*T(z+T(d2*r.B)))
	ab, sxa := r.A/r.B, work[2*n:3*n]
	for i, c := range mix.Components() {
		b, err := PureB(f, &c)
		if err != nil {
			return err
		}
		bi := b / params.B
		if out[i], err = value(T(T(bi*q)-lzb) - T(T(ab*(T(2*sxa[i])/params.A-bi))*l)); err != nil {
			return err
		}
	}
	return nil
}

func stablePhi[T Float](mix *Mixture[T], x []T, t, p T, work, out []T) error {
	params, err := MixtureParams(mix, x, t, work)
	if err != nil {
		return err
	}
	r := params.Reduced(t, p)
	root, err := ZPhase(mix.Family(), r.A, r.B, PhaseStable)
	if err != nil {
		return err
	}
	return LnPhi(mix, x, t, p, root, work, out)
}

func feedPotential[T Float](z []T, sum T, d []T) {
	for i, zi := range z {
		d[i] = choose(zi > 0, ln(zi/sum)+d[i], 0)
	}
}

// TangentPlaneDistance returns sum_i x_i (ln x_i + ln phi_i(w) - d_i) for normalized trial w
// from normalized feed z, with d_i = ln z_i + ln phi_i(z); both phases use the root of least
// residual Gibbs energy. Zero trial fractions add zero; a positive trial fraction absent
// from the feed gives NoValueError. t is in K, p in Pa; work needs 5*n entries.
// InvalidInputError names z, w, t, p, work in that order; mixture errors pass on.
func TangentPlaneDistance[T Float](mix *Mixture[T], z, w []T, t, p T, work []T) (T, error) {
	n := mix.Count()
	sz, ez := checkFractions("z", z, n)
	sw, ew := checkFractions("w", w, n)
	if err := firstError(ez, ew, checkPositive("t", t), checkPositive("p", p), checkMinLen("work", len(work), 5*n)); err != nil {
		return 0, err
	}
	scratch, d, phi := work[:3*n], work[3*n:4*n], work[4*n:5*n]
	if err := stablePhi(mix, z, t, p, scratch, d); err != nil {
		return 0, err
	}
	feedPotential(z, sz, d)
	if err := stablePhi(mix, w, t, p, scratch, phi); err != nil {
		return 0, err
	}
	var distance T
	for i, wi := range w {
		if wi <= 0 {
			continue
		}
		if z[i] <= 0 {
			return 0, &NoValueError{"trial outside feed support"}
		}
		x := wi / sw
		distance += T(x * (ln(x) + phi[i] - d[i]))
	}
	return value(distance)
}

// stabilitySubstitute does one step ln W = d - ln phi and returns the largest log change.
func stabilitySubstitute[T Float](z, d, amount, phi []T) (T, error) {
	var delta T
	for i, zi := range z {
		if zi <= 0 {
			continue
		}
		next := d[i] - phi[i]
		delta = max(delta, abs(next-ln(amount[i])))
		v, err := value(exp(next))
		if err != nil {
			return 0, err
		}
		if amount[i] = v; v <= 0 {
			return 0, &NoValueError{"trial amount underflow"}
		}
	}
	return delta, nil
}

func stabilityDistance[T Float](z, d, amount, phi []T) (T, error) {
	var sz, trivial T
	for _, v := range z {
		sz += v
	}
	tm := T(1)
	for i, zi := range z {
		if zi > 0 {
			wi := amount[i]
			ratio := ln(wi / (zi / sz))
			trivial += T(ratio * ratio)
			tm += T(wi * (ln(wi) + phi[i] - d[i] - 1))
		}
	}
	if trivial < fromF64[T](1e-6) {
		return 0, nil
	}
	return value(tm)
}

func stabilityTrial[T Float](mix *Mixture[T], z, d []T, t, p T, work []T) (T, error) {
	n := mix.Count()
	scratch, amount, phi := work[:3*n], work[3*n:4*n], work[4*n:5*n]
	tol := fromF64[T](choose(is32[T](), 1e-5, 1e-10))
	for range 500 {
		if err := stablePhi(mix, amount, t, p, scratch, phi); err != nil {
			return 0, err
		}
		delta, err := stabilitySubstitute(z, d, amount, phi)
		if err != nil {
			return 0, err
		}
		if delta <= tol {
			if err := stablePhi(mix, amount, t, p, scratch, phi); err != nil {
				return 0, err
			}
			return stabilityDistance(z, d, amount, phi)
		}
	}
	return 0, &NoConvergenceError{"stability trial exceeded 500 steps"}
}

// StabilityTest returns the smaller modified tangent-plane distance of two Wilson trials,
// z K (vapor-like) and z / K (liquid-like), with ln W = d - ln phi substitution that stops at
// a largest log change of 1e-10 (float64) or 1e-5 (float32) within 500 steps. A trial that
// returns to the feed (squared log-ratio norm below 1e-6) gives 0. A negative result means the
// feed is unstable. out receives the normalized trial, or the normalized feed for a trivial
// trial. t is in K, p in Pa; work needs 6*n entries, out n. InvalidInputError names z, t, p,
// work, out in that order; mixture errors pass on; NoValueError means a nonfinite or
// underflowed amount; NoConvergenceError means a trial exceeded 500 steps.
func StabilityTest[T Float](mix *Mixture[T], z []T, t, p T, work, out []T) (T, error) {
	n := mix.Count()
	sz, err := checkFractions("z", z, n)
	if err = firstError(err, checkPositive("t", t), checkPositive("p", p),
		checkMinLen("work", len(work), 6*n), checkMinLen("out", len(out), n)); err != nil {
		return 0, err
	}
	d, trial := work[:n], work[n:]
	if err := stablePhi(mix, z, t, p, trial[:3*n], d); err != nil {
		return 0, err
	}
	feedPotential(z, sz, d)
	best, amount := maxValue[T](), trial[3*n:4*n]
	for _, vapor := range []bool{true, false} {
		for i, c := range mix.Components() {
			k, err := WilsonK(&c, t, p)
			if err != nil {
				return 0, err
			}
			if amount[i], err = value(choose(vapor, (z[i]/sz)*k, (z[i]/sz)/k)); err != nil {
				return 0, err
			}
		}
		tm, err := stabilityTrial(mix, z, d, t, p, trial)
		if err != nil {
			return 0, err
		}
		if tm < best {
			best = tm
			var sum T
			for _, v := range amount {
				sum += v
			}
			for i := range z {
				out[i] = choose(tm == 0, z[i]/sz, amount[i]/sum)
			}
		}
	}
	return best, nil
}

// phaseRoots returns the liquid and vapor roots of the cubic; they are equal for one root.
func phaseRoots[T Float](f Family, a, b T) (T, T, error) {
	roots, err := ZRoots(f, a, b)
	if err != nil {
		return 0, 0, err
	}
	if roots.Count < 1 {
		return 0, 0, &NoValueError{"missing liquid root"}
	}
	return roots.Z[0], roots.Z[roots.Count-1], nil
}

type saturation[T Float] struct {
	family                Family
	a, b, rt, xc, lo, hi  T
	lp                    T
}

func newSaturation[T Float](f Family, c *Component[T], t T) (*saturation[T], error) {
	if err := firstError(checkComponent(c), checkPositive("t", t)); err != nil {
		return nil, err
	}
	if t >= c.Tc {
		return nil, &NoValueError{"saturation requires t < tc"}
	}
	a, err := PureA(f, c, t)
	if err != nil {
		return nil, err
	}
	b, err := PureB(f, c)
	if err != nil {
		return nil, err
	}
	ob := OmegaB[T](f)
	d1, d2 := deltas[T](f)
	s := &saturation[T]{family: f, a: a, b: b, rt: fromF64[T](GasConstant) * t}
	s.xc = (1 - T((d1+d2-1)*ob)) / (fromF64[T](3) * ob)
	s.hi = ln(c.Pc)
	s.lo = s.hi - T(ln(maxValue[T]())*0.5)
	w, err := WilsonPressure(c, t)
	if err != nil {
		return nil, err
	}
	if s.lp = ln(w); !isFinite(s.lp) || s.lp <= s.lo || s.lp >= s.hi {
		s.lp = (s.lo + s.hi) * 0.5
	}
	return s, nil
}

// step runs one iteration; done is true when p is the converged pressure.
func (s *saturation[T]) step() (p T, done bool, err error) {
	p = exp(s.lp)
	r := Reduced[T]{s.a * p / (s.rt * s.rt), s.b * p / s.rt}
	if !(isFinite(r.A) && isFinite(r.B) && r.B > 0) {
		return 0, false, &NoValueError{"saturation parameters not representable"}
	}
	zl, zv, err := phaseRoots(s.family, r.A, r.B)
	if err != nil {
		return 0, false, err
	}
	if zv <= zl {
		if zl/r.B > s.xc {
			s.lo = s.lp
		} else {
			s.hi = s.lp
		}
		s.lp = (s.lo + s.hi) * 0.5
		return p, false, nil
	}
	phi := func(z T) T { return ((z - 1) - r.LnZMinusB(z)) - T((r.A/r.B)*r.LogTerm(s.family, z)) }
	g, err := value(phi(zl) - phi(zv))
	if err != nil {
		return 0, false, err
	}
	step := g / (zl - zv)
	next := s.lp - step
	if abs(step) <= 4*epsilon[T]() || next == s.lp {
		return p, true, nil
	}
	if g > 0 {
		s.lo = s.lp
	} else {
		s.hi = s.lp
	}
	guarded := choose(next > s.lo && next < s.hi, next, (s.lo+s.hi)*0.5)
	if guarded == s.lp {
		return p, true, nil
	}
	s.lp = guarded
	return p, false, nil
}

// SaturationPressure returns the pure-component saturation pressure in Pa at t in K, where
// liquid and vapor fugacities are equal. Newton steps in ln p use d(g)/d(ln p) = Z_L - Z_V with
// a bisection guard. InvalidInputError names tc, pc, omega, then t; NoValueError means
// t >= tc or unrepresentable parameters; NoConvergenceError means no distinct phases or
// no convergence within 100 steps.
func SaturationPressure[T Float](f Family, c *Component[T], t T) (T, error) {
	s, err := newSaturation(f, c, t)
	if err != nil {
		return 0, err
	}
	for range 100 {
		p, done, err := s.step()
		if err != nil || done {
			return p, err
		}
	}
	return 0, &NoConvergenceError{"saturation pressure exceeded 100 steps"}
}

// SaturationZ returns [Z_L, Z_V] (dimensionless) at the saturation pressure for t in K.
// Errors are those of SaturationPressure.
func SaturationZ[T Float](f Family, c *Component[T], t T) ([2]T, error) {
	p, err := SaturationPressure(f, c, t)
	if err != nil {
		return [2]T{}, err
	}
	rt := fromF64[T](GasConstant) * t
	a, err := PureA(f, c, t)
	if err != nil {
		return [2]T{}, err
	}
	b, err := PureB(f, c)
	if err != nil {
		return [2]T{}, err
	}
	zl, zv, err := phaseRoots(f, a*p/(rt*rt), b*p/rt)
	return [2]T{zl, zv}, err
}

// saturationNewton returns the next temperature and whether t is converged, using the
// Clapeyron derivative of ln saturation pressure.
func saturationNewton[T Float](f Family, c *Component[T], t, target T) (next, residual T, done bool, err error) {
	ps, err := SaturationPressure(f, c, t)
	if err != nil {
		return 0, 0, false, err
	}
	a, err := PureA(f, c, t)
	if err != nil {
		return 0, 0, false, err
	}
	b, err := PureB(f, c)
	if err != nil {
		return 0, 0, false, err
	}
	rt := fromF64[T](GasConstant) * t
	r := Reduced[T]{a * ps / (rt * rt), b * ps / rt}
	zl, zv, err := phaseRoots(f, r.A, r.B)
	if err != nil {
		return 0, 0, false, err
	}
	da, err := PureDaDt(f, c, t)
	if err != nil {
		return 0, 0, false, err
	}
	attraction := (T(t*da) - a) / b
	dh := T(rt*(zv-zl)) + T(attraction*(r.LogTerm(f, zv)-r.LogTerm(f, zl)))
	residual = ln(ps) - target
	step := T(T(residual*rt)*t) * (zv - zl) / dh
	next = t - step
	return next, residual, abs(step) <= 4*epsilon[T]()*t || next == t, nil
}

// SaturationTemperature returns the pure-component saturation temperature in K at p in Pa.
// Bracketed Newton steps use the Clapeyron derivative of ln saturation pressure.
// InvalidInputError names tc, pc, omega, then p; NoValueError means p >= pc or
// unrepresentable parameters; pressure-solver errors pass on; NoConvergenceError means no
// convergence within 100 temperature steps.
func SaturationTemperature[T Float](f Family, c *Component[T], p T) (T, error) {
	if err := firstError(checkComponent(c), checkPositive("p", p)); err != nil {
		return 0, err
	}
	if p >= c.Pc {
		return 0, &NoValueError{"saturation requires p < pc"}
	}
	target := ln(p)
	lo, hi := T(0), c.Tc
	t := c.Tc / (1 - (target-ln(c.Pc))/(fromF64[T](5.373)*(1+c.Omega)))
	if !(t > lo && t < hi) {
		t = hi * 0.5
	}
	for range 100 {
		next, residual, done, err := saturationNewton(f, c, t, target)
		if err != nil {
			return 0, err
		}
		if done {
			return value(t)
		}
		if residual > 0 {
			hi = t
		} else {
			lo = t
		}
		t = choose(next > lo && next < hi, next, (lo+hi)*0.5)
	}
	return 0, &NoConvergenceError{"saturation temperature exceeded 100 steps"}
}

// BubblePressure returns the bubble pressure in Pa of liquid amounts x at t in K and writes
// the normalized incipient vapor into y. Wilson K values start up to 500 substitutions that
// stop when the sum, the ln K change and the equal-fugacity residual are below 64 eps.
// work needs SaturationWork*n entries, y n. InvalidInputError names x, t, work, y in that
// order; mixture errors pass on; NoValueError means a nonfinite result or, for two or more
// components, a trivial K; NoConvergenceError means no convergence in 500 steps.
func BubblePressure[T Float](mix *Mixture[T], x []T, t T, work, y []T) (T, error) {
	return mixPressure(mix, x, t, work, y, false)
}

// DewPressure returns the dew pressure in Pa of vapor amounts y at t in K and writes the
// normalized incipient liquid into x, as BubblePressure with 1/K. InvalidInputError names y,
// t, work, x in that order; other errors are those of BubblePressure.
func DewPressure[T Float](mix *Mixture[T], y []T, t T, work, x []T) (T, error) {
	return mixPressure(mix, y, t, work, x, true)
}

type mixSat[T Float] struct {
	mix                    *Mixture[T]
	feed, out              []T
	scratch, ks, fl, fv    []T
	total, t               T
	dew                    bool
}

// composition writes the normalized incipient phase from K and returns its raw sum.
func (m *mixSat[T]) composition() (T, error) {
	var sum T
	for i, f := range m.feed {
		w := f / m.total
		m.out[i] = choose(m.dew, w/m.ks[i], w*m.ks[i])
		sum += m.out[i]
	}
	for i := range m.out {
		v, err := value(m.out[i] / sum)
		if err != nil {
			return 0, err
		}
		m.out[i] = v
	}
	return sum, nil
}

func (m *mixSat[T]) potentials(p T) error {
	x, y := m.feed, m.out
	if m.dew {
		x, y = m.out, m.feed
	}
	for _, c := range []struct {
		fractions, phi []T
		phase          Phase
	}{{x, m.fl, PhaseLiquid}, {y, m.fv, PhaseVapor}} {
		params, err := MixtureParams(m.mix, c.fractions, m.t, m.scratch)
		if err != nil {
			return err
		}
		r := params.Reduced(m.t, p)
		z, err := ZPhase(m.mix.Family(), r.A, r.B, c.phase)
		if err != nil {
			return err
		}
		if err := LnPhi(m.mix, c.fractions, m.t, p, z, m.scratch, c.phi); err != nil {
			return err
		}
	}
	return nil
}

// update replaces K by the fugacity ratios and returns the new sum, the largest ln K change,
// the equal-fugacity residual and whether every ratio is near one.
func (m *mixSat[T]) update(norm T) (sum, change, residual T, trivial bool, err error) {
	trivial = true
	for i, f := range m.feed {
		log, err := value(m.fl[i] - m.fv[i])
		if err != nil {
			return 0, 0, 0, false, err
		}
		difference := log - ln(m.ks[i])
		residual = max(residual, abs(difference+norm))
		change = max(change, abs(difference))
		trivial = trivial && abs(log) < fromF64[T](1e-4)
		if m.ks[i], err = value(exp(log)); err != nil {
			return 0, 0, 0, false, err
		}
		w := f / m.total
		sum += choose(m.dew, w/m.ks[i], T(w*m.ks[i]))
	}
	return sum, change, residual, trivial, nil
}

func newMixSat[T Float](mix *Mixture[T], feed []T, t T, work, out []T, dew bool) (*mixSat[T], T, error) {
	n := mix.Count()
	total, err := checkFractions(choose(dew, "y", "x"), feed, n)
	if err = firstError(err, checkPositive("t", t), checkMinLen("work", len(work), SaturationWork*n),
		checkMinLen(choose(dew, "x", "y"), len(out), n)); err != nil {
		return nil, 0, err
	}
	m := &mixSat[T]{mix: mix, feed: feed, out: out[:n], total: total, t: t, dew: dew,
		scratch: work[:mixWork*n], ks: work[3*n : 4*n], fl: work[4*n : 5*n], fv: work[5*n : 6*n]}
	wilson := choose(dew, WilsonDewPressure[T], WilsonBubblePressure[T])
	p, err := wilson(mix.Components(), feed, t)
	for i, c := range mix.Components() {
		if err != nil {
			break
		}
		m.ks[i], err = WilsonK(&c, t, p)
	}
	return m, p, err
}

func mixPressure[T Float](mix *Mixture[T], feed []T, t T, work, out []T, dew bool) (T, error) {
	m, p, err := newMixSat(mix, feed, t, work, out, dew)
	if err != nil {
		return 0, err
	}
	tol := fromF64[T](64) * epsilon[T]()
	for range 500 {
		sum, err := m.composition()
		if err == nil {
			err = m.potentials(p)
		}
		if err != nil {
			return 0, err
		}
		norm := choose(dew, -ln(sum), ln(sum))
		sum, change, residual, trivial, err := m.update(norm)
		if err != nil {
			return 0, err
		}
		if mix.Count() >= 2 && trivial {
			return 0, &NoValueError{"trivial saturation solution"}
		}
		if abs(sum-1) <= tol && change <= tol && residual <= tol {
			return value(p)
		}
		if p, err = value(choose(dew, p/sum, p*sum)); err != nil {
			return 0, err
		}
	}
	return 0, &NoConvergenceError{"mixture saturation pressure exceeded 500 steps"}
}
