package cubiceos

// AlphaWork is the number of scratch entries per component for explicit alpha mixtures.
const AlphaWork = 2

// AlphaKind selects the temperature function, with caller-supplied parameters.
type AlphaKind int

// Alpha forms: RK1949 has no parameters; Twu uses L,M,N; Mathias-Copeman uses c1,c2,c3.
const (
	AlphaRk1949 AlphaKind = iota
	AlphaTwu
	AlphaMathiasCopeman
)

// AlphaForm holds a kind and its three dimensionless parameters P1,P2,P3.
// The zero value is Redlich-Kwong 1949. No parameter table is supplied.
type AlphaForm[T Float] struct {
	Kind       AlphaKind
	P1, P2, P3 T
}

// AlphaDerivatives holds a value and its first and second temperature derivatives.
// Alpha is dimensionless; attraction is Pa m^6/mol^2; derivatives divide by K and K^2.
type AlphaDerivatives[T Float] struct{ Value, D1, D2 T }

// AlphaFugacity holds dimensionless ln(phi) and compressibility Z.
type AlphaFugacity[T Float] struct{ LnPhi, Z T }

// Conditions holds temperature (K), pressure (Pa), and the requested root phase.
type Conditions[T Float] struct {
	T, P  T
	Phase Phase
}

// AlphaDerivs returns alpha and two T derivatives at finite positive tc,t (K).
// InvalidInputError names tc, t, a nonfinite parameter, or an unknown form;
// Mathias-Copeman requires a positive base. Overflow returns NoValueError.
func AlphaDerivs[T Float](form AlphaForm[T], tc, t T) (AlphaDerivatives[T], error) {
	if err := firstError(checkPositive("tc", tc), checkPositive("t", t)); err != nil {
		return AlphaDerivatives[T]{}, err
	}
	u := t / tc
	var v, d1, d2 T
	switch form.Kind {
	case AlphaRk1949:
		v = 1 / sqrt(u)
		d1 = -.5 * v / u
		d2 = .75 * v / (u * u)
	case AlphaTwu, AlphaMathiasCopeman:
		names := [3]string{"l", "m", "n"}
		if form.Kind == AlphaMathiasCopeman {
			names = [3]string{"c1", "c2", "c3"}
		}
		for i, p := range []T{form.P1, form.P2, form.P3} {
			if err := checkFinite(names[i], p); err != nil {
				return AlphaDerivatives[T]{}, err
			}
		}
		if form.Kind == AlphaTwu {
			v, d1, d2 = twuDerivs(form, u)
		} else {
			var err error
			v, d1, d2, err = mcDerivs(form, u)
			if err != nil {
				return AlphaDerivatives[T]{}, err
			}
		}
	default:
		return AlphaDerivatives[T]{}, &InvalidInputError{"form", "unknown alpha kind"}
	}
	return alphaValues(v, d1/tc, d2/(tc*tc))
}

func alphaValues[T Float](v, d1, d2 T) (AlphaDerivatives[T], error) {
	v, e1 := value(v)
	d1, e2 := value(d1)
	d2, e3 := value(d2)
	return AlphaDerivatives[T]{v, d1, d2}, firstError(e1, e2, e3)
}

func twuDerivs[T Float](f AlphaForm[T], u T) (v, d1, d2 T) {
	l, m, n := f.P1, f.P2, f.P3
	e1, e2 := n*(m-1), n*m
	pe := exp(e2 * ln(u))
	v = exp(e1*ln(u)) * exp(l*(1-pe))
	g := (e1 - l*e2*pe) / u
	gp := (-e1 - l*e2*(e2-1)*pe) / (u * u)
	return v, v * g, v * T(T(g*g)+gp)
}

func mcDerivs[T Float](f AlphaForm[T], u T) (v, d1, d2 T, err error) {
	c1, c2, c3 := f.P1, f.P2, f.P3
	if u >= 1 {
		c2, c3 = 0, 0
	}
	s := sqrt(u)
	w := 1 - s
	base := T(1) + T(w*T(c1+T(w*T(c2+T(w*c3)))))
	if err = badInput(!isFinite(base) || base <= 0, "t", "the Mathias-Copeman base must be > 0"); err != nil {
		return
	}
	q := T(c1) + T(w*T(T(2*c2)+T(w*3*c3)))
	fp := -q / (2 * s)
	fpp := T(T(T(2*c2)+T(6*c3*w))/(4*u)) + T(q/(4*s*u))
	return base * base, 2 * base * fp, 2 * T(T(fp*fp)+T(base*fpp)), nil
}

// PureADerivs returns attraction and two T derivatives for a checked component.
// Component Tc (K), Pc (Pa), Omega [-1,3]; t in K. Errors as AlphaDerivs and PureA.
func PureADerivs[T Float](f Family, form AlphaForm[T], c *Component[T], t T) (AlphaDerivatives[T], error) {
	if err := checkComponent(c); err != nil {
		return AlphaDerivatives[T]{}, err
	}
	al, err := AlphaDerivs(form, c.Tc, t)
	if err != nil {
		return al, err
	}
	rtc := fromF64[T](GasConstant) * c.Tc
	ac := OmegaA[T](f) * rtc * rtc / c.Pc
	return alphaValues(ac*al.Value, ac*al.D1, ac*al.D2)
}

func alphaB[T Float](f Family, c *Component[T]) T {
	return OmegaB[T](f) * fromF64[T](GasConstant) * c.Tc / c.Pc
}

func alphaPressure[T Float](f Family, a, b, t, v T) (T, error) {
	if err := firstError(checkPositive("v", v), badInput(v <= b, "v", "must be greater than b")); err != nil {
		return 0, err
	}
	d1, d2 := deltas[T](f)
	return value(fromF64[T](GasConstant)*t/(v-b) - a/(T(v+T(d1*b))*T(v+T(d2*b))))
}

// PressureAlpha returns pure pressure (Pa) from t (K), v (m^3/mol)>b.
// Errors as PureADerivs, plus invalid v and NoValueError on overflow.
func PressureAlpha[T Float](f Family, form AlphaForm[T], c *Component[T], t, v T) (T, error) {
	a, err := PureADerivs(f, form, c, t)
	if err != nil {
		return 0, err
	}
	return alphaPressure(f, a.Value, alphaB(f, c), t, v)
}

func alphaReduced[T Float](f Family, form AlphaForm[T], c *Component[T], t, p T) (Reduced[T], error) {
	if err := checkPositive("p", p); err != nil {
		return Reduced[T]{}, err
	}
	a, err := PureADerivs(f, form, c, t)
	if err != nil {
		return Reduced[T]{}, err
	}
	return (GeParams[T]{a.Value, alphaB(f, c)}).Reduced(t, p), nil
}

// ZAlpha returns dimensionless pure Z at t (K), p (Pa)>0 and the chosen phase.
// Errors as PureADerivs, invalid p, or ZPhase.
func ZAlpha[T Float](f Family, form AlphaForm[T], c *Component[T], t, p T, phase Phase) (T, error) {
	r, err := alphaReduced(f, form, c, t, p)
	if err != nil {
		return 0, err
	}
	return ZPhase(f, r.A, r.B, phase)
}

func alphaLnPhi[T Float](f Family, r Reduced[T], z, bi, abar T) (T, error) {
	d1, d2 := deltas[T](f)
	q := r.B/(z-r.B) - (r.A*z)/(T(z+T(d1*r.B))*T(z+T(d2*r.B)))
	return value((T(bi*q) - r.LnZMinusB(z)) - (r.A/r.B)*(abar-bi)*r.LogTerm(f, z))
}

// LnPhiAlpha returns pure ln(phi) and Z (dimensionless) at t (K), p (Pa)>0.
// Errors as ZAlpha, or NoValueError for a nonfinite coefficient.
func LnPhiAlpha[T Float](f Family, form AlphaForm[T], c *Component[T], t, p T, phase Phase) (AlphaFugacity[T], error) {
	r, err := alphaReduced(f, form, c, t, p)
	if err != nil {
		return AlphaFugacity[T]{}, err
	}
	z, err := ZPhase(f, r.A, r.B, phase)
	if err != nil {
		return AlphaFugacity[T]{}, err
	}
	phi, err := alphaLnPhi(f, r, z, 1, 2)
	return AlphaFugacity[T]{phi, z}, err
}

func alphaMixture[T Float](m *Mixture[T], forms []AlphaForm[T], x []T, t T, work []T) (GeParams[T], error) {
	total, e := checkFractions("x", x, m.Count())
	n := m.Count()
	if err := firstError(e, checkPositive("t", t), checkMinLen("forms", len(forms), n), checkMinLen("work", len(work), AlphaWork*n)); err != nil {
		return GeParams[T]{}, err
	}
	ai, sxa := work[:n], work[n:2*n]
	for i, c := range m.comps {
		a, err := PureADerivs(m.family, forms[i], &c, t)
		if err != nil {
			return GeParams[T]{}, err
		}
		ai[i] = a.Value
	}
	var a, b T
	for i, xi := range x {
		var acc T
		for j, xj := range x {
			acc = T(acc) + T((xj/total)*(1-m.Kij(i, j))*sqrt(ai[i]*ai[j]))
		}
		sxa[i] = acc
		a = T(a) + T((xi/total)*acc)
		b = T(b) + T((xi/total)*alphaB(m.family, &m.comps[i]))
	}
	a, err := value(a)
	return GeParams[T]{a, b}, err
}

// MixturePressureAlpha returns Pa from normalized amounts x, t (K), v (m^3/mol)>b.
// Requires n forms, AlphaWork*n scratch. Errors name x,t,forms,work,v or a component/form; overflow is NoValueError.
func MixturePressureAlpha[T Float](m *Mixture[T], forms []AlphaForm[T], x []T, t, v T, work []T) (T, error) {
	ab, err := alphaMixture(m, forms, x, t, work)
	if err != nil {
		return 0, err
	}
	return alphaPressure(m.family, ab.A, ab.B, t, v)
}

func alphaMixReduced[T Float](m *Mixture[T], forms []AlphaForm[T], x []T, c Conditions[T], work []T) (Reduced[T], T, error) {
	if err := checkPositive("p", c.P); err != nil {
		return Reduced[T]{}, 0, err
	}
	ab, err := alphaMixture(m, forms, x, c.T, work)
	if err != nil {
		return Reduced[T]{}, 0, err
	}
	return ab.Reduced(c.T, c.P), ab.A, nil
}

// MixtureZAlpha returns dimensionless Z at Conditions (K,Pa,phase), normalizing x.
// Errors as MixturePressureAlpha without v, plus invalid p or ZPhase errors.
func MixtureZAlpha[T Float](m *Mixture[T], forms []AlphaForm[T], x []T, c Conditions[T], work []T) (T, error) {
	r, _, err := alphaMixReduced(m, forms, x, c, work)
	if err != nil {
		return 0, err
	}
	return ZPhase(m.family, r.A, r.B, c.Phase)
}

// MixtureLnPhiAlpha writes n dimensionless ln(phi) values and returns Z.
// Conditions use K, Pa; errors as MixtureZAlpha, and out shorter than n.
func MixtureLnPhiAlpha[T Float](m *Mixture[T], forms []AlphaForm[T], x []T, c Conditions[T], work, out []T) (T, error) {
	n := m.Count()
	if err := checkMinLen("out", len(out), n); err != nil {
		return 0, err
	}
	r, a, err := alphaMixReduced(m, forms, x, c, work)
	if err != nil {
		return 0, err
	}
	z, err := ZPhase(m.family, r.A, r.B, c.Phase)
	if err != nil {
		return 0, err
	}
	b := r.B * fromF64[T](GasConstant) * c.T / c.P
	for i, comp := range m.comps {
		out[i], err = alphaLnPhi(m.family, r, z, alphaB(m.family, &comp)/b, 2*work[n+i]/a)
		if err != nil {
			return 0, err
		}
	}
	return z, nil
}
