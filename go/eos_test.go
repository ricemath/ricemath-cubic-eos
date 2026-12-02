package cubiceos

import (
	"math"
	"testing"
)

func TestReplayF64(t *testing.T) { replayEOS[float64](t) }
func TestReplayF32(t *testing.T) { replayEOS[float32](t) }
func replayEOS[T Float](t *testing.T) {
	t.Helper()
	names := []string{"omega_a", "omega_b", "m_factor", "alpha", "pure_a", "pure_da_dt", "pure_b"}
	functions := []any{OmegaA[T], OmegaB[T], MFactor[T], Alpha[T], PureA[T], PureDaDt[T], PureB[T]}
	wants := [][3]int{{4, 0, 4}, {4, 0, 4}, {43, 3, 40}, {104, 20, 84}, {126, 18, 108}, {126, 18, 108}, {49, 13, 36}}
	for i, f := range functions {
		r := replay(t, names[i], func(a []T) (T, error) { return callEOS(f, a) })
		t.Logf("%s: %+v", names[i], r)
		require(t, !([3]int{r.Rows, r.ErrorRows, r.XRows} != wants[i]), names[i], r)
	}
}

func TestPureAProperties(t *testing.T) {
	c := Component[float64]{369.89, 4.2512e6, 0.1521}
	for f := FamilyVanDerWaals; f <= FamilyPr78; f++ {
		rtc := GasConstant * c.Tc
		require(t, must(Alpha(f, .3, 1.0)) == 1 && abs(must(PureA(f, &c, c.Tc))-OmegaA[float64](f)*rtc*rtc/c.Pc) <= 2*epsilon[float64]()*abs(must(PureA(f, &c, c.Tc))), "critical", f)
		for _, temp := range []float64{200, 369.89, 600} {
			d := must(PureDaDt(f, &c, temp))
			fd := (must(PureA(f, &c, temp+1e-3)) - must(PureA(f, &c, temp-1e-3))) / 2e-3
			require(t, abs(d-fd) <= 1e-7*abs(d), "derivative", f, temp)
			if f == FamilyVanDerWaals {
				require(t, d == 0 && must(PureA(f, &c, temp)) == must(PureA(f, &c, 1)), "VdW")
			}
		}
	}
	b := must(PureB(FamilyPr, &c))
	c.Tc *= 2
	require(t, abs(must(PureB(FamilyPr, &c))-2*b) <= 2*epsilon[float64]()*abs(2*b) && OmegaB[float64](FamilyVanDerWaals) == .125 && OmegaA[float32](FamilyPr) == OmegaA[float32](FamilyPr78), "co-volume")
}

func TestComponentInputChecks(t *testing.T) {
	for _, a := range [][]float64{{0, 0, 4, -1}, {300, math.NaN(), 4, -1}, {300, 5e6, 3.5, -1}, {300, 5e6, .15, -1}, {300, 5e6, .15, 1e9}} {
		_, err := PureA(FamilyPr, &Component[float64]{a[0], a[1], a[2]}, a[3])
		require(t, err != nil, a)
	}
	_, err := Alpha(FamilyPr78, float32(.7), 20)
	require(t, errorMatches("InvalidInput:tr", err), err)
	_, err = PureB[float64](FamilyPr, nil)
	require(t, errorMatches("InvalidInput:comp", err), err)
}

func TestFamilyPhaseReduced(t *testing.T) {
	for f := FamilyVanDerWaals; f <= FamilyPr78; f++ {
		d1, d2 := deltas[float64](f)
		require(t, abs(d1-d2-deltaDiff[float64](f)) <= 4*epsilon[float64]() && f.String() != "", f)
	}
	d1, d2 := deltas[float64](FamilyPr)
	require(t, abs(d1*d2+1) <= 4*epsilon[float64]() && mOf(FamilyPr78, .491) == mOf(FamilyPr, .491) && mOf(FamilyPr78, .8) > mOf(FamilyPr, .8), "PR78")
	require(t, PhaseLiquid.String() == "Liquid" && PhaseVapor.String() == "Vapor" && PhaseStable.String() == "Stable", "phases")
	r, z := Reduced[float32]{.4, .01}, float32(.9)
	a, b := deltas[float32](FamilyPr)
	require(t, abs(r.LnZMinusB(z)-ln(z-.01)) <= 4*epsilon[float32]() && abs(r.LogTerm(FamilyPr, z)-ln((z+a*.01)/(z+b*.01))/(a-b)) <= 512*epsilon[float32]()*r.LogTerm(FamilyPr, z), "reduced")
	q := Reduced[float64]{0, .25}
	require(t, q.LogTerm(FamilyVanDerWaals, .5) == .5 && q.LogTerm(FamilySrk, .5) == ln1p(.5) && q.LnZMinusB(3.25) == ln(3.0), "branches")
}

func TestAlphaFloatHelpers(t *testing.T) {
	type single float32
	require(t, !(!is32[single]() || is32[float64]() || fromF64[single](.1) != single(.1) || epsilon[float64]() != 0x1p-52 || abs(math.Copysign(0, -1)) != 0 || sqrt(float32(4)) != 2 || exp(0.0) != 1 || cbrt(float32(-27)) != -3 || cos(0.0) != 1 || acos(1.0) != 0 || mulAdd(float32(.5), 4, -2) != 0), "float helpers")
}

func TestComponentHelperChecks(t *testing.T) {
	require(t, !(checkPositive("x", 0.0) == nil || checkPositive("x", math.NaN()) == nil || checkPositive("x", math.Inf(1)) == nil || checkFinite("x", math.Inf(-1)) == nil || checkFinite("x", -3.0) != nil || checkMinLen("work", 5, 6) == nil || checkMinLen("work", 6, 6) != nil), "checks")
	for _, v := range [][]float64{{.5}, {.5, -.1}, {0, 0}, {math.NaN(), 1}, {math.MaxFloat64, math.MaxFloat64}} {
		_, err := checkFractions("x", v, 2)
		require(t, err != nil, v)
	}
	sum, err := checkFractions("x", []float32{0, 2}, 2)
	require(t, err == nil && sum == 2, sum)
	_, err = value(math.Inf(1))
	require(t, errorMatches("NoValue", err))
}

func require(t *testing.T, ok bool, details ...any) {
	t.Helper()
	if !ok {
		t.Fatal(details...)
	}
}
