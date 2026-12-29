package cubiceos

// AlphaKind selects the alpha form of AlphaForm.
type AlphaKind int

const (
	// AlphaRk1949 is Redlich-Kwong 1949, alpha = (T/Tc)^(-1/2); use it with FamilySrk.
	AlphaRk1949 AlphaKind = iota
	// AlphaTwu is the Twu form with the caller parameters P1 = L, P2 = M and P3 = N.
	AlphaTwu
	// AlphaMathiasCopeman is the Mathias-Copeman form with P1 = c1, P2 = c2 and P3 = c3.
	AlphaMathiasCopeman
)

// AlphaForm is an alpha form and its parameters; the zero value is Redlich-Kwong 1949.
type AlphaForm[T Float] struct {
	Kind       AlphaKind
	P1, P2, P3 T
}

// AlphaDerivs is a value and its first and second derivatives with respect to T in K.
type AlphaDerivs[T Float] struct{ Value, D1, D2 T }

// AlphaConditions holds t in K, p in Pa and the phase of a mixture call.
type AlphaConditions[T Float] struct {
	T, P  T
	Phase Phase
}

// AlphaWork is the number of scratch entries per component that the mixture alpha calls need.
const AlphaWork = 2

func alphaPow[T Float](u, e T) T { return exp(e * ln(u)) }

func checkParam[T Float](name string, p T) error {
	return badInput(!isFinite(p), name, "must be finite")
}

// AlphaDerivations returns the dimensionless alpha at t and its derivatives per K; tc, t in K.
// InvalidInputError checks tc, t, the form parameters and the Mathias-Copeman base; NoValueError marks nonfinite results.
func AlphaDerivations[T Float](form AlphaForm[T], tc, t T) (AlphaDerivs[T], error) {
	if err := firstError(checkPositive("tc", tc), checkPositive("t", t)); err != nil {
		return AlphaDerivs[T]{}, err
	}
	u := t / tc
	half := fromF64[T](0.5)
	var v, d1, d2 T
	switch form.Kind {
	case AlphaRk1949:
		r := 1 / sqrt(u)
		v, d1, d2 = r, -half*r/u, fromF64[T](0.75)*r/(u*u)
	case AlphaTwu:
		l, m, n := form.P1, form.P2, form.P3
		if err := firstError(checkParam("l", l), checkParam("m", m), checkParam("n", n)); err != nil {
			return AlphaDerivs[T]{}, err
		}
		e1, e2 := n*(m-1), n*m
		pe := alphaPow(u, e2)
		al := alphaPow(u, e1) * exp(l*(1-pe))
		g := (e1 - l*e2*pe) / u
		gp := (-e1 - l*e2*(e2-1)*pe) / (u * u)
		v, d1, d2 = al, al*g, al*(g*g+gp)
	case AlphaMathiasCopeman:
		c1, c2, c3 := form.P1, form.P2, form.P3
		if err := firstError(checkParam("c1", c1), checkParam("c2", c2), checkParam("c3", c3)); err != nil {
			return AlphaDerivs[T]{}, err
		}
		if u >= 1 {
			c2, c3 = 0, 0
		}
		s := sqrt(u)
		w := 1 - s
		f := 1 + w*(c1+w*(c2+w*c3))
		if f <= 0 || !isFinite(f) {
			return AlphaDerivs[T]{}, &InvalidInputError{Name: "t", Reason: "the Mathias-Copeman base must be > 0"}
		}
		q := c1 + w*(2*c2+w*3*c3)
		fp := -q / (2 * s)
		fpp := (2*c2+6*c3*w)/(4*u) + q/(4*s*u)
		v, d1, d2 = f*f, 2*f*fp, 2*(fp*fp+f*fpp)
	default:
		return AlphaDerivs[T]{}, &InvalidInputError{Name: "form", Reason: "unknown alpha form"}
	}
	return alphaTemperatureDerivs(AlphaDerivs[T]{v, d1, d2}, tc)
}

// alphaTemperatureDerivs converts reduced-temperature derivatives to derivatives per K.
func alphaTemperatureDerivs[T Float](d AlphaDerivs[T], tc T) (AlphaDerivs[T], error) {
	var out AlphaDerivs[T]
	var e1, e2, e3 error
	out.Value, e1 = value(d.Value)
	out.D1, e2 = value(d.D1 / tc)
	out.D2, e3 = value(d.D2 / (tc * tc))
	if err := firstError(e1, e2, e3); err != nil {
		return AlphaDerivs[T]{}, err
	}
	return out, nil
}

// PureADerivations returns a(T) in Pa m^6/mol^2 and its derivatives per K and per K^2 for the alpha form; t in K.
// InvalidInputError checks comp, t and the form; NoValueError marks nonfinite results.
func PureADerivations[T Float](f Family, form AlphaForm[T], c *Component[T], t T) (AlphaDerivs[T], error) {
	if err := checkComponent(c); err != nil {
		return AlphaDerivs[T]{}, err
	}
	al, err := AlphaDerivations(form, c.Tc, t)
	if err != nil {
		return AlphaDerivs[T]{}, err
	}
	rtc := fromF64[T](GasConstant) * c.Tc
	ac := OmegaA[T](f) * rtc * rtc / c.Pc
	var out AlphaDerivs[T]
	var e1, e2, e3 error
	out.Value, e1 = value(ac * al.Value)
	out.D1, e2 = value(ac * al.D1)
	out.D2, e3 = value(ac * al.D2)
	if err := firstError(e1, e2, e3); err != nil {
		return AlphaDerivs[T]{}, err
	}
	return out, nil
}

func alphaPureB[T Float](f Family, c *Component[T]) T {
	return OmegaB[T](f) * fromF64[T](GasConstant) * c.Tc / c.Pc
}

func alphaPressureFrom[T Float](f Family, a, b, t, v T) (T, error) {
	if err := checkPositive("v", v); err != nil {
		return 0, err
	}
	if v <= b {
		return 0, &InvalidInputError{Name: "v", Reason: "must be greater than b"}
	}
	d1, d2 := deltas[T](f)
	return value(fromF64[T](GasConstant)*t/(v-b) - a/((v+d1*b)*(v+d2*b)))
}

// PressureAlpha returns the pressure in Pa of a pure fluid with the alpha form; t in K, v in m^3/mol.
// InvalidInputError checks comp, t, v and v > b; NoValueError marks nonfinite results.
func PressureAlpha[T Float](f Family, form AlphaForm[T], c *Component[T], t, v T) (T, error) {
	a, err := PureADerivations(f, form, c, t)
	if err != nil {
		return 0, err
	}
	return alphaPressureFrom(f, a.Value, alphaPureB(f, c), t, v)
}

func alphaReducedPure[T Float](f Family, form AlphaForm[T], c *Component[T], t, p T) (Reduced[T], error) {
	if err := checkPositive("p", p); err != nil {
		return Reduced[T]{}, err
	}
	a, err := PureADerivations(f, form, c, t)
	if err != nil {
		return Reduced[T]{}, err
	}
	rt := fromF64[T](GasConstant) * t
	return Reduced[T]{a.Value * p / (rt * rt), alphaPureB(f, c) * p / rt}, nil
}

// ZAlpha returns the dimensionless compressibility factor of a pure fluid with the alpha form; t in K, p in Pa.
// InvalidInputError checks comp, t, p and the form; NoValueError and NoConvergenceError come from the root solver.
func ZAlpha[T Float](f Family, form AlphaForm[T], c *Component[T], t, p T, phase Phase) (T, error) {
	r, err := alphaReducedPure(f, form, c, t, p)
	if err != nil {
		return 0, err
	}
	return ZPhase(f, r.A, r.B, phase)
}

func alphaLnPhiCore[T Float](f Family, r Reduced[T], z, bi, twoSxaOverA T) (T, error) {
	d1, d2 := deltas[T](f)
	l := r.LogTerm(f, z)
	lzb := r.LnZMinusB(z)
	q := r.B/(z-r.B) - (r.A*z)/((z+d1*r.B)*(z+d2*r.B))
	ab := r.A / r.B
	return value((bi*q - lzb) - ab*(twoSxaOverA-bi)*l)
}

// LnPhiAlpha returns the dimensionless ln fugacity coefficient and Z of a pure fluid with the alpha form.
// InvalidInputError checks comp, t, p and the form; NoValueError and NoConvergenceError come from the root solver.
func LnPhiAlpha[T Float](f Family, form AlphaForm[T], c *Component[T], t, p T, phase Phase) (lnPhi, z T, err error) {
	r, err := alphaReducedPure(f, form, c, t, p)
	if err != nil {
		return 0, 0, err
	}
	z, err = ZPhase(f, r.A, r.B, phase)
	if err != nil {
		return 0, 0, err
	}
	lnPhi, err = alphaLnPhiCore(f, r, z, 1, 2)
	return lnPhi, z, err
}

// alphaKij returns the symmetric kij of the mixture, 0 for an index outside the matrix.
func alphaKij[T Float](mix *Mixture[T], i, j int) T {
	n := len(mix.comps)
	if i < 0 || j < 0 || i >= n || j >= n || len(mix.kij) != n*n {
		return 0
	}
	return mix.kij[i*n+j]
}

func alphaMixtureTerms[T Float](mix *Mixture[T], forms []AlphaForm[T], x []T, t T, work []T) (a, b T, err error) {
	n := len(mix.comps)
	sum, err := checkFractions("x", x, n)
	err = firstError(err, checkPositive("t", t), checkMinLen("forms", len(forms), n), checkMinLen("work", len(work), AlphaWork*n))
	if err != nil {
		return 0, 0, err
	}
	ai, sxa := work[:n], work[n:2*n]
	for i := range mix.comps {
		d, e := PureADerivations(mix.family, forms[i], &mix.comps[i], t)
		if e != nil {
			return 0, 0, e
		}
		ai[i] = d.Value
	}
	for i := range mix.comps {
		var acc T
		for j := range mix.comps {
			acc += (x[j] / sum) * (1 - alphaKij(mix, i, j)) * sqrt(ai[i]*ai[j])
		}
		sxa[i] = acc
		a += (x[i] / sum) * acc
		b += (x[i] / sum) * alphaPureB(mix.family, &mix.comps[i])
	}
	a, err = value(a)
	return a, b, err
}

// MixturePressureAlpha returns the mixture pressure in Pa with one alpha form per component; t in K, v in m^3/mol.
// work needs AlphaWork*n entries. InvalidInputError checks x, t, v, forms and work.
func MixturePressureAlpha[T Float](mix *Mixture[T], forms []AlphaForm[T], x []T, t, v T, work []T) (T, error) {
	a, b, err := alphaMixtureTerms(mix, forms, x, t, work)
	if err != nil {
		return 0, err
	}
	return alphaPressureFrom(mix.family, a, b, t, v)
}

func alphaMixtureReduced[T Float](mix *Mixture[T], forms []AlphaForm[T], x []T, c AlphaConditions[T], work []T) (r Reduced[T], a T, err error) {
	if pressureErr := checkPositive("p", c.P); pressureErr != nil {
		return r, 0, pressureErr
	}
	a, b, err := alphaMixtureTerms(mix, forms, x, c.T, work)
	if err != nil {
		return r, 0, err
	}
	rt := fromF64[T](GasConstant) * c.T
	return Reduced[T]{a * c.P / (rt * rt), b * c.P / rt}, a, nil
}

// MixtureZAlpha returns the dimensionless Z of a mixture with one alpha form per component.
// work needs AlphaWork*n entries. InvalidInputError checks x, t, p, forms and work.
func MixtureZAlpha[T Float](mix *Mixture[T], forms []AlphaForm[T], x []T, c AlphaConditions[T], work []T) (T, error) {
	r, _, err := alphaMixtureReduced(mix, forms, x, c, work)
	if err != nil {
		return 0, err
	}
	return ZPhase(mix.family, r.A, r.B, c.Phase)
}

// MixtureLnPhiAlpha writes the n dimensionless ln fugacity coefficients to out and returns Z.
// work needs AlphaWork*n entries. InvalidInputError checks x, t, p, forms, work and out.
func MixtureLnPhiAlpha[T Float](mix *Mixture[T], forms []AlphaForm[T], x []T, c AlphaConditions[T], work, out []T) (T, error) {
	n := len(mix.comps)
	if err := checkMinLen("out", len(out), n); err != nil {
		return 0, err
	}
	r, a, err := alphaMixtureReduced(mix, forms, x, c, work)
	if err != nil {
		return 0, err
	}
	z, err := ZPhase(mix.family, r.A, r.B, c.Phase)
	if err != nil {
		return 0, err
	}
	b := r.B * fromF64[T](GasConstant) * c.T / c.P
	for i := range mix.comps {
		bi := alphaPureB(mix.family, &mix.comps[i]) / b
		v, e := alphaLnPhiCore(mix.family, r, z, bi, (2*work[n+i])/a)
		if e != nil {
			return 0, e
		}
		out[i] = v
	}
	return z, nil
}
