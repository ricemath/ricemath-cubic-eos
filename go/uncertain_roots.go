package cubiceos

import "math"

// Uncertain forms of the root and saturation functions. The slope of a root is the implicit
// derivative of the cubic; the slope of a saturation result is the implicit derivative of the
// equal-fugacity condition. Derivatives are computed in float64; the value is the plain result.
// A seam is a change of the identity of the chosen root (its index or the root count) within
// 2 standard deviations, found by sampling and bisection with the plain function.

var (
	namesAB      = []string{"a", "b"}
	namesSat     = []string{"tc", "pc", "omega", "t"}
	namesSatTemp = []string{"tc", "pc", "omega", "p"}
)

func limitsAB() []Limit { return []Limit{{"a", 0, false, math.Inf(1)}, PositiveLimit("b")} }

func noSlope() error {
	return &UnavailableError{"the derivative at a double root is not finite or has no single value"}
}

func noSaturation() error {
	return &UnavailableError{"the saturation slope could not be found"}
}

// rootGrad gives the implicit slopes [dZ/dA, dZ/dB] of the root z; false at a double root.
func rootGrad(f Family, a, b, z float64) ([]float64, bool) {
	d1, d2 := deltas[float64](f)
	u, w := d1+d2, d1*d2
	c2 := (u-1)*b - 1
	c1 := (a + w*b*b) - u*b*(b+1)
	fz := (3*z+2*c2)*z + c1
	scale := 3*z*z + 2*math.Abs(c2)*math.Abs(z) + math.Abs(c1)
	if math.IsNaN(fz) || math.IsInf(fz, 0) || math.Abs(fz) <= 1e-12*scale {
		return nil, false
	}
	fa := z - b
	fb := (u-1)*z*z + (2*w*b-u*(2*b+1))*z - (a + w*(3*b*b+2*b))
	g := []float64{-fa / fz, -fb / fz}
	if !finiteGradient(g) {
		return nil, false
	}
	return g, true
}

// rootEval is the identity, value and slopes of one output at (a, b); ok is false when the
// plain call fails and grad is nil when the slope does not exist.
type rootEval func(a, b float64) (id int, val float64, grad []float64, ok bool)

// seamAlong bisects the path from (a, b) to the point 2 standard deviations away in the
// directions (da, db) and gives the seam at the first change of identity; nil when none.
func seamAlong(x, u []float64, da, db float64, nomID int, nomGrad []float64, eval rootEval) *seam {
	skip := (da == 0 && db == 0) || (da != 0 && u[0] == 0) || (db != 0 && u[1] == 0)
	end := [2]float64{x[0] + da*u[0], x[1] + db*u[1]}
	if skip || end[0] < 0 || end[1] <= 0 {
		return nil
	}
	at := func(t float64) (float64, float64) {
		return x[0] + t*(end[0]-x[0]), x[1] + t*(end[1]-x[1])
	}
	same := func(t float64) bool {
		a, b := at(t)
		id, _, _, ok := eval(a, b)
		return ok && id == nomID
	}
	if same(1) {
		return nil
	}
	lo, hi := 0.0, 1.0
	for i := 0; i < 60; i++ {
		mid := lo + (hi-lo)/2
		if same(mid) {
			lo = mid
		} else {
			hi = mid
		}
	}
	al, bl := at(lo)
	ah, bh := at(hi)
	_, vLo, _, okLo := eval(al, bl)
	if !okLo {
		vLo = math.NaN()
	}
	_, vHi, gOther, okHi := eval(ah, bh)
	if !okHi {
		vHi, gOther = math.NaN(), nil
	}
	step := math.Abs(vHi - vLo)
	grads := [][]float64{{0, 0}, {0, 0}}
	if nomGrad != nil && gOther != nil {
		grads = [][]float64{nomGrad, gOther}
	} else {
		step = math.NaN()
	}
	input := "a"
	if da == 0 {
		input = "b"
	}
	return &seam{input, grads, step}
}

// findSeam looks for a change of identity within 2 standard deviations of (a, b) and gives the
// seam with the largest step of the output value; a step that is not a number wins.
func findSeam(x, u []float64, eval rootEval) *seam {
	nomID, _, nomGrad, ok := eval(x[0], x[1])
	if !ok {
		return nil
	}
	var best *seam
	for _, da := range []float64{-2, 0, 2} {
		for _, db := range []float64{-2, 0, 2} {
			s := seamAlong(x, u, da, db, nomID, nomGrad, eval)
			if s == nil {
				continue
			}
			if best == nil || math.IsNaN(s.step) || (!math.IsInf(best.step, 1) && s.step > best.step) {
				if math.IsNaN(s.step) {
					s.step = math.Inf(1)
				}
				best = s
			}
		}
	}
	return best
}

func unavailableSlot[T Float](err error, n int) Result[T] {
	return Result[T]{Value: T(math.NaN()), StdDev: T(math.NaN()), Gradient: make([]T, n), Err: err}
}

func exactResult[T Float](v T, n int) Result[T] { return Result[T]{Value: v, Gradient: make([]T, n)} }

func allZero[T Float](u []T) bool {
	for _, s := range u {
		if s != 0 {
			return false
		}
	}
	return true
}

// ZRootsResult holds the roots in ascending order. An unused slot (index Count or more) and a
// slot at a jump are unavailable: their Err is an UnavailableError. Each Z[i].Gradient is
// [dZ/da, dZ/db]. Err is the error of the whole call.
type ZRootsResult[T Float] struct {
	Count int
	Z     [3]Result[T]
	Err   error
}

// slotOf keeps an unavailable output in its own slot; a non-finite std_dev also becomes unavailable.
func slotOf[T Float](r Result[T], n int) Result[T] {
	switch {
	case r.Err == nil:
		return r
	case errorsIsUnavailable(r.Err):
		return unavailableSlot[T](r.Err, n)
	}
	return unavailableSlot[T](&UnavailableError{"std_dev or gradient is not finite"}, n)
}

func zRootsCore[T Float](f Family, x, stdDev []T, corr [][]T, strict bool) ZRootsResult[T] {
	p, err := prepare(namesAB, x, stdDev, corr)
	if err != nil {
		return ZRootsResult[T]{Err: err}
	}
	roots, err := ZRoots(f, x[0], x[1])
	if err != nil {
		return ZRootsResult[T]{Err: err}
	}
	out := ZRootsResult[T]{Count: roots.Count}
	exact := allZero(p.u)
	for i := range out.Z {
		if i >= roots.Count {
			out.Z[i] = unavailableSlot[T](&UnavailableError{"no such root"}, 2)
			continue
		}
		v := roots.Z[i]
		eval := func(a, b float64) (int, float64, []float64, bool) {
			r, err := ZRoots(f, a, b)
			if err != nil {
				return 0, 0, nil, false
			}
			if i >= r.Count {
				return r.Count, math.NaN(), nil, true
			}
			g, _ := rootGrad(f, a, b, r.Z[i])
			return r.Count, r.Z[i], g, true
		}
		_, _, g, _ := eval(p.x[0], p.x[1])
		if g == nil {
			if exact && !strict {
				out.Z[i] = exactResult(v, 2)
			} else {
				out.Z[i] = unavailableSlot[T](noSlope(), 2)
			}
			continue
		}
		out.Z[i] = slotOf(assemble(v, p, g, limitsAB(), findSeam(p.x, p.u, eval)), 2)
	}
	return out
}

// ZRootsPropagate propagates the inputs [a, b]; the gradient of each slot is [dZ/da, dZ/db].
// A slot is unavailable at a double root and where the root count changes within 2 standard
// deviations by more than 1 percent of its std_dev.
func ZRootsPropagate[T Float](f Family, x, stdDev []T, corr [][]T) ZRootsResult[T] {
	return zRootsCore(f, x, stdDev, corr, true)
}

// ZRootsU is ZRoots for a measured a and a measured b. With exact inputs the result is the
// plain value with std_dev 0, also at a double root.
func ZRootsU[T Float](f Family, a, b Measured[T]) ZRootsResult[T] {
	x, u := split2(a, b)
	return zRootsCore(f, x, u, nil, false)
}

func zPhaseCore[T Float](f Family, x, stdDev []T, corr [][]T, phase Phase, strict bool) Result[T] {
	p, err := prepare(namesAB, x, stdDev, corr)
	if err != nil {
		return failed[T](err)
	}
	v, err := ZPhase(f, x[0], x[1], phase)
	if err != nil {
		return failed[T](err)
	}
	eval := func(a, b float64) (int, float64, []float64, bool) {
		r, err := ZRoots(f, a, b)
		if err != nil {
			return 0, 0, nil, false
		}
		z, err := ZPhase(f, a, b, phase)
		if err != nil {
			return 0, 0, nil, false
		}
		for i := 0; i < r.Count; i++ {
			if math.Float64bits(r.Z[i]) == math.Float64bits(z) {
				g, _ := rootGrad(f, a, b, z)
				return i*4 + r.Count, z, g, true
			}
		}
		return 0, 0, nil, false
	}
	_, _, g, _ := eval(p.x[0], p.x[1])
	if g == nil {
		if allZero(p.u) && !strict {
			return exactResult(v, 2)
		}
		return unavailableSlot[T](noSlope(), 0)
	}
	return assemble(v, p, g, limitsAB(), findSeam(p.x, p.u, eval))
}

// ZPhasePropagate propagates the inputs and the gradient [a, b]. A change of the selected root
// within 2 standard deviations (the root count, or the stable root switch) gives a corner with
// the near_limit warning when the step is at most 1 percent of the std_dev, else an
// UnavailableError.
func ZPhasePropagate[T Float](f Family, x, stdDev []T, phase Phase, corr [][]T) Result[T] {
	return zPhaseCore(f, x, stdDev, corr, phase, true)
}

// ZPhaseU is ZPhase for a measured a and a measured b; the phase stays plain.
func ZPhaseU[T Float](f Family, a, b Measured[T], phase Phase) Result[T] {
	x, u := split2(a, b)
	return zPhaseCore(f, x, u, nil, phase, false)
}

// ---- saturation ---------------------------------------------------------------------------

// satG gives G = ln phi_L - ln phi_V and both roots as duals in [tc, pc, omega, t, ln p].
func satG(f Family, x [5]float64, hi bool) (g, zl, zv dual, ok bool) {
	v := dvars(x[:])
	tc, pc, w, t, lnp := v[0], v[1], v[2], v[3], v[4]
	r := dc(GasConstant)
	rtc := r.mul(tc)
	ac := dc(OmegaA[float64](f)).mul(rtc).mul(rtc).div(pc)
	st := t.div(tc).sqrt()
	m0, dm := mPoly(f, w.v, hi)
	m := w.chain(m0, dm)
	s := dc(1).add(m.mul(dc(1).sub(st)))
	a := ac.mul(s).mul(s)
	b := dc(OmegaB[float64](f)).mul(rtc).div(pc)
	rt := r.mul(t)
	p := lnp.exp()
	ra, rb := a.mul(p).div(rt.mul(rt)), b.mul(p).div(rt)
	roots, err := ZRoots(f, ra.v, rb.v)
	if err != nil || roots.Count < 1 {
		return
	}
	root := func(z float64) (dual, bool) {
		gr, ok := rootGrad(f, ra.v, rb.v, z)
		if !ok {
			return dual{}, false
		}
		d := dual{v: z}
		for i := range d.d {
			d.d[i] = gr[0]*ra.d[i] + gr[1]*rb.d[i]
		}
		return d, true
	}
	dl, okL := root(roots.Z[0])
	dv, okV := root(roots.Z[roots.Count-1])
	if !okL || !okV {
		return
	}
	d1, d2 := deltas[float64](f)
	phi := func(z dual) dual {
		var lt dual
		if f == FamilyVanDerWaals {
			lt = rb.div(z)
		} else {
			dd := d1 - d2
			lt = dc(1).add(dc(dd).mul(rb).div(z.add(dc(d2).mul(rb)))).ln().div(dc(dd))
		}
		return z.sub(dc(1)).sub(z.sub(rb).ln()).sub(ra.div(rb).mul(lt))
	}
	return phi(dl).sub(phi(dv)), dl, dv, true
}

// satNewton takes Newton steps on x[variable] until G = 0.
func satNewton(f Family, x [5]float64, hi bool, variable int) (out [5]float64, gv, zlv, zvv dual, done bool) {
	for i := 0; i < 40; i++ {
		g, _, _, ok := satG(f, x, hi)
		if !ok {
			break
		}
		step := g.v / g.d[variable]
		x[variable] -= step
		if math.IsNaN(step) || math.IsInf(step, 0) {
			break
		}
		if math.Abs(step) <= 1e-14*math.Max(math.Abs(x[variable]), 1) {
			g, zl, zv, ok := satG(f, x, hi)
			return x, g, zl, zv, ok
		}
	}
	return x, dual{}, dual{}, dual{}, false
}

type satOut struct {
	v float64
	d []float64
}

// satPoint holds the pressure, the roots and their total slopes in [tc, pc, omega, t].
type satPoint struct {
	p      satOut
	zl, zv satOut
}

func satPointAt(f Family, x []float64, lnp0 float64, hi bool) (satPoint, bool) {
	x5, g, zl, zv, ok := satNewton(f, [5]float64{x[0], x[1], x[2], x[3], lnp0}, hi, 4)
	if !ok {
		return satPoint{}, false
	}
	dl := make([]float64, 4)
	for k := range dl {
		dl[k] = -g.d[k] / g.d[4]
	}
	p := math.Exp(x5[4])
	total := func(z dual) satOut {
		d := make([]float64, 4)
		for k := range d {
			d[k] = z.d[k] + z.d[4]*dl[k]
		}
		return satOut{z.v, d}
	}
	dp := make([]float64, 4)
	for k := range dp {
		dp[k] = p * dl[k]
	}
	return satPoint{satOut{p, dp}, total(zl), total(zv)}, true
}

type satPick int

const (
	pickP satPick = iota
	pickZl
	pickZv
)

func (s *satPoint) pick(k satPick) (value float64, deriv []float64) {
	o := s.p
	switch k {
	case pickZl:
		o = s.zl
	case pickZv:
		o = s.zv
	case pickP:
		o = s.p
	}
	return o.v, o.d
}

func satLimits(tc float64) []Limit {
	return []Limit{PositiveLimit("tc"), PositiveLimit("pc"), limOmega, {"t", 0, true, tc}}
}

func nanGrad(n int) []float64 {
	g := make([]float64, n)
	for i := range g {
		g[i] = math.NaN()
	}
	return g
}

func satOutput[T Float](f Family, p prepared, value T, k satPick) Result[T] {
	x := p.x
	pl, err := SaturationPressure(f, &Component[float64]{Tc: x[0], Pc: x[1], Omega: x[2]}, x[3])
	if err != nil {
		return unavailableSlot[T](noSaturation(), 4)
	}
	lnp0 := math.Log(pl)
	g := func(hi bool, w float64) (float64, []float64) {
		s, ok := satPointAt(f, []float64{x[0], x[1], w, x[3]}, lnp0, hi)
		if !ok {
			return math.NaN(), nanGrad(4)
		}
		return s.pick(k)
	}
	v, grad := g(x[2] > pr78Switch, x[2])
	if math.IsNaN(v) || math.IsInf(v, 0) {
		return unavailableSlot[T](noSaturation(), 4)
	}
	return assemble(value, p, grad, satLimits(x[0]), omegaSeam(f, x[2], p.u[2], g))
}

// whole drops the gradient of a failed result: the error is the error of the whole call.
func whole[T Float](r Result[T]) Result[T] {
	if r.Err != nil {
		r.Gradient = nil
	}
	return r
}

// SaturationPressurePropagate propagates the inputs and the gradient [tc, pc, omega, t]. The
// slope is the implicit derivative of the equal-fugacity condition. A PR78 switch within 2
// standard deviations gives a corner with the near_limit warning, or an UnavailableError.
func SaturationPressurePropagate[T Float](f Family, x, stdDev []T, corr [][]T) Result[T] {
	p, err := prepare(namesSat, x, stdDev, corr)
	if err != nil {
		return failed[T](err)
	}
	v, err := SaturationPressure(f, compOf(x), x[3])
	if err != nil {
		return failed[T](err)
	}
	return whole(satOutput(f, p, v, pickP))
}

// SaturationPressureU is SaturationPressure for a measured tc, pc, omega and t.
func SaturationPressureU[T Float](f Family, tc, pc, omega, t Measured[T]) Result[T] {
	x, u := split4(tc, pc, omega, t)
	if _, err := prepare(namesSat, x, u, nil); err != nil {
		return failed[T](err)
	}
	v, err := SaturationPressure(f, compOf(x), x[3])
	if err != nil {
		return failed[T](err)
	}
	if allZero(u) {
		return exactResult(v, 4)
	}
	return SaturationPressurePropagate(f, x, u, nil)
}

// SaturationZResult holds the liquid and the vapor root. One root can be unavailable at a jump
// of the PR78 switch while the other is normal. Err is the error of the whole call.
type SaturationZResult[T Float] struct {
	ZL, ZV Result[T]
	Err    error
}

// SaturationZPropagate propagates the inputs [tc, pc, omega, t]; the gradient of each root
// includes the move of the saturation pressure.
func SaturationZPropagate[T Float](f Family, x, stdDev []T, corr [][]T) SaturationZResult[T] {
	p, err := prepare(namesSat, x, stdDev, corr)
	if err != nil {
		return SaturationZResult[T]{Err: err}
	}
	v, err := SaturationZ(f, compOf(x), x[3])
	if err != nil {
		return SaturationZResult[T]{Err: err}
	}
	root := func(z T, k satPick) Result[T] { return slotOf(satOutput(f, p, z, k), 4) }
	return SaturationZResult[T]{ZL: root(v[0], pickZl), ZV: root(v[1], pickZv)}
}

// SaturationZU is SaturationZ for a measured tc, pc, omega and t. With exact inputs each root
// has std_dev 0.
func SaturationZU[T Float](f Family, tc, pc, omega, t Measured[T]) SaturationZResult[T] {
	x, u := split4(tc, pc, omega, t)
	if !allZero(u) {
		return SaturationZPropagate(f, x, u, nil)
	}
	if _, err := prepare(namesSat, x, u, nil); err != nil {
		return SaturationZResult[T]{Err: err}
	}
	v, err := SaturationZ(f, compOf(x), x[3])
	if err != nil {
		return SaturationZResult[T]{Err: err}
	}
	return SaturationZResult[T]{ZL: exactResult(v[0], 4), ZV: exactResult(v[1], 4)}
}

// satTempPoint gives the saturation temperature and its slopes in [tc, pc, omega, p].
func satTempPoint(f Family, x []float64, t0 float64, hi bool) (tsat float64, grad []float64) {
	x5, g, _, _, ok := satNewton(f, [5]float64{x[0], x[1], x[2], t0, math.Log(x[3])}, hi, 3)
	if !ok {
		return math.NaN(), nanGrad(4)
	}
	s := g.d[3]
	d := make([]float64, 4)
	for k := 0; k < 3; k++ {
		d[k] = -g.d[k] / s
	}
	d[3] = -g.d[4] / s / x[3]
	return x5[3], d
}

// SaturationTemperaturePropagate propagates the inputs and the gradient [tc, pc, omega, p].
// A PR78 switch within 2 standard deviations gives a corner with the near_limit warning, or an
// UnavailableError.
func SaturationTemperaturePropagate[T Float](f Family, x, stdDev []T, corr [][]T) Result[T] {
	p, err := prepare(namesSatTemp, x, stdDev, corr)
	if err != nil {
		return failed[T](err)
	}
	v, err := SaturationTemperature(f, compOf(x), x[3])
	if err != nil {
		return failed[T](err)
	}
	xs, t0 := p.x, float64(v)
	g := func(hi bool, w float64) (float64, []float64) {
		return satTempPoint(f, []float64{xs[0], xs[1], w, xs[3]}, t0, hi)
	}
	nv, grad := g(xs[2] > pr78Switch, xs[2])
	if math.IsNaN(nv) || math.IsInf(nv, 0) {
		return failed[T](noSaturation())
	}
	lims := []Limit{PositiveLimit("tc"), PositiveLimit("pc"), limOmega, {"p", 0, true, xs[1]}}
	return whole(assemble(v, p, grad, lims, omegaSeam(f, xs[2], p.u[2], g)))
}

// SaturationTemperatureU is SaturationTemperature for a measured tc, pc, omega and p.
func SaturationTemperatureU[T Float](f Family, tc, pc, omega, p Measured[T]) Result[T] {
	x, u := split4(tc, pc, omega, p)
	if !allZero(u) {
		return SaturationTemperaturePropagate(f, x, u, nil)
	}
	if _, err := prepare(namesSatTemp, x, u, nil); err != nil {
		return failed[T](err)
	}
	v, err := SaturationTemperature(f, compOf(x), x[3])
	if err != nil {
		return failed[T](err)
	}
	return exactResult(v, 4)
}
