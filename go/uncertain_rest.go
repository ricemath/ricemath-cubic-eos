package cubiceos

import "math"

// Uncertain forms of pure_b, the alpha functions, ln_phi_shift and the Wilson functions.
// Derivatives are exact (forward mode) and computed in float64; the value is the plain result.
// The only seams are the PR78 switch of the m factor and the Mathias-Copeman switch at T = Tc.

// Sides of a formula switch: the side of the nominal point, or one forced side.
const (
	sideNominal = iota
	sideBelow
	sideAbove
)

func dualForm[T Float](form AlphaForm[T]) AlphaForm[float64] {
	return AlphaForm[float64]{form.Kind, float64(form.P1), float64(form.P2), float64(form.P3)}
}

// alphaDual returns alpha, d alpha/dT and d2 alpha/dT2 with derivatives. sideAbove forces the
// Mathias-Copeman side T >= Tc (c2 and c3 dropped).
func alphaDual(form AlphaForm[float64], tc, t dual, side int) [3]dual {
	u := t.div(tc)
	var v, d1, d2 dual
	switch form.Kind {
	case AlphaTwu:
		l, m, n := form.P1, form.P2, form.P3
		e1, e2 := n*(m-1), n*m
		pe := u.pow(dc(e2))
		al := u.pow(dc(e1)).mul(dc(l).mul(dc(1).sub(pe)).exp())
		g := dc(e1).sub(dc(l * e2).mul(pe)).div(u)
		gp := dc(-e1).sub(dc(l * e2 * (e2 - 1)).mul(pe)).div(u.mul(u))
		v, d1, d2 = al, al.mul(g), al.mul(g.mul(g).add(gp))
	case AlphaMathiasCopeman:
		v, d1, d2 = mathiasCopemanDual(form, u, side)
	default:
		r := dc(1).div(u.sqrt())
		v, d1, d2 = r, dc(-0.5).mul(r).div(u), dc(0.75).mul(r).div(u.mul(u))
	}
	return [3]dual{v, d1.div(tc), d2.div(tc.mul(tc))}
}

func mathiasCopemanDual(form AlphaForm[float64], u dual, side int) (v, d1, d2 dual) {
	c1, c2, c3 := form.P1, form.P2, form.P3
	if side == sideAbove || (side == sideNominal && u.v >= 1) {
		c2, c3 = 0, 0
	}
	s := u.sqrt()
	w := dc(1).sub(s)
	f := dc(1).add(w.mul(dc(c1).add(w.mul(dc(c2).add(w.mul(dc(c3)))))))
	q := dc(c1).add(w.mul(dc(2 * c2).add(w.mul(dc(3 * c3)))))
	fp := q.neg().div(dc(2).mul(s))
	fpp := dc(2 * c2).add(dc(6 * c3).mul(w)).div(dc(4).mul(u)).add(q.div(dc(4).mul(s).mul(u)))
	return f.mul(f), dc(2).mul(f).mul(fp), dc(2).mul(fp.mul(fp).add(f.mul(fpp)))
}

// tcSeam gives, for each of k outputs, the seam of the Mathias-Copeman switch: the nominal T is
// within 2 standard deviations of Tc (the standard deviation of T - Tc). An entry is nil when
// there is no seam.
func tcSeam(on bool, p prepared, ti, ci, k int, eval func(x []float64, side int) []dual) []*seam {
	out := make([]*seam, k)
	variance := p.u[ti]*p.u[ti] + p.u[ci]*p.u[ci] - 2*p.r[ti][ci]*p.u[ti]*p.u[ci]
	gap := p.x[ti] - p.x[ci]
	if !on || variance <= 0 || math.Abs(gap) > 2*math.Sqrt(variance) {
		return out
	}
	at := append([]float64(nil), p.x...)
	at[ti] = at[ci]
	below, above := eval(p.x, sideBelow), eval(p.x, sideAbove)
	sBelow, sAbove := eval(at, sideBelow), eval(at, sideAbove)
	for i := range out {
		out[i] = &seam{"t", [][]float64{below[i].d[:len(p.x)], above[i].d[:len(p.x)]}, math.Abs(sAbove[i].v - sBelow[i].v)}
	}
	return out
}

// AlphaDerivsResult holds the three outputs of an alpha derivative call. A jump of the seam
// makes only that output unavailable (its Err is an UnavailableError); Err is the error of
// the whole call.
type AlphaDerivsResult[T Float] struct {
	Value, D1, D2 Result[T]
	Err           error
}

// field keeps an unavailable output in its own field; any other error is the error of the call.
func field[T Float](r Result[T]) (Result[T], error) {
	if r.Err == nil || errorsIsUnavailable(r.Err) {
		return r, nil
	}
	return r, r.Err
}

func errorsIsUnavailable(err error) bool {
	u, ok := err.(*UnavailableError)
	return ok && u != nil
}

func threeOutputs[T Float](p prepared, plain AlphaDerivs[T], lims []Limit, seams []*seam, grads [3][]float64) AlphaDerivsResult[T] {
	vals := [3]T{plain.Value, plain.D1, plain.D2}
	var out [3]Result[T]
	for i := range out {
		r, err := field(assemble(vals[i], p, grads[i], lims, seams[i]))
		if err != nil {
			return AlphaDerivsResult[T]{Err: err}
		}
		out[i] = r
	}
	if out[0].Err != nil && out[1].Err != nil && out[2].Err != nil {
		return AlphaDerivsResult[T]{Err: &UnavailableError{"no output is available"}}
	}
	return AlphaDerivsResult[T]{Value: out[0], D1: out[1], D2: out[2]}
}

func gradsOf(d []dual, n int) [3][]float64 {
	return [3][]float64{d[0].d[:n], d[1].d[:n], d[2].d[:n]}
}

// AlphaDerivationsPropagate propagates the inputs [tc, t]; form stays plain (exact coefficients).
func AlphaDerivationsPropagate[T Float](form AlphaForm[T], x, stdDev []T, corr [][]T) AlphaDerivsResult[T] {
	p, err := prepare([]string{"tc", "t"}, x, stdDev, corr)
	if err != nil {
		return AlphaDerivsResult[T]{Err: err}
	}
	plain, err := AlphaDerivations(form, x[0], x[1])
	if err != nil {
		return AlphaDerivsResult[T]{Err: err}
	}
	f := dualForm(form)
	eval := func(x []float64, side int) []dual {
		a := alphaDual(f, dc(x[0]).add(dvar(0, 0)), dvar(x[1], 1), side)
		return a[:]
	}
	_ = eval
	return alphaDerivsFrom(p, plain, form.Kind == AlphaMathiasCopeman, []Limit{PositiveLimit("tc"), PositiveLimit("t")},
		func(x []float64, side int) []dual {
			v := dvars(x)
			a := alphaDual(f, v[0], v[1], side)
			return a[:]
		}, 1, 0)
}

func alphaDerivsFrom[T Float](p prepared, plain AlphaDerivs[T], mc bool, lims []Limit, eval func([]float64, int) []dual, ti, ci int) AlphaDerivsResult[T] {
	nominal := eval(p.x, sideNominal)
	return threeOutputs(p, plain, lims, tcSeam(mc, p, ti, ci, 3, eval), gradsOf(nominal, len(p.x)))
}

func split2[T Float](a, b Measured[T]) (x, u []T) {
	return []T{a.Value, b.Value}, []T{a.StdDev, b.StdDev}
}

// AlphaDerivationsU is AlphaDerivations for a measured tc and t.
func AlphaDerivationsU[T Float](form AlphaForm[T], tc, t Measured[T]) AlphaDerivsResult[T] {
	x, u := split2(tc, t)
	return AlphaDerivationsPropagate(form, x, u, nil)
}

var (
	pureNamesA = []string{"tc", "pc", "omega", "t"}
	nameLast   = [...]string{"v", "p"}
)

func limitsFive(last string) []Limit {
	return append(pureLimits(), PositiveLimit(last))
}

// acDual is ac = omega_a (R tc)^2 / pc.
func acDual(f Family, tc, pc dual) dual {
	rtc := dc(GasConstant).mul(tc)
	return dc(OmegaA[float64](f)).mul(rtc).mul(rtc).div(pc)
}

func compOf[T Float](x []T) *Component[T] { return &Component[T]{Tc: x[0], Pc: x[1], Omega: x[2]} }

// PureADerivationsPropagate propagates the inputs and the gradients [tc, pc, omega, t].
func PureADerivationsPropagate[T Float](f Family, form AlphaForm[T], x, stdDev []T, corr [][]T) AlphaDerivsResult[T] {
	p, err := prepare(pureNames, x, stdDev, corr)
	if err != nil {
		return AlphaDerivsResult[T]{Err: err}
	}
	plain, err := PureADerivations(f, form, compOf(x), x[3])
	if err != nil {
		return AlphaDerivsResult[T]{Err: err}
	}
	fd := dualForm(form)
	return alphaDerivsFrom(p, plain, form.Kind == AlphaMathiasCopeman, pureLimits(), func(x []float64, side int) []dual {
		v := dvars(x)
		ac := acDual(f, v[0], v[1])
		a := alphaDual(fd, v[0], v[3], side)
		return []dual{ac.mul(a[0]), ac.mul(a[1]), ac.mul(a[2])}
	}, 3, 0)
}

func split4m[T Float](a, b, c, d Measured[T]) (x, u []T) { return split4(a, b, c, d) }

// PureADerivationsU is PureADerivations for a measured tc, pc, omega and t.
func PureADerivationsU[T Float](f Family, form AlphaForm[T], tc, pc, omega, t Measured[T]) AlphaDerivsResult[T] {
	x, u := split4m(tc, pc, omega, t)
	return PureADerivationsPropagate(f, form, x, u, nil)
}

func split5[T Float](a, b, c, d, e Measured[T]) (x, u []T) {
	return []T{a.Value, b.Value, c.Value, d.Value, e.Value}, []T{a.StdDev, b.StdDev, c.StdDev, d.StdDev, e.StdDev}
}

// abDual returns a and b of the state with derivatives in the five inputs [tc, pc, omega, t, last].
func abDual(f Family, form AlphaForm[float64], v []dual, side int) (a, b dual) {
	ac := acDual(f, v[0], v[1])
	a = ac.mul(alphaDual(form, v[0], v[3], side)[0])
	b = dc(OmegaB[float64](f) * GasConstant).mul(v[0]).div(v[1])
	return a, b
}

// singleFive assembles one output of the five inputs; the seam T = Tc gives a corner.
func singleFive[T Float](p prepared, value T, mc bool, last string, eval func([]float64, int) []dual) Result[T] {
	g := eval(p.x, sideNominal)
	s := tcSeam(mc, p, 3, 0, len(g), eval)
	return assemble(value, p, g[0].d[:5], limitsFive(last), s[0])
}

// PressureAlphaPropagate propagates the inputs and the gradient [tc, pc, omega, t, v].
func PressureAlphaPropagate[T Float](f Family, form AlphaForm[T], x, stdDev []T, corr [][]T) Result[T] {
	p, err := prepare([]string{"tc", "pc", "omega", "t", "v"}, x, stdDev, corr)
	if err != nil {
		return failed[T](err)
	}
	value, err := PressureAlpha(f, form, compOf(x), x[3], x[4])
	if err != nil {
		return failed[T](err)
	}
	fd := dualForm(form)
	d1, d2 := deltas[float64](f)
	return singleFive(p, value, form.Kind == AlphaMathiasCopeman, "v", func(x []float64, side int) []dual {
		v := dvars(x)
		a, b := abDual(f, fd, v, side)
		rep := dc(GasConstant).mul(v[3]).div(v[4].sub(b))
		den := v[4].add(dc(d1).mul(b)).mul(v[4].add(dc(d2).mul(b)))
		return []dual{rep.sub(a.div(den))}
	})
}

// PressureAlphaU is PressureAlpha for a measured tc, pc, omega, t and v.
func PressureAlphaU[T Float](f Family, form AlphaForm[T], tc, pc, omega, t, v Measured[T]) Result[T] {
	x, u := split5(tc, pc, omega, t, v)
	return PressureAlphaPropagate(f, form, x, u, nil)
}

func foldError() error {
	return &UnavailableError{"the root of Z has no single slope at a fold"}
}

// zRootDual gives the root z with the implicit derivative of the cubic; false at a fold.
func zRootDual(f Family, z float64, a, b dual) (dual, bool) {
	d1, d2 := deltas[float64](f)
	zz, aa, bb := dvar(z, 0), dvar(a.v, 1), dvar(b.v, 2)
	fn := zz.sub(zz.div(zz.sub(bb))).add(aa.mul(zz).div(zz.add(dc(d1).mul(bb)).mul(zz.add(dc(d2).mul(bb)))))
	fz, fa, fb := fn.d[0], fn.d[1], fn.d[2]
	if math.IsNaN(fz) || math.IsInf(fz, 0) || fz == 0 {
		return dual{}, false
	}
	r := dual{v: z}
	for i := range r.d {
		r.d[i] = -(fa*a.d[i] + fb*b.d[i]) / fz
	}
	return r, true
}

func reducedDual(f Family, form AlphaForm[float64], v []dual, side int) (a, b dual) {
	a, b = abDual(f, form, v, side)
	rt := dc(GasConstant).mul(v[3])
	return a.mul(v[4]).div(rt.mul(rt)), b.mul(v[4]).div(rt)
}

func nanDual() dual { return dc(math.NaN()) }

func finiteGradient(g []float64) bool {
	for _, v := range g {
		if math.IsNaN(v) || math.IsInf(v, 0) {
			return false
		}
	}
	return true
}

func lnPhiDual(f Family, z, a, b dual) dual {
	d1, d2 := deltas[float64](f)
	var l dual
	if d1-d2 == 0 {
		l = b.div(z)
	} else {
		l = z.add(dc(d1).mul(b)).div(z.add(dc(d2).mul(b))).ln().div(dc(d1 - d2))
	}
	q := b.div(z.sub(b)).sub(a.mul(z).div(z.add(dc(d1).mul(b)).mul(z.add(dc(d2).mul(b)))))
	return q.sub(z.sub(b).ln()).sub(a.div(b).mul(l))
}

// ZAlphaPropagate propagates the inputs and the gradient [tc, pc, omega, t, p]. At a fold of
// the cubic the result has an UnavailableError.
func ZAlphaPropagate[T Float](f Family, form AlphaForm[T], x, stdDev []T, phase Phase, corr [][]T) Result[T] {
	p, err := prepare([]string{"tc", "pc", "omega", "t", "p"}, x, stdDev, corr)
	if err != nil {
		return failed[T](err)
	}
	z, err := ZAlpha(f, form, compOf(x), x[3], x[4], phase)
	if err != nil {
		return failed[T](err)
	}
	fd := dualForm(form)
	eval := func(x []float64, side int) []dual {
		a, b := reducedDual(f, fd, dvars(x), side)
		if r, ok := zRootDual(f, float64(z), a, b); ok {
			return []dual{r}
		}
		return []dual{nanDual()}
	}
	if !finiteGradient(eval(p.x, sideNominal)[0].d[:5]) {
		return failed[T](foldError())
	}
	return singleFive(p, z, form.Kind == AlphaMathiasCopeman, "p", eval)
}

// ZAlphaU is ZAlpha for a measured tc, pc, omega, t and p.
func ZAlphaU[T Float](f Family, form AlphaForm[T], tc, pc, omega, t, p Measured[T], phase Phase) Result[T] {
	x, u := split5(tc, pc, omega, t, p)
	return ZAlphaPropagate(f, form, x, u, phase, nil)
}

// LnPhiAlphaResult holds ln phi and Z, each with its own standard deviation and gradient.
type LnPhiAlphaResult[T Float] struct {
	LnPhi, Z Result[T]
	Err      error
}

// LnPhiAlphaPropagate propagates the inputs and the gradients [tc, pc, omega, t, p].
func LnPhiAlphaPropagate[T Float](f Family, form AlphaForm[T], x, stdDev []T, phase Phase, corr [][]T) LnPhiAlphaResult[T] {
	p, err := prepare([]string{"tc", "pc", "omega", "t", "p"}, x, stdDev, corr)
	if err != nil {
		return LnPhiAlphaResult[T]{Err: err}
	}
	lp, z, err := LnPhiAlpha(f, form, compOf(x), x[3], x[4], phase)
	if err != nil {
		return LnPhiAlphaResult[T]{Err: err}
	}
	fd := dualForm(form)
	eval := func(x []float64, side int) []dual {
		a, b := reducedDual(f, fd, dvars(x), side)
		zd, ok := zRootDual(f, float64(z), a, b)
		if !ok {
			return []dual{nanDual(), nanDual()}
		}
		return []dual{lnPhiDual(f, zd, a, b), zd}
	}
	g := eval(p.x, sideNominal)
	if !finiteGradient(g[1].d[:5]) {
		return LnPhiAlphaResult[T]{Err: foldError()}
	}
	s := tcSeam(form.Kind == AlphaMathiasCopeman, p, 3, 0, 2, eval)
	lims := limitsFive("p")
	l, err := field(assemble(lp, p, g[0].d[:5], lims, s[0]))
	if err != nil {
		return LnPhiAlphaResult[T]{Err: err}
	}
	zr, err := field(assemble(z, p, g[1].d[:5], lims, s[1]))
	if err != nil {
		return LnPhiAlphaResult[T]{Err: err}
	}
	if l.Err != nil && zr.Err != nil {
		return LnPhiAlphaResult[T]{Err: &UnavailableError{"no output is available"}}
	}
	return LnPhiAlphaResult[T]{LnPhi: l, Z: zr}
}

// LnPhiAlphaU is LnPhiAlpha for a measured tc, pc, omega, t and p.
func LnPhiAlphaU[T Float](f Family, form AlphaForm[T], tc, pc, omega, t, p Measured[T], phase Phase) LnPhiAlphaResult[T] {
	x, u := split5(tc, pc, omega, t, p)
	return LnPhiAlphaPropagate(f, form, x, u, phase, nil)
}

// smooth propagates a function with no seam: the gradient is the exact derivative of f.
func smooth[T Float](names []string, lims []Limit, x, stdDev []T, corr [][]T, plain func() (T, error), f func(v []dual) dual) Result[T] {
	p, err := prepare(names, x, stdDev, corr)
	if err != nil {
		return failed[T](err)
	}
	value, err := plain()
	if err != nil {
		return failed[T](err)
	}
	return assemble(value, p, f(dvars(p.x)).d[:len(names)], lims, nil)
}

// PureBPropagate propagates the inputs and the gradient [tc, pc, omega].
func PureBPropagate[T Float](f Family, x, stdDev []T, corr [][]T) Result[T] {
	return smooth([]string{"tc", "pc", "omega"}, pureLimits()[:3], x, stdDev, corr,
		func() (T, error) { return PureB(f, compOf(x)) },
		func(v []dual) dual { return dc(OmegaB[float64](f) * GasConstant).mul(v[0]).div(v[1]) })
}

// PureBU is PureB for a measured tc, pc and omega.
func PureBU[T Float](f Family, tc, pc, omega Measured[T]) Result[T] {
	return PureBPropagate(f, []T{tc.Value, pc.Value, omega.Value}, []T{tc.StdDev, pc.StdDev, omega.StdDev}, nil)
}

// LnPhiShiftPropagate propagates the inputs and the gradient [c, t, p].
func LnPhiShiftPropagate[T Float](x, stdDev []T, corr [][]T) Result[T] {
	free := Limit{"c", math.Inf(-1), false, math.Inf(1)}
	return smooth([]string{"c", "t", "p"}, []Limit{free, PositiveLimit("t"), PositiveLimit("p")}, x, stdDev, corr,
		func() (T, error) { return LnPhiShift(x[0], x[1], x[2]) },
		func(v []dual) dual { return v[0].mul(v[2]).neg().div(dc(GasConstant).mul(v[1])) })
}

// LnPhiShiftU is LnPhiShift for a measured c, t and p.
func LnPhiShiftU[T Float](c, t, p Measured[T]) Result[T] {
	return LnPhiShiftPropagate([]T{c.Value, t.Value, p.Value}, []T{c.StdDev, t.StdDev, p.StdDev}, nil)
}

var wilsonNames = []string{"tc", "pc", "omega", "t", "p"}

func wilsonExponentDual(v []dual) dual {
	return dc(5.373).mul(dc(1).add(v[2])).mul(dc(1).sub(v[0].div(v[3])))
}

// WilsonKPropagate propagates the inputs and the gradient [tc, pc, omega, t, p].
func WilsonKPropagate[T Float](x, stdDev []T, corr [][]T) Result[T] {
	return smooth(wilsonNames, limitsFive("p"), x, stdDev, corr,
		func() (T, error) { return WilsonK(compOf(x), x[3], x[4]) },
		func(v []dual) dual { return v[1].div(v[4]).mul(wilsonExponentDual(v).exp()) })
}

// WilsonKU is WilsonK for a measured tc, pc, omega, t and p.
func WilsonKU[T Float](tc, pc, omega, t, p Measured[T]) Result[T] {
	x, u := split5(tc, pc, omega, t, p)
	return WilsonKPropagate(x, u, nil)
}

// WilsonLnKPropagate propagates the inputs and the gradient [tc, pc, omega, t, p].
func WilsonLnKPropagate[T Float](x, stdDev []T, corr [][]T) Result[T] {
	return smooth(wilsonNames, limitsFive("p"), x, stdDev, corr,
		func() (T, error) { return WilsonLnK(compOf(x), x[3], x[4]) },
		func(v []dual) dual { return v[1].div(v[4]).ln().add(wilsonExponentDual(v)) })
}

// WilsonLnKU is WilsonLnK for a measured tc, pc, omega, t and p.
func WilsonLnKU[T Float](tc, pc, omega, t, p Measured[T]) Result[T] {
	x, u := split5(tc, pc, omega, t, p)
	return WilsonLnKPropagate(x, u, nil)
}

// WilsonPressurePropagate propagates the inputs and the gradient [tc, pc, omega, t].
func WilsonPressurePropagate[T Float](x, stdDev []T, corr [][]T) Result[T] {
	return smooth(pureNames, pureLimits(), x, stdDev, corr,
		func() (T, error) { return WilsonPressure(compOf(x), x[3]) },
		func(v []dual) dual { return v[1].mul(wilsonExponentDual(v).exp()) })
}

// WilsonPressureU is WilsonPressure for a measured tc, pc, omega and t.
func WilsonPressureU[T Float](tc, pc, omega, t Measured[T]) Result[T] {
	x, u := split4(tc, pc, omega, t)
	return WilsonPressurePropagate(x, u, nil)
}
