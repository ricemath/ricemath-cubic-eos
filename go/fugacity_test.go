package cubiceos

import (
	"errors"
	"math"
	"testing"
)

func lnPhiRow[T Float](a []T) (T, error) {
	c := caseOf(float64(a[1]))
	mix, err := caseMixture[T](family(float64(a[0])), c)
	if err != nil {
		return 0, err
	}
	n := mix.Count()
	out := make([]T, n)
	if err := LnPhi(mix, caseSlice[T](c, "x"), a[2], a[3], a[4], make([]T, 3*n), out); err != nil {
		return 0, err
	}
	return out[index(float64(a[5]))], nil
}

// Given values.tsv, when the ln_phi rows are replayed, then every row passes (159 rows).
func TestLnPhiReplayF64(t *testing.T) {
	r := replay(t, "ln_phi", lnPhiRow[float64])
	t.Logf("ln_phi: %+v", r)
	require(t, [3]int{r.Rows, r.ErrorRows, r.XRows} == [3]int{159, 21, 138}, r)
}

// Given values_f32.tsv, when the ln_phi rows are replayed, then every row passes (159 rows).
func TestLnPhiReplayF32(t *testing.T) {
	r := replay(t, "ln_phi", lnPhiRow[float32])
	t.Logf("ln_phi: %+v", r)
	require(t, [3]int{r.Rows, r.ErrorRows, r.XRows} == [3]int{159, 21, 9}, r)
}

func fugClose(a, b, k float64) bool {
	return math.Abs(a-b) <= k*epsilon[float64]()*math.Max(math.Abs(a), math.Abs(b))
}

// Given a mixture and any Z > B, when coefficients are weighted by x, then the sum equals the
// derivative-form residual Gibbs expression.
func TestLnPhiWeightedSumAtArbitraryZ(t *testing.T) {
	for code := range 4 {
		for _, id := range []float64{2, 3, 4} {
			c, f := caseOf(id), family(float64(code))
			mix, x := must(caseMixture[float64](f, c)), caseSlice[float64](c, "x")
			work, out := make([]float64, 3*mix.Count()), make([]float64, mix.Count())
			r := must(MixtureParams(mix, x, 300, work)).Reduced(300, 5e6)
			d1, d2 := deltas[float64](f)
			for _, z := range []float64{.3, .9, 2} {
				require(t, z > r.B && LnPhi(mix, x, 300, 5e6, z, work, out) == nil, f, id, z)
				var total, sum float64
				for _, v := range x {
					total += v
				}
				for i, v := range x {
					sum += v / total * out[i]
				}
				q := r.B/(z-r.B) - (r.A*z)/((z+d1*r.B)*(z+d2*r.B))
				want := q - r.LnZMinusB(z) - (r.A/r.B)*r.LogTerm(f, z)
				require(t, fugClose(sum, want, 64), f, id, z, sum, want)
			}
		}
	}
}

// Given low pressure and Z = 1, then coefficients tend to zero; given amounts scaled by three,
// then each coefficient stays within 16 eps relative.
func TestLnPhiIdealGasAndCompositionScale(t *testing.T) {
	for code := range 4 {
		for _, id := range []float64{2, 3, 4} {
			c := caseOf(id)
			mix, x := must(caseMixture[float64](family(float64(code)), c)), caseSlice[float64](c, "x")
			n := mix.Count()
			scaled := make([]float64, n)
			for i, v := range x {
				scaled[i] = 3 * v
			}
			work, out, other := make([]float64, 3*n), make([]float64, n), make([]float64, n)
			require(t, LnPhi(mix, x, 300, 1, 1, work, out) == nil)
			for _, v := range out {
				require(t, math.Abs(v) < 1e-4, code, id, out)
			}
			for _, z := range []float64{.3, .9, 2} {
				require(t, LnPhi(mix, x, 300, 5e6, z, work, out) == nil && LnPhi(mix, scaled, 300, 5e6, z, work, other) == nil)
				for i := range out {
					require(t, fugClose(out[i], other[i], 16), code, id, z, out, other)
				}
			}
		}
	}
}

// Given one component, when its amount changes, then the coefficient is bit-identical.
func TestLnPhiPureComponentAmount(t *testing.T) {
	c := caseOf(1)
	for code := range 4 {
		mix := must(caseMixture[float64](family(float64(code)), c))
		a, b, work := make([]float64, 1), make([]float64, 1), make([]float64, 3)
		require(t, LnPhi(mix, []float64{1}, 300, 5e6, .9, work, a) == nil && LnPhi(mix, []float64{2}, 300, 5e6, .9, work, b) == nil)
		require(t, math.Float64bits(a[0]) == math.Float64bits(b[0]), code, a, b)
	}
}

// Given invalid Z or short slices, when evaluated, then the named input fails; simultaneous
// invalid inputs fail in signature order before the Z > B check; errors.As gives the name.
func TestLnPhiInvalidInputsAndCheckOrder(t *testing.T) {
	c := caseOf(2)
	mix, x := must(caseMixture[float64](FamilyPr, c)), caseSlice[float64](c, "x")
	n := mix.Count()
	work, out := make([]float64, 3*n), make([]float64, n)
	b := must(MixtureParams(mix, x, 300, work)).Reduced(300, 5e6).B
	for _, z := range []float64{b, b * .5, 0, math.NaN(), math.Inf(1)} {
		require(t, errorMatches("InvalidInput:z", LnPhi(mix, x, 300, 5e6, z, work, out)), z)
	}
	var bad *InvalidInputError
	err := LnPhi(mix, x, 300, 5e6, b, work, out)
	require(t, errors.As(err, &bad) && bad.Name == "z" && errors.Is(err, ErrInvalidInput), err)
	for _, v := range []struct {
		want      string
		x         []float64
		t, p, z   float64
		work, out []float64
	}{
		{"out", x, 300, 5e6, b, work, out[:n-1]},
		{"work", x, 300, 5e6, .9, work[:3*n-1], nil},
		{"x", nil, math.NaN(), 0, 0, nil, nil},
		{"t", x, math.NaN(), 0, 0, nil, nil},
		{"p", x, 300, 0, 0, nil, nil},
		{"z", x, 300, 5e6, 0, nil, nil},
	} {
		err := LnPhi(mix, v.x, v.t, v.p, v.z, v.work, v.out)
		require(t, errorMatches("InvalidInput:"+v.want, err), v.want, err)
	}
}

var fugComponent = Component[float64]{190.6, 4.6e6, .011}

// Given a subcritical t, when the saturation functions run, then liquid and vapor fugacities
// are equal at the pressure, Z_L < Z_V, and the temperature solver inverts the pressure.
func TestSaturationPressureSaturationZSaturationTemperature(t *testing.T) {
	for _, f := range []Family{FamilyVanDerWaals, FamilySrk, FamilyPr, FamilyPr78} {
		mix := must(NewMixture(f, []Component[float64]{fugComponent}, nil))
		p := must(SaturationPressure(f, &fugComponent, 140))
		zs := must(SaturationZ(f, &fugComponent, 140))
		require(t, p > 0 && p < fugComponent.Pc && zs[0] < zs[1], f, p, zs)
		var l, v [1]float64
		work := make([]float64, 3)
		require(t, LnPhi(mix, []float64{1}, 140, p, zs[0], work, l[:]) == nil && LnPhi(mix, []float64{1}, 140, p, zs[1], work, v[:]) == nil)
		require(t, math.Abs(l[0]-v[0]) < 1e-8, f, l, v)
		require(t, math.Abs(must(SaturationTemperature(f, &fugComponent, p))-140) < 1e-6, f)
	}
}

// Given invalid or unreachable arguments, when the saturation functions run, then the error
// kind and input name follow the order tc, pc, omega, then t or p.
func TestSaturationPressureSaturationZSaturationTemperatureErrors(t *testing.T) {
	bad := func(c Component[float64]) *Component[float64] { return &c }
	for _, v := range []struct {
		want string
		c    *Component[float64]
		x    float64
	}{
		{"InvalidInput:tc", bad(Component[float64]{0, 4.6e6, .011}), 140},
		{"InvalidInput:pc", bad(Component[float64]{190.6, math.NaN(), .011}), 140},
		{"InvalidInput:omega", bad(Component[float64]{190.6, 4.6e6, 9}), 140},
		{"InvalidInput:t", &fugComponent, -1},
		{"NoValue", &fugComponent, 190.6},
	} {
		_, e1 := SaturationPressure(FamilyPr, v.c, v.x)
		_, e2 := SaturationZ(FamilyPr, v.c, v.x)
		require(t, errorMatches(v.want, e1) && errorMatches(v.want, e2), v.want, e1, e2)
	}
	_, err := SaturationTemperature(FamilyPr, &fugComponent, 0)
	require(t, errorMatches("InvalidInput:p", err), err)
	_, err = SaturationTemperature(FamilyPr, &fugComponent, 4.6e6)
	require(t, errorMatches("NoValue", err), err)
	_, err = SaturationTemperature(FamilyPr, &Component[float64]{0, 1, 0}, 1)
	require(t, errorMatches("InvalidInput:tc", err), err)
}

// Given one component, when bubble and dew pressures run, then both equal the saturation
// pressure and the other phase is the pure component.
func TestBubblePressureDewPressurePureComponent(t *testing.T) {
	mix := must(NewMixture(FamilyPr, []Component[float64]{fugComponent}, nil))
	want := must(SaturationPressure(FamilyPr, &fugComponent, 140))
	work, out := make([]float64, SaturationWork), make([]float64, 1)
	pb := must(BubblePressure(mix, []float64{2}, 140, work, out))
	require(t, math.Abs(pb-want) <= 1e-6*want && out[0] == 1, pb, want, out)
	pd := must(DewPressure(mix, []float64{2}, 140, work, out))
	require(t, math.Abs(pd-want) <= 1e-6*want && out[0] == 1, pd, want, out)
}

// Given invalid inputs, when bubble or dew pressure runs, then the first invalid input in the
// order feed, t, work, output is named.
func TestBubblePressureDewPressureInputOrder(t *testing.T) {
	c := caseOf(2)
	mix, x := must(caseMixture[float64](FamilyPr, c)), caseSlice[float64](c, "x")
	n, nan := mix.Count(), math.NaN()
	work, out := make([]float64, SaturationWork*n), make([]float64, n)
	for i, fn := range []func(*Mixture[float64], []float64, float64, []float64, []float64) (float64, error){BubblePressure[float64], DewPressure[float64]} {
		feed, other := [2]string{"x", "y"}[i], [2]string{"y", "x"}[i]
		for _, v := range []struct {
			want      string
			x         []float64
			t         float64
			work, out []float64
		}{
			{feed, nil, nan, nil, nil},
			{"t", x, nan, nil, nil},
			{"work", x, 300, work[:SaturationWork*n-1], nil},
			{other, x, 300, work, out[:n-1]},
		} {
			_, err := fn(mix, v.x, v.t, v.work, v.out)
			require(t, errorMatches("InvalidInput:"+v.want, err), i, v.want, err)
		}
	}
}

// Given a pure component, when the stability test and the tangent-plane distance run, then
// both give zero and the trial is the feed; invalid inputs fail in the documented order.
func TestStabilityTestTangentPlaneDistance(t *testing.T) {
	one := must(NewMixture(FamilyPr, []Component[float64]{fugComponent}, nil))
	out := make([]float64, 1)
	tm := must(StabilityTest(one, []float64{1}, 300, 1e5, make([]float64, 6), out))
	require(t, tm == 0 && out[0] == 1, tm, out)
	d := must(TangentPlaneDistance(one, []float64{1}, []float64{2}, 300, 1e5, make([]float64, 5)))
	require(t, d == 0, d)
	c := caseOf(2)
	mix, x := must(caseMixture[float64](FamilyPr, c)), caseSlice[float64](c, "x")
	nan := math.NaN()
	_, err := TangentPlaneDistance(mix, x, []float64{.5, .5}, 300, 5e6, make([]float64, 10))
	require(t, err == nil, err)
	_, err = TangentPlaneDistance(mix, []float64{1, 0}, []float64{.5, .5}, 300, 5e6, make([]float64, 10))
	require(t, errors.Is(err, ErrNoValue), err)
	for _, v := range []struct {
		want string
		z, w []float64
		t, p float64
		work int
	}{{"z", nil, nil, nan, nan, 0}, {"w", x, nil, nan, nan, 0}, {"t", x, x, nan, nan, 0}, {"p", x, x, 300, nan, 0}, {"work", x, x, 300, 5e6, 9}} {
		_, err := TangentPlaneDistance(mix, v.z, v.w, v.t, v.p, make([]float64, v.work))
		require(t, errorMatches("InvalidInput:"+v.want, err), v.want, err)
	}
	for _, v := range []struct {
		want string
		z    []float64
		t, p float64
		work int
		out  int
	}{{"z", nil, nan, nan, 0, 0}, {"t", x, nan, nan, 0, 0}, {"p", x, 300, nan, 0, 0}, {"work", x, 300, 5e6, 11, 0}, {"out", x, 300, 5e6, 12, 1}} {
		_, err := StabilityTest(mix, v.z, v.t, v.p, make([]float64, v.work), make([]float64, v.out))
		require(t, errorMatches("InvalidInput:"+v.want, err), v.want, err)
	}
	trial := make([]float64, 2)
	_, err = StabilityTest(mix, x, 300, 5e6, make([]float64, 12), trial)
	require(t, err == nil && math.Abs(trial[0]+trial[1]-1) < 1e-12, err, trial)
}
