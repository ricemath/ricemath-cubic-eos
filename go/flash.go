package cubiceos

import "math"

// FlashWork is the number of scratch entries per component (6*n) for PtFlash.
// Entries are dimensionless or mixture intermediates; short work gives InvalidInputError.
const FlashWork = 6

// FlashPhase classifies a dimensionless vapor fraction from K signs or a fixed point.
// It requires a successful PtFlash result; no stability test is performed.
type FlashPhase int

const (
	// FlashPhaseLiquid means V=0, liquid only; no units or errors.
	FlashPhaseLiquid FlashPhase = iota
	// FlashPhaseVapor means V=1, vapor only; no units or errors.
	FlashPhaseVapor
	// FlashPhaseTwoPhase means 0<V<1; no units or errors.
	FlashPhaseTwoPhase
	// FlashPhaseSingle means a trivial fixed point, V=NaN; no units or errors.
	FlashPhaseSingle
)

// String returns the classification name for a dimensionless phase code, without errors.
func (p FlashPhase) String() string {
	switch p {
	case FlashPhaseLiquid:
		return "Liquid"
	case FlashPhaseVapor:
		return "Vapor"
	case FlashPhaseTwoPhase:
		return "TwoPhase"
	case FlashPhaseSingle:
		return "Single"
	default:
		return "Unknown"
	}
}

// Flash satisfies zi/sum(z)=(1-V)*xi+V*yi. V and compressibility factors are dimensionless.
// Iterations counts substitution steps (1..500); only successful PtFlash calls produce it.
type Flash[T Float] struct {
	Phase      FlashPhase
	V          T
	ZLiquid    T
	ZVapor     T
	Iterations uint32
}

func flashState[T Float](mix *Mixture[T], z []T, t, p T, work, k, x, y []T) (v, zl, zv T, err error) {
	for i, ki := range k {
		k[i], err = value(exp(ki))
		if err != nil {
			return
		}
	}
	v, err = RachfordRice(z, k)
	if err != nil {
		return
	}
	if err = PhaseCompositions(z, k, v, x, y); err != nil {
		return
	}
	var params MixParams[T]
	params, err = MixtureParams(mix, x, t, work)
	if err != nil {
		return
	}
	rl := params.Reduced(t, p)
	zl, err = ZPhase(mix.family, rl.A, rl.B, PhaseLiquid)
	if err != nil {
		return
	}
	params, err = MixtureParams(mix, y, t, work)
	if err != nil {
		return
	}
	rv := params.Reduced(t, p)
	zv, err = ZPhase(mix.family, rv.A, rv.B, PhaseVapor)
	return
}

func flashSingle[T Float](mix *Mixture[T], z []T, feed Reduced[T], phase FlashPhase, v T, iterations uint32, x, y []T) (Flash[T], error) {
	root, err := ZPhase(mix.family, feed.A, feed.B, PhaseStable)
	if err != nil {
		return Flash[T]{}, err
	}
	var sum T
	for _, zi := range z {
		sum += zi
	}
	for i, zi := range z {
		x[i] = zi / sum
		y[i] = x[i]
	}
	return Flash[T]{phase, v, root, root, iterations}, nil
}

func flashSignPhase[T Float](z, lk []T) (FlashPhase, T, bool) {
	vapor, liquid := true, true
	for i, zi := range z {
		if zi > 0 {
			vapor = vapor && lk[i] >= 0
			liquid = liquid && lk[i] <= 0
		}
	}
	if vapor {
		return FlashPhaseVapor, 1, true
	}
	if liquid {
		return FlashPhaseLiquid, 0, true
	}
	return FlashPhaseSingle, 0, false
}

func flashUpdate[T Float](lk, lpl, lpv []T) (delta, magnitude T, err error) {
	for i, pl := range lpl {
		var next T
		next, err = value(pl - lpv[i])
		if err != nil {
			return
		}
		delta = max(delta, abs(next-lk[i]))
		magnitude = max(magnitude, abs(next))
		lk[i] = next
	}
	return
}

// PtFlash solves ln(Ki)=ln(phi_i(L))-ln(phi_i(V)) by successive substitution.
// Feed z is normalized; t is in K, p in Pa; V, x, y and Z are dimensionless.
// Work needs FlashWork*n entries; x and y need n each, with tails untouched.
// InvalidInputError checks z, positive finite t, p, then work, x, y lengths,
// then feed alpha root factors (t). Intermediate errors pass through unchanged.
// NoValueError marks nonfinite results or absent roots; NoConvergenceError follows
// 500 flash steps or 200 Rachford-Rice steps. Stop tolerance is 4096*epsilon.
// No stability test is performed; FlashPhaseSingle has V=NaN.
func PtFlash[T Float](mix *Mixture[T], z []T, t, p T, work, x, y []T) (Flash[T], error) {
	n := mix.Count()
	_, err := checkFractions("z", z, n)
	err = firstError(err, checkPositive("t", t), checkPositive("p", p), checkMinLen("work", len(work), FlashWork*n), checkMinLen("x", len(x), n), checkMinLen("y", len(y), n))
	if err != nil {
		return Flash[T]{}, err
	}
	x, y = x[:n], y[:n]
	mw, lk, lpl, lpv := work[:3*n], work[3*n:4*n], work[4*n:5*n], work[5*n:6*n]
	params, err := MixtureParams(mix, z, t, mw)
	if err != nil {
		return Flash[T]{}, err
	}
	feed := params.Reduced(t, p)
	for i := range lk {
		lk[i], err = WilsonLnK(&mix.comps[i], t, p)
		if err != nil {
			return Flash[T]{}, err
		}
	}
	for iterations := uint32(1); iterations <= 500; iterations++ {
		if phase, v, ok := flashSignPhase(z, lk); ok {
			return flashSingle(mix, z, feed, phase, v, iterations, x, y)
		}
		copy(lpl, lk)
		_, zl, zv, err := flashState(mix, z, t, p, mw, lpl, x, y)
		if err != nil {
			return Flash[T]{}, err
		}
		err = LnPhi(mix, x, t, p, zl, mw, lpl)
		if err != nil {
			return Flash[T]{}, err
		}
		err = LnPhi(mix, y, t, p, zv, mw, lpv)
		if err != nil {
			return Flash[T]{}, err
		}
		delta, magnitude, err := flashUpdate(lk, lpl, lpv)
		if err != nil {
			return Flash[T]{}, err
		}
		if delta <= 4096*epsilon[T]() {
			return flashConverged(mix, z, t, p, feed, iterations, mw, lk, lpl, x, y)
		}
		if magnitude < fromF64[T](1e-4) {
			return flashSingle(mix, z, feed, FlashPhaseSingle, fromF64[T](math.NaN()), iterations, x, y)
		}
	}
	return Flash[T]{}, &NoConvergenceError{"PT flash exceeded 500 steps"}
}

func flashConverged[T Float](mix *Mixture[T], z []T, t, p T, feed Reduced[T], iterations uint32, mw, lk, k, x, y []T) (Flash[T], error) {
	copy(k, lk)
	v, zl, zv, err := flashState(mix, z, t, p, mw, k, x, y)
	if err != nil {
		return Flash[T]{}, err
	}
	if v <= 0 {
		return flashSingle(mix, z, feed, FlashPhaseLiquid, 0, iterations, x, y)
	}
	if v >= 1 {
		return flashSingle(mix, z, feed, FlashPhaseVapor, 1, iterations, x, y)
	}
	return Flash[T]{FlashPhaseTwoPhase, v, zl, zv, iterations}, nil
}
