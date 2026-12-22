package cubiceos

// GeWork is the scratch entries per component for excess-Gibbs mixing rules.
const GeWork = 4

// KijModel borrows row-major A (dimensionless), B (1/K), C (K) for kij=A+B*T+C/T.
// Each slice is empty or n*n, finite, with zero diagonal; symmetry is not required.
// Caller slices must remain unchanged during use.
type KijModel[T Float] struct {
	n       int
	a, b, c []T
}

// NewKijModel checks n>0 and all matrix shapes, finite entries and diagonals.
// InvalidInputError names n,kij_a,kij_b,kij_c. No allocations or parameter tables.
func NewKijModel[T Float](n int, a, b, c []T) (KijModel[T], error) {
	if err := badInput(n <= 0, "n", "needs at least one component"); err != nil {
		return KijModel[T]{}, err
	}
	for i, s := range [][]T{a, b, c} {
		name := []string{"kij_a", "kij_b", "kij_c"}[i]
		// Division avoids overflow when checking the caller's matrix dimensions.
		if len(s) != 0 && (len(s)/n != n || len(s)%n != 0) {
			return KijModel[T]{}, &InvalidInputError{name, "needs 0 or n * n entries"}
		}
		for idx, v := range s {
			if err := firstError(checkFinite(name, v), badInput(idx/n == idx%n && v != 0, name, "the diagonal must be 0")); err != nil {
				return KijModel[T]{}, err
			}
		}
	}
	return KijModel[T]{n, a, b, c}, nil
}

func geAt[T Float](s []T, i int) T {
	if i < 0 || i >= len(s) {
		return 0
	}
	return s[i]
}

// Value returns unchecked dimensionless kij(t), t in K>0; outside indices return 0.
func (k KijModel[T]) Value(i, j int, t T) T {
	if i < 0 || j < 0 || i >= k.n || j >= k.n {
		return 0
	}
	idx := i*k.n + j
	c := geAt(k.c, idx)
	var ct T
	if c != 0 {
		ct = c / t
	}
	return T(T(geAt(k.a, idx))+T(geAt(k.b, idx)*t)) + ct
}

// MixtureGe borrows checked components and a matching interaction model.
type MixtureGe[T Float] struct {
	family Family
	comps  []Component[T]
	kij    KijModel[T]
}

// NewMixtureGe checks components (Tc K, Pc Pa, Omega [-1,3]) and model count.
// InvalidInputError names comps or a component field. Caller data remain immutable.
func NewMixtureGe[T Float](f Family, comps []Component[T], k KijModel[T]) (*MixtureGe[T], error) {
	if err := badInput(len(comps) == 0 || len(comps) != k.n, "comps", "needs at least one component, as many as the kij model"); err != nil {
		return nil, err
	}
	for i := range comps {
		if err := checkComponent(&comps[i]); err != nil {
			return nil, err
		}
	}
	return &MixtureGe[T]{f, comps, k}, nil
}

// Count returns the dimensionless component count without errors.
func (m *MixtureGe[T]) Count() int { return len(m.comps) }

// Family returns the selected EOS family without errors.
func (m *MixtureGe[T]) Family() Family { return m.family }

// GeParams holds attraction A (Pa m^6/mol^2) and covolume B (m^3/mol).
type GeParams[T Float] struct{ A, B T }

// Reduced returns dimensionless A=a*p/(R*t)^2 and B=b*p/(R*t), unchecked t (K), p (Pa)>0.
func (g GeParams[T]) Reduced(t, p T) Reduced[T] {
	rt := fromF64[T](GasConstant) * t
	return Reduced[T]{g.A * p / (rt * rt), g.B * p / rt}
}

func gePure[T Float](m *MixtureGe[T], t T, w []T) error {
	n := m.Count()
	if err := checkMinLen("work", len(w), GeWork*n); err != nil {
		return err
	}
	for i, c := range m.comps {
		a, ea := PureA(m.family, &c, t)
		b, eb := PureB(m.family, &c)
		if err := firstError(ea, eb); err != nil {
			return err
		}
		w[2*n+i], w[3*n+i] = a, b
	}
	return nil
}

func geKij[T Float](m *MixtureGe[T], i, j int, t T) (T, error) {
	k := m.kij.Value(i, j, t)
	return k, badInput(!isFinite(k) || k >= 1, "kij", "k_ij(t) must be finite and < 1")
}

func geCheck[T Float](n int, ge T, lg []T) error {
	if err := firstError(checkFinite("ge", ge), badInput(len(lg) != n, "ln_gamma", "needs one entry for each component")); err != nil {
		return err
	}
	for _, v := range lg {
		if err := checkFinite("ln_gamma", v); err != nil {
			return err
		}
	}
	return nil
}

func geL[T Float](f Family) T {
	s, e := deltas[T](f)
	d := s - e
	if d == 0 {
		return 1
	}
	return ln1p(d/(1+e)) / d
}

// VdwAsymParams uses asymmetric kij(t), normalizing nonnegative amounts x.
// t in K>0; work>=GeWork*n. InvalidInputError names x,t,work,kij or a component field.
// Nonfinite output gives NoValueError. Work retains abar and bbar in its first 2*n entries.
func VdwAsymParams[T Float](m *MixtureGe[T], x []T, t T, w []T) (GeParams[T], error) {
	n := m.Count()
	total, e := checkFractions("x", x, n)
	if err := firstError(e, checkPositive("t", t)); err != nil {
		return GeParams[T]{}, err
	}
	if err := gePure(m, t, w); err != nil {
		return GeParams[T]{}, err
	}
	ai, bi := w[2*n:3*n], w[3*n:4*n]
	var a, b T
	for i, xi := range x {
		var sij, sji T
		for j, xj := range x {
			k, e1 := geKij(m, i, j, t)
			kr, e2 := geKij(m, j, i, t)
			if err := firstError(e1, e2); err != nil {
				return GeParams[T]{}, err
			}
			root := sqrt(ai[i] * ai[j])
			sij = T(sij) + T((xj/total)*(1-k)*root)
			sji = T(sji) + T((xj/total)*(1-kr)*root)
		}
		a = T(a) + T((xi/total)*sij)
		b = T(b) + T((xi/total)*bi[i])
		w[i], w[n+i] = sij+sji, bi[i]
	}
	a, ea := value(a)
	b, eb := value(b)
	return GeParams[T]{a, b}, firstError(ea, eb)
}

// HuronVidalParams uses caller ge (J/mol) and ln_gamma (dimensionless), t in K.
// Normalizes x; needs GeWork*n scratch retaining abar,bbar. Errors as VdwAsymParams,
// plus nonfinite ge, wrong/nonfinite ln_gamma; nonpositive attraction is NoValueError.
func HuronVidalParams[T Float](m *MixtureGe[T], x []T, t, ge T, lg, w []T) (GeParams[T], error) {
	n := m.Count()
	total, e := checkFractions("x", x, n)
	if err := firstError(e, checkPositive("t", t), geCheck(n, ge, lg)); err != nil {
		return GeParams[T]{}, err
	}
	if err := gePure(m, t, w); err != nil {
		return GeParams[T]{}, err
	}
	ai, bi := w[2*n:3*n], w[3*n:4*n]
	l, rt := geL[T](m.family), fromF64[T](GasConstant)*t
	var b T
	al := -ge / l
	for i, xi := range x {
		b = T(b) + T((xi/total)*bi[i])
		al = T(al) + T((xi/total)*ai[i]/bi[i])
	}
	a, err := value(b * al)
	if err = firstError(err, choose[error](a <= 0, &NoValueError{"the Huron-Vidal a is not greater than 0"}, nil)); err != nil {
		return GeParams[T]{}, err
	}
	for i := range n {
		w[i], err = value(T(bi[i]*al) + T(b*(ai[i]/bi[i]-rt*lg[i]/l)))
		if err != nil {
			return GeParams[T]{}, err
		}
		w[n+i] = bi[i]
	}
	return GeParams[T]{a, b}, nil
}

func wsE[T Float](m *MixtureGe[T], ai, bi []T, i, j int, t, rt T) (T, error) {
	k, err := geKij(m, i, j, t)
	ei, ej := bi[i]-ai[i]/rt, bi[j]-ai[j]/rt
	return .5 * (ei + ej) * (1 - k), err
}

// WongSandlerParams uses ge (J/mol), ln_gamma (dimensionless), t (K) and normalized x.
// Needs GeWork*n scratch retaining abar,bbar. Errors as HuronVidalParams and invalid kij(t).
// Singular D, nonfinite results, or nonpositive a,b give NoValueError.
func WongSandlerParams[T Float](m *MixtureGe[T], x []T, t, ge T, lg, w []T) (GeParams[T], error) {
	n := m.Count()
	total, e := checkFractions("x", x, n)
	if err := firstError(e, checkPositive("t", t), geCheck(n, ge, lg)); err != nil {
		return GeParams[T]{}, err
	}
	if err := gePure(m, t, w); err != nil {
		return GeParams[T]{}, err
	}
	ai, bi := w[2*n:3*n], w[3*n:4*n]
	l, rt := geL[T](m.family), fromF64[T](GasConstant)*t
	d, q := -ge/(l*rt), T(0)
	for i, xi := range x {
		d = T(d) + T((xi/total)*ai[i]/(bi[i]*rt))
		for j, xj := range x {
			ej, err := wsE(m, ai, bi, i, j, t, rt)
			if err != nil {
				return GeParams[T]{}, err
			}
			q = T(q) + T((xi/total)*(xj/total)*ej)
		}
	}
	if !isFinite(d) || d == 1 {
		return GeParams[T]{}, &NoValueError{"Wong-Sandler D must be finite and not 1"}
	}
	b, eb := value(q / (1 - d))
	a, ea := value(d * b * rt)
	if err := firstError(eb, ea); err != nil {
		return GeParams[T]{}, err
	}
	if b <= 0 || a <= 0 {
		return GeParams[T]{}, &NoValueError{"the Wong-Sandler a and b must be greater than 0"}
	}
	if err := wsPartials(m, x, t, total, rt, l, d, q, a, b, ai, bi, lg, w); err != nil {
		return GeParams[T]{}, err
	}
	return GeParams[T]{a, b}, nil
}

// LnPhiGe writes n dimensionless coefficients from the rule's retained work (at least 2*n).
// t (K), p (Pa), z, params.A, params.B must be positive and finite; z>B.
// InvalidInputError names t,p,z,params,work,out. Nonfinite outputs give NoValueError.
func LnPhiGe[T Float](m *MixtureGe[T], par GeParams[T], t, p, z T, w, out []T) error {
	n := m.Count()
	if err := firstError(checkPositive("t", t), checkPositive("p", p), checkPositive("z", z), checkPositive("params", par.A), checkPositive("params", par.B), checkMinLen("work", len(w), 2*n), checkMinLen("out", len(out), n)); err != nil {
		return err
	}
	r := par.Reduced(t, p)
	if err := badInput(z <= r.B, "z", "must be greater than B"); err != nil {
		return err
	}
	for i := range n {
		var err error
		out[i], err = alphaLnPhi(m.family, r, z, w[n+i]/par.B, w[i]/par.A)
		if err != nil {
			return err
		}
	}
	return nil
}

func wsPartials[T Float](m *MixtureGe[T], x []T, t, total, rt, l, d, q, a, b T, ai, bi, lg, w []T) error {
	n := m.Count()
	for i := range n {
		qi := -q
		for j, xj := range x {
			eij, e1 := wsE(m, ai, bi, i, j, t, rt)
			eji, e2 := wsE(m, ai, bi, j, i, t, rt)
			if err := firstError(e1, e2); err != nil {
				return err
			}
			qi = T(qi) + T((xj/total)*(eij+eji))
		}
		di := ai[i]/(bi[i]*rt) - lg[i]/l
		bb := T(b) + T((qi-b*(1-di))/(1-d))
		var err error
		w[n+i], err = value(bb)
		if err != nil {
			return err
		}
		w[i], err = value(rt * T(T(di*b)+T(d*bb)))
		if err != nil {
			return err
		}
	}
	return nil
}
