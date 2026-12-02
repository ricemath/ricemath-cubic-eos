package cubiceos

// Mixture holds a family, components (Tc in K, Pc in Pa), and dimensionless kij.
// Construct with NewMixture to validate inputs before applying the mixing rule.
// Input slices are borrowed and must remain unchanged while the mixture is used.
type Mixture[T Float] struct {
	family Family
	comps  []Component[T]
	kij    []T
}

// NewMixture checks components, then kij for a_ij=(1-kij)sqrt(ai)sqrt(aj).
// InvalidInputError names comps if empty, then tc, pc, omega in component order,
// then kij unless empty or n*n finite entries <1, symmetric, with zero diagonal.
func NewMixture[T Float](f Family, comps []Component[T], kij []T) (*Mixture[T], error) {
	if len(comps) == 0 {
		return nil, &InvalidInputError{"comps", "needs at least one component"}
	}
	for i := range comps {
		if err := checkComponent(&comps[i]); err != nil {
			return nil, err
		}
	}
	n := len(comps)
	bad := &InvalidInputError{"kij", "needs n * n finite entries < 1, symmetric, 0 on the diagonal (or none)"}
	if len(kij) != 0 && len(kij) != n*n {
		return nil, bad
	}
	for idx, k := range kij {
		i, j := idx/n, idx%n
		if err := checkFinite("kij", k); err != nil {
			return nil, err
		}
		if k >= 1 || k != kij[j*n+i] || (i == j && k != 0) {
			return nil, bad
		}
	}
	return &Mixture[T]{f, comps, kij}, nil
}

// Family returns the selected EOS family; no units or errors.
func (m *Mixture[T]) Family() Family { return m.family }

// Components returns the borrowed components: Tc (K), Pc (Pa), Omega (dimensionless).
// It performs no validation and returns no error; callers must not mutate the slice.
func (m *Mixture[T]) Components() []Component[T] { return m.comps }

// Count returns n=len(components), dimensionless, without errors.
func (m *Mixture[T]) Count() int { return len(m.comps) }

// Kij returns dimensionless k_ij at flattened offset i*n+j, or zero outside the table.
// It does not validate component indices and returns no error.
func (m *Mixture[T]) Kij(i, j int) T {
	if i < 0 || j < 0 || i > int(^uint(0)>>1)/m.Count() {
		return 0
	}
	offset := i * m.Count()
	if j >= len(m.kij) || offset >= len(m.kij)-j {
		return 0
	}
	return m.kij[offset+j]
}

// MixParams holds a=sum(xi*xj*aij), b=sum(xi*bi), and da/dT at fixed composition.
// Fields use SI units; constructing a value performs no checks and returns no errors.
type MixParams[T Float] struct {
	A    T // A is a in Pa m^6/mol^2.
	B    T // B is b in m^3/mol.
	DaDt T // DaDt is da/dT in Pa m^6/(mol^2 K).
}

// Reduced returns dimensionless A=a*p/(R*t)^2 and B=b*p/(R*t).
// Inputs t (K), p (Pa) must be finite and positive; no validation or errors.
func (m MixParams[T]) Reduced(t, p T) Reduced[T] {
	rt := fromF64[T](GasConstant) * t
	return Reduced[T]{m.A * p / (rt * rt), m.B * p / rt}
}

func mixingWork[T Float](mix *Mixture[T], x []T, t T, work []T) (T, error) {
	total, err := checkFractions("x", x, mix.Count())
	if err != nil {
		return 0, err
	}
	if err = checkPositive("t", t); err != nil {
		return 0, err
	}
	if err = checkMinLen("work", len(work), 3*mix.Count()); err != nil {
		return 0, err
	}
	return total, nil
}

func mixingRoots[T Float](mix *Mixture[T], t T, sq, dsq, d2 []T) error {
	for i, c := range mix.comps {
		rtc := fromF64[T](GasConstant) * c.Tc
		root := sqrt(OmegaA[T](mix.family) * rtc * rtc / c.Pc)
		m, err := MFactor(mix.family, c.Omega)
		if err != nil {
			return err
		}
		st := sqrt(t / c.Tc)
		s := 1 + T(m*(1-st))
		if s <= 0 {
			return &InvalidInputError{"t", "1 + m (1 - sqrt(T / Tc)) must be > 0 (far above the critical temperature)"}
		}
		sq[i] = root * s
		dsq[i] = -(root * m) / (2 * c.Tc * st)
		if d2 != nil {
			d2[i] = (root * m) / (4 * t * c.Tc * st)
		}
	}
	return nil
}

// MixtureParams returns a=sum(xi*xj*(1-kij)*sqrt(ai)*sqrt(aj)), b=sum(xi*bi),
// and da/dT, with normalized x. Units are Pa m^6/mol^2, m^3/mol, Pa m^6/(mol^2 K).
// InvalidInputError checks x, positive t (K), work length >=3*n, then root factors (t).
// NoValueError indicates a nonfinite result. Work holds sqrt(ai), its derivative,
// and sum_j xj*aij in three consecutive n-entry segments; extra entries are untouched.
func MixtureParams[T Float](mix *Mixture[T], x []T, t T, work []T) (MixParams[T], error) {
	total, err := mixingWork(mix, x, t, work)
	if err != nil {
		return MixParams[T]{}, err
	}
	n := mix.Count()
	sq, dsq, sxa := work[:n], work[n:2*n], work[2*n:3*n]
	if err = mixingRoots(mix, t, sq, dsq, nil); err != nil {
		return MixParams[T]{}, err
	}
	var a, b, da T
	ob, r := OmegaB[T](mix.family), fromF64[T](GasConstant)
	for i, xi := range x {
		var s T
		for j, xj := range x {
			s = T(s) + T(xj/total*(1-mix.Kij(i, j))*sq[j])
		}
		sxa[i] = sq[i] * s
		xs, c := xi/total, mix.comps[i]
		a = T(a) + T(xs*sxa[i])
		b = T(b) + T(xs*(ob*r*c.Tc/c.Pc))
		da = T(da) + T(xs*dsq[i]*s)
	}
	a, err = value(a)
	if err != nil {
		return MixParams[T]{}, err
	}
	b, err = value(b)
	if err != nil {
		return MixParams[T]{}, err
	}
	da, err = value(2 * da)
	if err != nil {
		return MixParams[T]{}, err
	}
	return MixParams[T]{a, b, da}, nil
}

// MixtureD2aDt2 returns sum_ij xi*xj*(1-kij)*(s”i*sj+2*s'i*s'j+si*s”j),
// where si=sqrt(ai), in Pa m^6/(mol^2 K^2), normalizing x by its sum.
// InvalidInputError checks x, positive t (K), work length >=3*n, then root factors (t).
// NoValueError indicates a nonfinite result. Work holds si, s'i, s”i in n-entry segments.
func MixtureD2aDt2[T Float](mix *Mixture[T], x []T, t T, work []T) (T, error) {
	total, err := mixingWork(mix, x, t, work)
	if err != nil {
		return 0, err
	}
	n := mix.Count()
	sq, dsq, d2 := work[:n], work[n:2*n], work[2*n:3*n]
	if err = mixingRoots(mix, t, sq, dsq, d2); err != nil {
		return 0, err
	}
	var result T
	for i, xi := range x {
		var row T
		for j, xj := range x {
			term := T(T(d2[i]*sq[j])+T(2*dsq[i]*dsq[j])) + T(sq[i]*d2[j])
			row = T(row) + T((xj/total)*(1-mix.Kij(i, j))*term)
		}
		result = T(result) + T((xi/total)*row)
	}
	return value(result)
}
