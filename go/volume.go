package cubiceos

// Pressure returns RT/(v-b)-a/((v+d1 b)(v+d2 b)), in Pa, at t (K), v (m^3/mol).
// InvalidInputError checks x, positive t and v, work>=3*n, alpha factors (t), then v>b.
// NoValueError reports nonfinite mixture parameters or pressure.
func Pressure[T Float](mix *Mixture[T], x []T, t, v T, work []T) (T, error) {
	_, err0 := checkFractions("x", x, mix.Count())
	if err := firstError(err0, checkPositive("t", t), checkPositive("v", v), checkMinLen("work", len(work), 3*mix.Count())); err != nil {
		return 0, err
	}
	params, err := MixtureParams(mix, x, t, work)
	if err != nil {
		return 0, err
	}
	a, b := params.A, params.B
	if v <= b {
		return 0, &InvalidInputError{"v", "must be greater than b"}
	}
	d1, d2 := deltas[T](mix.Family())
	return value((fromF64[T](GasConstant)*t)/(v-b) - a/((v+T(d1*b))*(v+T(d2*b))))
}

// TranslatedVolume returns v-sum_i (xi/sum(x))ci, in m^3/mol; either sign is accepted.
// InvalidInputError checks nonempty finite nonnegative x with positive finite sum,
// matching finite c, then finite v. NoValueError reports a nonfinite result.
func TranslatedVolume[T Float](x, c []T, v T) (T, error) {
	s, err := checkFractions("x", x, len(x))
	if err != nil {
		return 0, err
	}
	if len(c) != len(x) {
		return 0, &InvalidInputError{"c", "needs one finite volume shift for each component"}
	}
	for _, shift := range c {
		if err := checkFinite("c", shift); err != nil {
			return 0, err
		}
	}
	if err := checkFinite("v", v); err != nil {
		return 0, err
	}
	var acc T
	for i, xi := range x {
		acc = T(acc) + T((xi/s)*c[i])
	}
	return value(v - acc)
}

// LnPhiShift returns the dimensionless Peneloux correction -(c p)/(R t).
// InvalidInputError checks finite c (m^3/mol), then positive finite t (K), p (Pa).
// NoValueError reports a nonfinite correction.
func LnPhiShift[T Float](c, t, p T) (T, error) {
	if err := firstError(checkFinite("c", c), checkPositive("t", t), checkPositive("p", p)); err != nil {
		return 0, err
	}
	return value(-(c * p) / (fromF64[T](GasConstant) * t))
}
