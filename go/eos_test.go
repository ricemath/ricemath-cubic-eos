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
	functions := []func([]T) (T, error){
		func(a []T) (T, error) { return OmegaA[T](family(float64(a[0]))), nil },
		func(a []T) (T, error) { return OmegaB[T](family(float64(a[0]))), nil },
		func(a []T) (T, error) { return MFactor(family(float64(a[0])), a[1]) },
		func(a []T) (T, error) { return Alpha(family(float64(a[0])), a[1], a[2]) },
		func(a []T) (T, error) { return PureA(family(float64(a[0])), &Component[T]{a[1], a[2], a[3]}, a[4]) },
		func(a []T) (T, error) { return PureDaDt(family(float64(a[0])), &Component[T]{a[1], a[2], a[3]}, a[4]) },
		func(a []T) (T, error) { return PureB(family(float64(a[0])), &Component[T]{a[1], a[2], a[3]}) },
	}
	wants := [][3]int{{4, 0, 4}, {4, 0, 4}, {43, 3, 40}, {104, 20, 84}, {126, 18, 108}, {126, 18, 108}, {49, 13, 36}}
	for i, f := range functions {
		r := replay(t, names[i], f)
		t.Logf("%s: %+v", names[i], r)
		require(t, [3]int{r.Rows, r.ErrorRows, r.XRows} == wants[i], names[i], r)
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

func require(t *testing.T, ok bool, details ...any) {
	t.Helper()
	if !ok {
		t.Fatal(details...)
	}
}
