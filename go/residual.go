package cubiceos

type residualTerms[T Float] struct {
	params       MixParams[T]
	log, lzb, rt T
}

func departureTerms[T Float](mix *Mixture[T], x []T, t, p, z T, work []T) (residualTerms[T], error) {
	var s residualTerms[T]
	_, err0 := checkFractions("x", x, mix.Count())
	if err := firstError(err0, checkPositive("t", t), checkPositive("p", p), checkPositive("z", z), checkMinLen("work", len(work), 3*mix.Count())); err != nil {
		return s, err
	}
	params, err := MixtureParams(mix, x, t, work)
	if err != nil {
		return s, err
	}
	r := params.Reduced(t, p)
	if z <= r.B {
		return s, &InvalidInputError{"z", "must be greater than B"}
	}
	return residualTerms[T]{params, r.LogTerm(mix.Family(), z), r.LnZMinusB(z), fromF64[T](GasConstant) * t}, nil
}

// ResidualEnthalpy returns RT(Z-1)+((T da/dT-a)L)/b, in J/mol.
// InvalidInputError checks x, positive t, p, z, work>=3*n, alpha factors (t), then z>B.
// NoValueError reports nonfinite mixture parameters or departures.
func ResidualEnthalpy[T Float](mix *Mixture[T], x []T, t, p, z T, work []T) (T, error) {
	s, err := departureTerms(mix, x, t, p, z, work)
	if err != nil {
		return 0, err
	}
	return value(T(s.rt*(z-1)) + T((T(t*s.params.DaDt)-s.params.A)*s.log)/s.params.B)
}

// ResidualEntropy returns R ln(Z-B)+(da/dT L)/b, in J/(mol K).
// InvalidInputError checks x, positive t, p, z, work>=3*n, alpha factors (t), then z>B.
// NoValueError reports nonfinite mixture parameters or departures.
func ResidualEntropy[T Float](mix *Mixture[T], x []T, t, p, z T, work []T) (T, error) {
	s, err := departureTerms(mix, x, t, p, z, work)
	if err != nil {
		return 0, err
	}
	return value(T(fromF64[T](GasConstant)*s.lzb) + T(s.params.DaDt*s.log)/s.params.B)
}

// ResidualGibbs returns (RT(Z-1)-(a L)/b)-RT ln(Z-B), in J/mol.
// InvalidInputError checks x, positive t, p, z, work>=3*n, alpha factors (t), then z>B.
// NoValueError reports nonfinite mixture parameters or departures.
func ResidualGibbs[T Float](mix *Mixture[T], x []T, t, p, z T, work []T) (T, error) {
	s, err := departureTerms(mix, x, t, p, z, work)
	if err != nil {
		return 0, err
	}
	return value((T(s.rt*(z-1)) - (s.params.A*s.log)/s.params.B) - T(s.rt*s.lzb))
}
