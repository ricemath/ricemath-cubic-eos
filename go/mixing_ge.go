package cubiceos

// GeMethod selects the mixing rule of GeParams.
type GeMethod int

const (
	// GeVdwAsym is the van der Waals one-fluid rule with the asymmetric k_ij(T); ge and lnGamma are not used.
	GeVdwAsym GeMethod = iota
	// GeHuronVidal is the Huron-Vidal rule from ge and lnGamma.
	GeHuronVidal
	// GeWongSandler is the Wong-Sandler rule from ge, lnGamma and k_ij(T).
	GeWongSandler
)

// KijModel is an interaction matrix k_ij(T) = A_ij + B_ij T + C_ij / T; it need not be symmetric.
// The slices are borrowed and must stay unchanged while the model is used.
type KijModel[T Float] struct {
	n       int
	a, b, c []T
}

// NewKijModel checks and makes a model for n components. a (dimensionless), b (1/K) and c (K) are each
// empty (all zeros) or row-major n*n. InvalidInputError: n below 1 (n), a bad length, a nonfinite entry
// or a nonzero diagonal entry (kij_a, kij_b or kij_c).
func NewKijModel[T Float](n int, a, b, c []T) (*KijModel[T], error) {
	if err := badInput(n < 1, "n", "needs at least one component"); err != nil {
		return nil, err
	}
	for _, p := range []struct {
		name string
		s    []T
	}{{"kij_a", a}, {"kij_b", b}, {"kij_c", c}} {
		if err := badInput(len(p.s) != 0 && len(p.s) != n*n, p.name, "needs 0 or n * n entries"); err != nil {
			return nil, err
		}
		for idx, v := range p.s {
			if err := firstError(checkFinite(p.name, v), badInput(idx/n == idx%n && v != 0, p.name, "the diagonal must be 0")); err != nil {
				return nil, err
			}
		}
	}
	return &KijModel[T]{n, a, b, c}, nil
}

func geAt[T Float](s []T, idx int) T {
	if idx < len(s) {
		return s[idx]
	}
	return 0
}

// Value returns k_ij at t in K: A_ij + B_ij t + C_ij / t, unchecked. An index outside the matrix gives 0.
func (k *KijModel[T]) Value(i, j int, t T) T {
	if i < 0 || j < 0 || i >= k.n || j >= k.n {
		return 0
	}
	idx := i*k.n + j
	var cterm T
	if c := geAt(k.c, idx); c != 0 {
		cterm = c / t
	}
	return T(geAt(k.a, idx)+T(geAt(k.b, idx)*t)) + cterm
}

// KijValue returns k_ij of the pair (i, j) at t in K for the model A + B t + C / t of NewKijModel.
// InvalidInputError: the checks of NewKijModel, then i or j not below n (names i and j).
func KijValue[T Float](n int, a, b, c []T, i, j int, t T) (T, error) {
	k, err := NewKijModel(n, a, b, c)
	if err != nil {
		return 0, err
	}
	if err := firstError(badInput(i < 0 || i >= n, "i", "the index is not below n"), badInput(j < 0 || j >= n, "j", "the index is not below n")); err != nil {
		return 0, err
	}
	return k.Value(i, j, t), nil
}

// GeValues holds the mixing-rule results a in Pa m^6/mol^2 and b in m^3/mol.
type GeValues[T Float] struct{ A, B T }

func geKij[T Float](k *KijModel[T], i, j int, t T) (T, error) {
	v := k.Value(i, j, t)
	return v, badInput(!isFinite(v) || v >= 1, "kij", "k_ij(t) must be finite and < 1")
}

func geLConst[T Float](f Family) T {
	d1, d2 := deltas[T](f)
	d := d1 - d2
	if d == 0 {
		return 1
	}
	return ln1p(d/(1+d2)) / d
}

// GeParams returns a and b of the mixing rule method for mole fractions x (normalized inside) at t in K.
// ge is the molar excess Gibbs energy in J/mol and lnGamma the n values of ln gamma_i; GeVdwAsym ignores both.
// InvalidInputError: method, x, t, ge, lnGamma, the components, kij (k_ij(t) not finite or >= 1).
// NoValueError: a result that is not finite, or a rule value that is not greater than 0.
func GeParams[T Float](method GeMethod, f Family, comps []Component[T], kij *KijModel[T], x []T, t, ge T, lnGamma []T) (GeValues[T], error) {
	n := len(comps)
	if err := firstError(badInput(n == 0 || kij == nil || kij.n != n, "comps", "needs at least one component, as many as the kij model"), badInput(method < GeVdwAsym || method > GeWongSandler, "method", "the code is not 0, 1 or 2")); err != nil {
		return GeValues[T]{}, err
	}
	for i := range comps {
		if err := checkComponent(&comps[i]); err != nil {
			return GeValues[T]{}, err
		}
	}
	total, err := checkFractions("x", x, n)
	if err != nil {
		return GeValues[T]{}, err
	}
	if err := checkPositive("t", t); err != nil {
		return GeValues[T]{}, err
	}
	if method != GeVdwAsym {
		if err := firstError(checkFinite("ge", ge), badInput(len(lnGamma) != n, "ln_gamma", "needs one entry for each component")); err != nil {
			return GeValues[T]{}, err
		}
		for _, v := range lnGamma {
			if err := checkFinite("ln_gamma", v); err != nil {
				return GeValues[T]{}, err
			}
		}
	}
	ai, bi := make([]T, n), make([]T, n)
	for i := range comps {
		var ea, eb error
		if ai[i], ea = PureA(f, &comps[i], t); ea == nil {
			bi[i], eb = PureB(f, &comps[i])
		}
		if err := firstError(ea, eb); err != nil {
			return GeValues[T]{}, err
		}
	}
	switch method {
	case GeVdwAsym:
		return geVdw(kij, x, total, t, ai, bi)
	case GeHuronVidal:
		return geHuronVidal(f, x, total, ge, ai, bi)
	case GeWongSandler:
		return geWongSandler(f, kij, x, total, t, ge, ai, bi)
	}
	return GeValues[T]{}, &NoValueError{"unknown mixing method"}
}

func geVdw[T Float](kij *KijModel[T], x []T, total, t T, ai, bi []T) (GeValues[T], error) {
	var a, b T
	for i, xi := range x {
		xi /= total
		var sum T
		for j, xj := range x {
			k, err := geKij(kij, i, j, t)
			if err != nil {
				return GeValues[T]{}, err
			}
			sum = T(sum) + T(xj/total*(1-k)*sqrt(ai[i]*ai[j]))
		}
		a = T(a) + T(xi*sum)
		b = T(b) + T(xi*bi[i])
	}
	a, ea := value(a)
	b, eb := value(b)
	return GeValues[T]{a, b}, firstError(ea, eb)
}

func geHuronVidal[T Float](f Family, x []T, total, ge T, ai, bi []T) (GeValues[T], error) {
	l := geLConst[T](f)
	var b T
	alpha := -ge / l
	for i, xi := range x {
		xi /= total
		b = T(b) + T(xi*bi[i])
		alpha = T(alpha) + T(xi*ai[i]/bi[i])
	}
	a, err := value(b * alpha)
	if err != nil {
		return GeValues[T]{}, err
	}
	if a <= 0 {
		return GeValues[T]{}, &NoValueError{"the Huron-Vidal a is not greater than 0"}
	}
	return GeValues[T]{a, b}, nil
}

func geWongSandler[T Float](f Family, kij *KijModel[T], x []T, total, t, ge T, ai, bi []T) (GeValues[T], error) {
	l := geLConst[T](f)
	rt := fromF64[T](GasConstant) * t
	d := -ge / (l * rt)
	var q T
	for i, xi := range x {
		xi /= total
		d = T(d) + T(xi*ai[i]/(bi[i]*rt))
		for j, xj := range x {
			k, err := geKij(kij, i, j, t)
			if err != nil {
				return GeValues[T]{}, err
			}
			ei, ej := bi[i]-ai[i]/rt, bi[j]-ai[j]/rt
			q = T(q) + T(xi*(xj/total)*(fromF64[T](0.5)*(ei+ej)*(1-k)))
		}
	}
	if !isFinite(d) || d == 1 {
		return GeValues[T]{}, &NoValueError{"Wong-Sandler D must be finite and not 1"}
	}
	b, eb := value(q / (1 - d))
	a, ea := value(d * b * rt)
	if err := firstError(eb, ea); err != nil {
		return GeValues[T]{}, err
	}
	if b <= 0 || a <= 0 {
		return GeValues[T]{}, &NoValueError{"the Wong-Sandler a and b must be greater than 0"}
	}
	return GeValues[T]{a, b}, nil
}

// GeLnPhi writes n dimensionless log fugacity coefficients and returns Z for phase.
// Inputs and errors are those of GeParams, followed by positive p (Pa), out length n,
// and the root selection of ZPhase. The method uses the partial molar derivatives
// of a and b from the mixing-rule formulas in src/mixing_ge.rs.
func GeLnPhi[T Float](method GeMethod, f Family, comps []Component[T], kij *KijModel[T], x []T, t, p T, phase Phase, ge T, lnGamma, out []T) (T, error) {
	params, err := GeParams(method, f, comps, kij, x, t, ge, lnGamma)
	if err != nil {
		return 0, err
	}
	if err = firstError(checkPositive("p", p), checkMinLen("out", len(out), len(comps))); err != nil {
		return 0, err
	}
	rt := fromF64[T](GasConstant) * t
	r := Reduced[T]{params.A * p / (rt * rt), params.B * p / rt}
	z, err := ZPhase(f, r.A, r.B, phase)
	if err != nil {
		return 0, err
	}
	total, _ := checkFractions("x", x, len(comps))
	ai, bi := make([]T, len(comps)), make([]T, len(comps))
	for i := range comps {
		ai[i], _ = PureA(f, &comps[i], t)
		bi[i], _ = PureB(f, &comps[i])
	}
	d1, d2 := deltas[T](f)
	q := T(r.B/(z-r.B)) - (r.A*z)/(T(z+T(d1*r.B))*T(z+T(d2*r.B)))
	l, lzb := r.LogTerm(f, z), r.LnZMinusB(z)
	for i := range comps {
		abar, bbar := gePartials(method, f, kij, x, total, t, lnGamma, params, ai, bi, i)
		br := bbar / params.B
		out[i], err = value(T(T(br*q)-lzb) - T(T((r.A/r.B)*(abar/params.A-br))*l))
		if err != nil {
			return 0, err
		}
	}
	return z, nil
}

func gePartials[T Float](method GeMethod, f Family, kij *KijModel[T], x []T, total, t T, lnGamma []T, params GeValues[T], ai, bi []T, i int) (T, T) {
	if method == GeVdwAsym {
		var abar T
		for j, xj := range x {
			kijv, _ := geKij(kij, i, j, t)
			kjiv, _ := geKij(kij, j, i, t)
			abar = T(abar) + T((xj/total)*sqrt(ai[i]*ai[j])*T(T(1-kijv)+T(1-kjiv)))
		}
		return abar, bi[i]
	}
	rt, l := fromF64[T](GasConstant)*t, geLConst[T](f)
	if method == GeHuronVidal {
		return T(bi[i]*(params.A/params.B)) + T(params.B*T(ai[i]/bi[i]-rt*lnGamma[i]/l)), bi[i]
	}
	d := params.A / (params.B * rt)
	q := params.B * T(1-d)
	qi := -q
	for j, xj := range x {
		kijv, _ := geKij(kij, i, j, t)
		kjiv, _ := geKij(kij, j, i, t)
		e := fromF64[T](0.5) * T(T(bi[i]-ai[i]/rt)+T(bi[j]-ai[j]/rt))
		qi = T(qi) + T((xj/total)*T(T(e*T(1-kijv))+T(e*T(1-kjiv))))
	}
	di := T(ai[i]/(bi[i]*rt)) - lnGamma[i]/l
	bbar := T(params.B) + T(T(qi-T(params.B*T(1-di)))/T(1-d))
	return rt * T(T(di*params.B)+T(d*bbar)), bbar
}
