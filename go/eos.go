package cubiceos

// GasConstant is R = NA k in J/(mol K), exact in the 2019 SI.
const GasConstant = 8.31446261815324

// Component holds Tc (K), Pc (Pa), and dimensionless Omega. Functions reject
// nonpositive/nonfinite Tc or Pc, then nonfinite Omega or Omega outside [-1,3].
type Component[T Float] struct{ Tc, Pc, Omega T }

// Family selects P = RT/(v-b) - a/((v+d1 b)(v+d2 b)), in Pa.
type Family int

// Families use dimensionless denominator constants and alpha correlations.
const (
	FamilyVanDerWaals Family = iota // d1=d2=0, alpha=1.
	FamilySrk                       // d1=1, d2=0.
	FamilyPr                        // d1=1+sqrt(2), d2=1-sqrt(2).
	FamilyPr78                      // PR with a different m above omega=0.491.
)

func (f Family) String() string { return [...]string{"VanDerWaals", "Srk", "Pr", "Pr78"}[f] }

// Phase selects the liquid (smallest), vapor (largest), or stable (least Gibbs) root.
type Phase int

// Phase selectors are dimensionless and do not validate a state.
const (
	PhaseLiquid Phase = iota
	PhaseVapor
	PhaseStable
)

func (p Phase) String() string { return [...]string{"Liquid", "Vapor", "Stable"}[p] }
func deltas[T Float](f Family) (T, T) {
	if f == FamilyVanDerWaals {
		return 0, 0
	}
	if f == FamilySrk {
		return 1, 0
	}
	return fromF64[T](2.414213562373095), fromF64[T](-0.41421356237309505)
}

func deltaDiff[T Float](f Family) T {
	if f == FamilyVanDerWaals {
		return 0
	}
	if f == FamilySrk {
		return 1
	}
	return fromF64[T](2.82842712474619)
}

func checkOmega[T Float](w T) error {
	if isFinite(w) && w >= -1 && w <= 3 {
		return nil
	}
	return &InvalidInputError{"omega", "must be finite and in [-1, 3]"}
}

func checkComponent[T Float](c *Component[T]) error {
	if c == nil {
		return &InvalidInputError{"comp", "must not be nil"}
	}
	if err := checkPositive("tc", c.Tc); err != nil {
		return err
	}
	if err := checkPositive("pc", c.Pc); err != nil {
		return err
	}
	return checkOmega(c.Omega)
}

// OmegaA returns dimensionless Omega_a, a(Tc)=Omega_a (R Tc)^2/Pc; no errors.
func OmegaA[T Float](f Family) T {
	if f == FamilyVanDerWaals {
		return fromF64[T](0.421875)
	}
	if f == FamilySrk {
		return fromF64[T](0.4274802335403414)
	}
	return fromF64[T](0.4572355289213822)
}

// OmegaB returns dimensionless Omega_b, b=Omega_b R Tc/Pc; no errors.
func OmegaB[T Float](f Family) T {
	if f == FamilyVanDerWaals {
		return fromF64[T](0.125)
	}
	if f == FamilySrk {
		return fromF64[T](0.08664034996495772)
	}
	return fromF64[T](0.07779607390388846)
}

// MFactor returns dimensionless m(omega) by Horner evaluation; InvalidInputError
// names omega when nonfinite or outside [-1,3], even for van der Waals.
func MFactor[T Float](f Family, w T) (T, error) {
	if err := checkOmega(w); err != nil {
		return 0, err
	}
	return mOf(f, w), nil
}

func mOf[T Float](f Family, w T) T {
	c := fromF64[T]
	if f == FamilyVanDerWaals {
		return 0
	}
	if f == FamilySrk {
		return T(T(c(-0.176)*w+c(1.574))*w) + c(0.480)
	}
	if f == FamilyPr78 && w > c(0.491) {
		return T(T(T(c(0.016666)*w+c(-0.164423))*w+c(1.48503))*w) + c(0.379642)
	}
	return T(T(c(-0.26992)*w+c(1.54226))*w) + c(0.37464)
}

func rootFactor[T Float](name string, f Family, w, tr T) (T, T, T, error) {
	m, st := mOf(f, w), sqrt(tr)
	s := 1 + T(m*(1-st))
	if s > 0 {
		return s, st, m, nil
	}
	return 0, 0, 0, &InvalidInputError{name, "1 + m (1 - sqrt(T / Tc)) must be > 0 (far above the critical temperature)"}
}

// Alpha returns (1+m(1-sqrt(tr)))^2, dimensionless. InvalidInputError checks
// omega, then positive finite tr, then a positive root factor, naming tr.
func Alpha[T Float](f Family, w, tr T) (T, error) {
	if err := checkOmega(w); err != nil {
		return 0, err
	}
	if err := checkPositive("tr", tr); err != nil {
		return 0, err
	}
	s, _, _, err := rootFactor("tr", f, w, tr)
	return s * s, err
}

func criticalA[T Float](f Family, c *Component[T]) T {
	rtc := fromF64[T](GasConstant) * c.Tc
	return OmegaA[T](f) * rtc * rtc / c.Pc
}

func componentAt[T Float](c *Component[T], t T) error {
	if err := checkComponent(c); err != nil {
		return err
	}
	return checkPositive("t", t)
}

// PureA returns Omega_a (R Tc)^2/Pc * alpha, in Pa m^6/mol^2. Checks tc, pc,
// omega, t, then the root factor (t); overflow returns NoValueError.
func PureA[T Float](f Family, c *Component[T], t T) (T, error) {
	if err := componentAt(c, t); err != nil {
		return 0, err
	}
	s, _, _, err := rootFactor("t", f, c.Omega, t/c.Tc)
	if err != nil {
		return 0, err
	}
	return value(criticalA(f, c) * (s * s))
}

// PureDaDt returns -(ac m s)/(Tc sqrt(t/Tc)), in Pa m^6/(mol^2 K).
// Checks tc, pc, omega, t, then the root factor (t); overflow is NoValueError.
func PureDaDt[T Float](f Family, c *Component[T], t T) (T, error) {
	if err := componentAt(c, t); err != nil {
		return 0, err
	}
	s, st, m, err := rootFactor("t", f, c.Omega, t/c.Tc)
	if err != nil {
		return 0, err
	}
	return value(-(criticalA(f, c) * m * s) / (c.Tc * st))
}

// PureB returns Omega_b R Tc/Pc in m^3/mol. InvalidInputError checks tc, pc,
// then omega; overflow returns NoValueError. A nil component names comp.
func PureB[T Float](f Family, c *Component[T]) (T, error) {
	if err := checkComponent(c); err != nil {
		return 0, err
	}
	return value(OmegaB[T](f) * fromF64[T](GasConstant) * c.Tc / c.Pc)
}

// Reduced holds dimensionless A=aP/(RT)^2 and B=bP/(RT); methods are unchecked.
type Reduced[T Float] struct{ A, B T }

// LogTerm returns ln((z+d1 B)/(z+d2 B))/(d1-d2), or B/z for van der Waals.
// Inputs are dimensionless, finite z>B>=0; no errors are returned.
func (r Reduced[T]) LogTerm(f Family, z T) T {
	if f == FamilyVanDerWaals {
		return r.B / z
	}
	d := deltaDiff[T](f)
	_, d2 := deltas[T](f)
	return ln_1p(d*r.B/(z+T(d2*r.B))) / d
}

// LnZMinusB returns ln(z-B), using log1p near unity; inputs are dimensionless
// with finite z>B>=0. Unchecked invalid inputs can produce NaN or infinity.
func (r Reduced[T]) LnZMinusB(z T) T {
	w := (z - 1) - r.B
	if abs(w) < 0.5 {
		return ln_1p(w)
	}
	return ln(z - r.B)
}
