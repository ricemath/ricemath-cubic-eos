package cubiceos

// IdealGasCp describes Cp(T)=sum Coefficients[k]*T^k, in J/(mol K).
// Coefficients must be nonempty and finite. TRef is positive K, PRef positive Pa,
// HRef is finite J/mol and SRef finite J/(mol K). The caller ensures physical validity.
type IdealGasCp[T Float] struct {
	Coefficients           []T
	TRef, PRef, HRef, SRef T
}

// EnergyFlashInput supplies positive pressure P (Pa), finite Target (J/mol for PH,
// J/(mol K) for PS), and the closed search interval 0<TMin<TMax (K).
type EnergyFlashInput[T Float] struct{ P, Target, TMin, TMax T }

// EnergyFlash returns temperature T (K) and the equilibrium Flash. Compositions
// are written to caller slices. Saturated pure states have zero Flash.Iterations.
type EnergyFlash[T Float] struct {
	T     T
	Flash Flash[T]
}

func (cp IdealGasCp[T]) check() error {
	if len(cp.Coefficients) == 0 {
		return &InvalidInputError{"coefficients", "need nonempty finite coefficients"}
	}
	for _, a := range cp.Coefficients {
		if !isFinite(a) {
			return &InvalidInputError{"coefficients", "need nonempty finite coefficients"}
		}
	}
	return firstError(checkPositive("t_ref", cp.TRef), checkPositive("p_ref", cp.PRef), checkFinite("h_ref", cp.HRef), checkFinite("s_ref", cp.SRef))
}

func (cp IdealGasCp[T]) caloric(t T, entropy bool) (T, error) {
	h, s, tp, rp, order := cp.HRef, cp.SRef, T(1), T(1), T(0)
	for _, a := range cp.Coefficients {
		nt, nr := T(tp*t), T(rp*cp.TRef)
		h += T(a*(nt-nr)) / (order + 1)
		var term T
		if order == 0 {
			term = ln(t) - ln(cp.TRef)
		} else {
			term = (tp - rp) / order
		}
		s += T(a * term)
		tp, rp, order = nt, nr, order+1
	}
	return value(choose(entropy, s, h))
}

type energySolver[T Float] struct {
	mix     *Mixture[T]
	z       []T
	ideal   []IdealGasCp[T]
	input   EnergyFlashInput[T]
	entropy bool
}

func (s energySolver[T]) phaseProperty(q []T, t, root T, work []T) (T, error) {
	residual := ResidualEnthalpy[T]
	if s.entropy {
		residual = ResidualEntropy[T]
	}
	total, err := residual(s.mix, q, t, s.input.P, root, work)
	if err != nil {
		return 0, err
	}
	var sum T
	for _, v := range q {
		sum += v
	}
	for i, amount := range q {
		if amount <= 0 {
			continue
		}
		fraction := amount / sum
		cp := s.ideal[i]
		term, err := cp.caloric(t, s.entropy)
		if err != nil {
			return 0, err
		}
		if s.entropy {
			term -= T(T(GasConstant) * (ln(fraction) + ln(s.input.P) - ln(cp.PRef)))
		}
		total += T(fraction * term)
	}
	return value(total)
}

func (s energySolver[T]) state(t T, work, x, y []T) (T, Flash[T], error) {
	flash, err := PtFlash(s.mix, s.z, t, s.input.P, work, x, y)
	if err != nil {
		return 0, flash, err
	}
	liquid, err := s.phaseProperty(x, t, flash.ZLiquid, work)
	if err != nil {
		return 0, flash, err
	}
	total := liquid
	if flash.Phase == FlashPhaseTwoPhase {
		vapor, vaporErr := s.phaseProperty(y, t, flash.ZVapor, work)
		if vaporErr != nil {
			return 0, flash, vaporErr
		}
		total = T((1-flash.V)*liquid) + T(flash.V*vapor)
	}
	total, err = value(total)
	return total, flash, err
}

func (s energySolver[T]) normalize(x, y []T) {
	var sum T
	for _, v := range s.z {
		sum += v
	}
	for i, v := range s.z {
		x[i] = v / sum
		y[i] = x[i]
	}
}

func (s energySolver[T]) dome(work, x, y []T) (EnergyFlash[T], bool, error) {
	var out EnergyFlash[T]
	active := -1
	for i, v := range s.z {
		if v > 0 {
			if active >= 0 {
				return out, false, nil
			}
			active = i
		}
	}
	if active < 0 || s.input.P >= s.mix.comps[active].Pc {
		return out, false, nil
	}
	t, err := SaturationTemperature(s.mix.family, &s.mix.comps[active], s.input.P)
	if err != nil {
		return out, false, err
	}
	if t < s.input.TMin || t > s.input.TMax {
		return out, false, nil
	}
	params, err := MixtureParams(s.mix, s.z, t, work)
	if err != nil {
		return out, false, err
	}
	red := params.Reduced(t, s.input.P)
	zl, err := ZPhase(s.mix.family, red.A, red.B, PhaseLiquid)
	if err != nil {
		return out, false, err
	}
	zv, err := ZPhase(s.mix.family, red.A, red.B, PhaseVapor)
	if err != nil {
		return out, false, err
	}
	s.normalize(x, y)
	liquid, err := s.phaseProperty(x, t, zl, work)
	if err != nil {
		return out, false, err
	}
	vapor, err := s.phaseProperty(y, t, zv, work)
	if err != nil {
		return out, false, err
	}
	fraction := (s.input.Target - liquid) / (vapor - liquid)
	tolerance := T(T(64)*epsilon[T]()) * (abs(s.input.Target) + abs(liquid) + abs(vapor)) / abs(vapor-liquid)
	inside := fraction >= -tolerance && fraction <= 1+tolerance
	if !inside {
		return out, false, nil
	}
	v := min(T(1), max(T(0), fraction))
	return EnergyFlash[T]{t, Flash[T]{FlashPhaseTwoPhase, v, zl, zv, 0}}, true, nil
}

func (s energySolver[T]) solve(work, x, y []T) (EnergyFlash[T], error) {
	if out, ok, err := s.dome(work, x, y); ok || err != nil {
		return out, err
	}
	lo, hi := s.input.TMin, s.input.TMax
	left, fl, err := s.state(lo, work, x, y)
	if err != nil {
		return EnergyFlash[T]{}, err
	}
	rlo := left - s.input.Target
	if rlo == 0 {
		return EnergyFlash[T]{lo, fl}, nil
	}
	right, fr, err := s.state(hi, work, x, y)
	if err != nil {
		return EnergyFlash[T]{}, err
	}
	rhi := right - s.input.Target
	if rhi == 0 {
		return EnergyFlash[T]{hi, fr}, nil
	}
	if (rlo > 0) == (rhi > 0) {
		return EnergyFlash[T]{}, &NoValueError{"caloric target is not bracketed in the temperature range"}
	}
	for range 128 {
		t := lo + T((hi-lo)*T(0.5))
		total, flash, err := s.state(t, work, x, y)
		if err != nil {
			return EnergyFlash[T]{}, err
		}
		residual := total - s.input.Target
		reference := T(GasConstant)
		if !s.entropy {
			reference = T(reference * t)
		}
		scale := abs(s.input.Target) + reference
		if abs(residual) <= T(T(64)*epsilon[T]())*scale {
			return EnergyFlash[T]{t, flash}, nil
		}
		if t == lo || t == hi {
			break
		}
		if (residual > 0) == (rlo > 0) {
			lo, rlo = t, residual
		} else {
			hi = t
		}
	}
	return EnergyFlash[T]{}, &NoConvergenceError{"caloric flash exceeded temperature resolution or 128 steps"}
}

func (s energySolver[T]) run(work, x, y []T) (EnergyFlash[T], error) {
	n := s.mix.Count()
	if _, err := checkFractions("z", s.z, n); err != nil {
		return EnergyFlash[T]{}, err
	}
	if len(s.ideal) != n {
		return EnergyFlash[T]{}, &InvalidInputError{"ideal", "need one caloric model per component"}
	}
	for _, cp := range s.ideal {
		if err := cp.check(); err != nil {
			return EnergyFlash[T]{}, err
		}
	}
	err := firstError(checkPositive("p", s.input.P), checkFinite("target", s.input.Target), checkPositive("t_min", s.input.TMin), checkPositive("t_max", s.input.TMax), badInput(s.input.TMax <= s.input.TMin, "t_max", "must exceed t_min"), checkMinLen("work", len(work), FlashWork*n), checkMinLen("x", len(x), n), checkMinLen("y", len(y), n))
	if err != nil {
		return EnergyFlash[T]{}, err
	}
	if _, err = MixtureParams(s.mix, s.z, s.input.TMin, work); err != nil {
		return EnergyFlash[T]{}, err
	}
	if _, err = MixtureParams(s.mix, s.z, s.input.TMax, work); err != nil {
		return EnergyFlash[T]{}, err
	}
	return s.solve(work, x[:n], y[:n])
}

// PhFlash finds temperature (K) and phase split at pressure (Pa) and molar enthalpy
// (J/mol). Feed z is normalized. Supply one IdealGasCp per component, FlashWork*n
// work entries and n entries each in x and y. Tails are untouched.
// InvalidInputError names bad feed, caloric fields, pressure, target, bounds or
// short slices. EOS errors propagate. NoValueError means overflow or an unbracketed
// target; NoConvergenceError means resolution or iteration limits were reached.
// The caller ensures Cp validity. One bracketed root is returned; uniqueness is
// not guaranteed. Mixtures inherit PtFlash phase-selection limits. A pure target
// in the saturation dome uses the lever rule, including saturated endpoints.
func PhFlash[T Float](mix *Mixture[T], z []T, ideal []IdealGasCp[T], input EnergyFlashInput[T], work, x, y []T) (EnergyFlash[T], error) {
	return (energySolver[T]{mix, z, ideal, input, false}).run(work, x, y)
}

// PsFlash finds temperature (K) and phase split for a molar entropy target
// (J/(mol K)). Inputs, scratch sizes and errors are as for PhFlash. Ideal-mixture
// entropy includes mixing and pressure terms. No extra stability search is made.
func PsFlash[T Float](mix *Mixture[T], z []T, ideal []IdealGasCp[T], input EnergyFlashInput[T], work, x, y []T) (EnergyFlash[T], error) {
	return (energySolver[T]{mix, z, ideal, input, true}).run(work, x, y)
}
