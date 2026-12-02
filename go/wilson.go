package cubiceos

import "math"

func wilsonExponent[T Float](c *Component[T], t T) T {
	factor := fromF64[T](5.373) * (1 + c.Omega)
	return factor * (1 - c.Tc/t)
}

// WilsonK returns dimensionless (Pc/p) exp(5.373(1+Omega)(1-Tc/t)).
// Tc and t are K; Pc and p are Pa. InvalidInputError checks comp (tc, pc,
// omega), t, p in order; NoValueError marks nonfinite results.
func WilsonK[T Float](comp *Component[T], t, p T) (T, error) {
	if err := firstError(checkComponent(comp), checkPositive("t", t), checkPositive("p", p)); err != nil {
		return 0, err
	}
	return value((comp.Pc / p) * exp(wilsonExponent(comp, t)))
}

// WilsonLnK returns dimensionless ln(Pc/p)+5.373(1+Omega)(1-Tc/t).
// Tc and t are K; Pc and p are Pa. InvalidInputError checks comp (tc, pc,
// omega), t, p in order; NoValueError includes ratio overflow or underflow.
func WilsonLnK[T Float](comp *Component[T], t, p T) (T, error) {
	if err := firstError(checkComponent(comp), checkPositive("t", t), checkPositive("p", p)); err != nil {
		return 0, err
	}
	return value(ln(comp.Pc/p) + wilsonExponent(comp, t))
}

// WilsonPressure returns Pc exp(5.373(1+Omega)(1-Tc/t)) in Pa, with t in K.
// InvalidInputError checks comp (tc, pc, omega), then t; NoValueError marks
// nonfinite results. Exponential underflow can return zero Pa.
func WilsonPressure[T Float](comp *Component[T], t T) (T, error) {
	if err := firstError(checkComponent(comp), checkPositive("t", t)); err != nil {
		return 0, err
	}
	return value(comp.Pc * exp(wilsonExponent(comp, t)))
}

func wilsonSaturationInputs[T Float](comps []Component[T], f []T, dew bool) (T, error) {
	for _, c := range comps {
		if err := checkComponent(&c); err != nil {
			return 0, err
		}
	}
	return checkFractions(choose(dew, "y", "x"), f, len(comps))
}

func wilsonSaturationPressure[T Float](comps []Component[T], f []T, t T, dew bool) (T, error) {
	total, err := wilsonSaturationInputs(comps, f, dew)
	if err = firstError(err, checkPositive("t", t)); err != nil {
		return 0, err
	}
	var sum T
	for i, c := range comps {
		if f[i] > 0 {
			p, e := WilsonPressure(&c, t)
			if e != nil {
				return 0, e
			}
			if dew {
				sum += (f[i] / total) / p
			} else {
				sum += T((f[i] / total) * p)
			}
		}
	}
	if dew {
		return value(1 / sum)
	}
	return value(sum)
}

func wilsonSaturationTerm[T Float](c *Component[T], amount, total, p, u, sign T) (T, T) {
	b := fromF64[T](5.373) * (1 + c.Omega)
	return ln(amount/total) + T(sign*(ln(c.Pc)-ln(p)+T(b*(1-T(c.Tc*u))))), -sign * b * c.Tc
}

func wilsonSaturationResidual[T Float](comps []Component[T], f []T, total, p, u T, dew bool) (T, T) {
	sign := choose(dew, T(-1), T(1))
	peak := -fromF64[T](choose(is32[T](), math.MaxFloat32, math.MaxFloat64))
	for i, c := range comps {
		if f[i] > 0 {
			z, _ := wilsonSaturationTerm(&c, f[i], total, p, u, sign)
			if z > peak {
				peak = z
			}
		}
	}
	var sum, derivative T
	for i, c := range comps {
		if f[i] > 0 {
			z, d := wilsonSaturationTerm(&c, f[i], total, p, u, sign)
			w := exp(z - peak)
			sum += w
			derivative = T(w*d) + derivative
		}
	}
	r, d := peak+ln(sum), derivative/sum
	if dew {
		return -r, -d
	}
	return r, d
}

func wilsonTemperatureBracket[T Float](comps []Component[T], f []T, total, p T, dew bool) (T, error) {
	missing := &NoValueError{"no finite positive Wilson saturation temperature"}
	var floor, hi T
	for i, c := range comps {
		if c.Omega <= -1 {
			floor = T((f[i]/total)*c.Pc) + floor
		}
		if f[i] > 0 && c.Omega > -1 {
			hi = max(hi, 1/c.Tc)
		}
	}
	r, _ := wilsonSaturationResidual(comps, f, total, p, 0, dew)
	if (!dew && p <= floor) || r <= 0 || hi <= 0 {
		return 0, missing
	}
	for range 100 {
		r, _ = wilsonSaturationResidual(comps, f, total, p, hi, dew)
		if r <= 0 {
			return hi, nil
		}
		hi *= 2
		if !isFinite(hi) {
			return 0, missing
		}
	}
	return 0, missing
}

func wilsonSaturationTemperature[T Float](comps []Component[T], f []T, p T, dew bool) (T, error) {
	total, err := wilsonSaturationInputs(comps, f, dew)
	if err = firstError(err, checkPositive("p", p)); err != nil {
		return 0, err
	}
	hi, err := wilsonTemperatureBracket(comps, f, total, p, dew)
	if err != nil {
		return 0, err
	}
	lo, u := T(0), hi*T(.5)
	for range 100 {
		r, d := wilsonSaturationResidual(comps, f, total, p, u, dew)
		if r > 0 {
			lo = u
		} else {
			hi = u
		}
		next := u - r/d
		if abs(r) <= epsilon[T]() || (hi-lo) <= 4*epsilon[T]()*u {
			return value(1 / u)
		}
		if isFinite(next) && next > lo && next < hi {
			u = next
		} else {
			u = T((hi-lo)*T(.5)) + lo
		}
	}
	return 0, &NoConvergenceError{"Wilson saturation temperature: 100 steps"}
}

// WilsonBubblePressure returns sum (xi/sum(x)) Pi(t) in Pa, with t in K.
// InvalidInputError checks components, x, t in order; NoValueError marks overflow.
// Pi is WilsonPressure; zero fractions do not contribute.
func WilsonBubblePressure[T Float](comps []Component[T], x []T, t T) (T, error) {
	return wilsonSaturationPressure(comps, x, t, false)
}

// WilsonDewPressure returns 1/sum((yi/sum(y))/Pi(t)) in Pa, with t in K.
// InvalidInputError checks components, y, t in order; NoValueError marks nonfinite
// results. Pi is WilsonPressure; zero fractions do not contribute.
func WilsonDewPressure[T Float](comps []Component[T], y []T, t T) (T, error) {
	return wilsonSaturationPressure(comps, y, t, true)
}

// WilsonBubbleTemperature solves sum (xi/sum(x)) Pi(t)=p for t in K, p in Pa.
// InvalidInputError checks components, x, p; NoValueError means no finite positive
// temperature; NoConvergenceError follows 100 guarded inverse-temperature steps.
func WilsonBubbleTemperature[T Float](comps []Component[T], x []T, p T) (T, error) {
	return wilsonSaturationTemperature(comps, x, p, false)
}

// WilsonDewTemperature solves sum (yi/sum(y)) p/Pi(t)=1 for t in K, p in Pa.
// InvalidInputError checks components, y, p; NoValueError means no finite positive
// temperature; NoConvergenceError follows 100 guarded inverse-temperature steps.
func WilsonDewTemperature[T Float](comps []Component[T], y []T, p T) (T, error) {
	return wilsonSaturationTemperature(comps, y, p, true)
}

func wilsonFlashInputs[T Float](comps []Component[T], z []T, t, p T, k []T) error {
	if len(comps) == 0 {
		return &InvalidInputError{"comps", "must not be empty"}
	}
	_, err := checkFractions("z", z, len(comps))
	return firstError(err, checkPositive("t", t), checkPositive("p", p), checkMinLen("k", len(k), len(comps)))
}

// WilsonVaporFraction writes Ki=(Pci/p) exp(ei) and solves the Rachford-Rice
// equation for dimensionless vapor fraction, including negative flashes. t is K,
// p is Pa. InvalidInputError checks comps, z, t, p, k length, then components
// and K straddling 1 on active feed; NoValueError and NoConvergenceError propagate.
// Only the first len(comps) entries of caller-owned k are written.
func WilsonVaporFraction[T Float](comps []Component[T], z []T, t, p T, k []T) (T, error) {
	if err := wilsonFlashInputs(comps, z, t, p, k); err != nil {
		return 0, err
	}
	for i, c := range comps {
		ki, err := WilsonK(&c, t, p)
		if err != nil {
			return 0, err
		}
		k[i] = ki
	}
	return RachfordRice(z, k[:len(comps)])
}

// WilsonFlash writes Wilson Ki, xi=(zi/sum(z))/(1+v(Ki-1)), yi=Ki xi and
// returns dimensionless v from Rachford-Rice. t is K, p is Pa. InvalidInputError
// checks comps, z, t, p, k/x/y lengths, then components and phase inputs in order.
// NoValueError and NoConvergenceError propagate. Output tails are untouched.
func WilsonFlash[T Float](comps []Component[T], z []T, t, p T, k, x, y []T) (T, error) {
	if err := firstError(wilsonFlashInputs(comps, z, t, p, k), checkMinLen("x", len(x), len(comps)), checkMinLen("y", len(y), len(comps))); err != nil {
		return 0, err
	}
	v, err := WilsonVaporFraction(comps, z, t, p, k)
	if err != nil {
		return 0, err
	}
	if err = PhaseCompositions(z, k[:len(comps)], v, x, y); err != nil {
		return 0, err
	}
	return v, nil
}
