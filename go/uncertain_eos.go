package cubiceos

import "math"

// Uncertain forms of the cubic-EOS scalar functions. Derivatives are exact and computed in
// float64; the value is the plain result. The only formula switch is the PR78 polynomial of
// the m factor at omega = 0.491.

const pr78Switch = 0.491

var limOmega = Limit{"omega", -1, false, 3}

// mPoly returns m and dm/domega in float64; hi selects the PR78 polynomial above the switch.
func mPoly(f Family, w float64, hi bool) (m, dm float64) {
	switch {
	case f == FamilyVanDerWaals:
		return 0, 0
	case f == FamilySrk:
		return (-0.176*w+1.574)*w + 0.480, -0.352*w + 1.574
	case f == FamilyPr78 && hi:
		return ((0.016666*w+-0.164423)*w+1.48503)*w + 0.379642, (3.0*0.016666*w+2.0*-0.164423)*w + 1.48503
	}
	return (-0.26992*w+1.54226)*w + 0.37464, -0.53984*w + 1.54226
}

// omegaSeam returns the PR78 seam when omega is within 2 standard deviations of the switch.
func omegaSeam(f Family, w, uw float64, g func(hi bool, w float64) (float64, []float64)) *seam {
	if f != FamilyPr78 || uw <= 0 || math.Abs(w-pr78Switch) > 2*uw {
		return nil
	}
	lo, _ := g(false, pr78Switch)
	hi, _ := g(true, pr78Switch)
	_, gl := g(false, w)
	_, gh := g(true, w)
	return &seam{"omega", [][]float64{gl, gh}, math.Abs(hi - lo)}
}

func failed[T Float](err error) Result[T] { return Result[T]{Err: err} }

// MFactorPropagate propagates the std_dev of omega (slices of length 1; corr nil or 1x1).
// The gradient is [dm/domega]. At a jump of the PR78 switch the result has NaN and an
// UnavailableError.
func MFactorPropagate[T Float](f Family, omega, stdDev []T, corr [][]T) Result[T] {
	p, err := prepare([]string{"omega"}, omega, stdDev, corr)
	if err != nil {
		return failed[T](err)
	}
	v, err := MFactor(f, omega[0])
	if err != nil {
		return failed[T](err)
	}
	g := func(hi bool, w float64) (float64, []float64) {
		m, dm := mPoly(f, w, hi)
		return m, []float64{dm}
	}
	w := p.x[0]
	_, grad := g(w > pr78Switch, w)
	return assemble(v, p, grad, []Limit{limOmega}, omegaSeam(f, w, p.u[0], g))
}

// MFactorU is MFactor for a measured omega.
func MFactorU[T Float](f Family, omega Measured[T]) Result[T] {
	return MFactorPropagate(f, []T{omega.Value}, []T{omega.StdDev}, nil)
}

func alphaG(f Family, tr float64) func(bool, float64) (float64, []float64) {
	return func(hi bool, w float64) (float64, []float64) {
		m, dm := mPoly(f, w, hi)
		st := math.Sqrt(tr)
		s := 1 + m*(1-st)
		return s * s, []float64{2 * s * (1 - st) * dm, -s * m / st}
	}
}

// AlphaPropagate propagates the inputs [omega, tr]; the gradient is [d/domega, d/dtr].
func AlphaPropagate[T Float](f Family, x, stdDev []T, corr [][]T) Result[T] {
	p, err := prepare([]string{"omega", "tr"}, x, stdDev, corr)
	if err != nil {
		return failed[T](err)
	}
	v, err := Alpha(f, x[0], x[1])
	if err != nil {
		return failed[T](err)
	}
	g := alphaG(f, p.x[1])
	w := p.x[0]
	_, grad := g(w > pr78Switch, w)
	return assemble(v, p, grad, []Limit{limOmega, PositiveLimit("tr")}, omegaSeam(f, w, p.u[0], g))
}

// AlphaU is Alpha for a measured omega and a measured tr.
func AlphaU[T Float](f Family, omega, tr Measured[T]) Result[T] {
	return AlphaPropagate(f, []T{omega.Value, tr.Value}, []T{omega.StdDev, tr.StdDev}, nil)
}

var pureNames = []string{"tc", "pc", "omega", "t"}

func pureLimits() []Limit {
	return []Limit{PositiveLimit("tc"), PositiveLimit("pc"), limOmega, PositiveLimit("t")}
}

func pureAG(f Family, x []float64) func(bool, float64) (float64, []float64) {
	return func(hi bool, w float64) (float64, []float64) {
		tc, pc, t := x[0], x[1], x[3]
		rtc := GasConstant * tc
		ac := OmegaA[float64](f) * rtc * rtc / pc
		tr := t / tc
		st := math.Sqrt(tr)
		m, dm := mPoly(f, w, hi)
		s := 1 + m*(1-st)
		val := ac * s * s
		ds := -m / (2 * st)
		return val, []float64{
			2*ac/tc*s*s + ac*2*s*ds*(-tr/tc),
			-val / pc,
			ac * 2 * s * (1 - st) * dm,
			ac * 2 * s * ds / tc,
		}
	}
}

func pureDaDtG(f Family, x []float64) func(bool, float64) (float64, []float64) {
	return func(hi bool, w float64) (float64, []float64) {
		tc, pc, t := x[0], x[1], x[3]
		rtc := GasConstant * tc
		ac := OmegaA[float64](f) * rtc * rtc / pc
		st := math.Sqrt(t / tc)
		rt := math.Sqrt(tc * t)
		m, dm := mPoly(f, w, hi)
		s := 1 + m*(1-st)
		d := -ac * m * s / rt
		sTc := m * t / (2 * st * tc * tc)
		return d, []float64{
			1.5*d/tc + (-ac*m/rt)*sTc,
			-d / pc,
			-ac / rt * (dm*s + m*dm*(1-st)),
			-d/(2*t) + ac*m*m/(2*tc*t),
		}
	}
}

func pureProp[T Float](f Family, x, stdDev []T, corr [][]T, deriv bool) Result[T] {
	p, err := prepare(pureNames, x, stdDev, corr)
	if err != nil {
		return failed[T](err)
	}
	plain := PureA[T]
	g := pureAG(f, p.x)
	if deriv {
		plain, g = PureDaDt[T], pureDaDtG(f, p.x)
	}
	v, err := plain(f, &Component[T]{Tc: x[0], Pc: x[1], Omega: x[2]}, x[3])
	if err != nil {
		return failed[T](err)
	}
	w := p.x[2]
	_, grad := g(w > pr78Switch, w)
	return assemble(v, p, grad, pureLimits(), omegaSeam(f, w, p.u[2], g))
}

// PureAPropagate propagates the inputs and the gradient [tc, pc, omega, t].
func PureAPropagate[T Float](f Family, x, stdDev []T, corr [][]T) Result[T] {
	return pureProp(f, x, stdDev, corr, false)
}

// PureDaDtPropagate propagates the inputs and the gradient [tc, pc, omega, t].
func PureDaDtPropagate[T Float](f Family, x, stdDev []T, corr [][]T) Result[T] {
	return pureProp(f, x, stdDev, corr, true)
}

func split4[T Float](a, b, c, d Measured[T]) (x, u []T) {
	return []T{a.Value, b.Value, c.Value, d.Value}, []T{a.StdDev, b.StdDev, c.StdDev, d.StdDev}
}

// PureAU is PureA for a measured tc, pc, omega and t.
func PureAU[T Float](f Family, tc, pc, omega, t Measured[T]) Result[T] {
	x, u := split4(tc, pc, omega, t)
	return PureAPropagate(f, x, u, nil)
}

// PureDaDtU is PureDaDt for a measured tc, pc, omega and t.
func PureDaDtU[T Float](f Family, tc, pc, omega, t Measured[T]) Result[T] {
	x, u := split4(tc, pc, omega, t)
	return PureDaDtPropagate(f, x, u, nil)
}
