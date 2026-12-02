package cubiceos

import (
	"errors"
	"math"
	"testing"
)

func TestReplayF64(t *testing.T) { replayEOS[float64](t) }
func TestReplayF32(t *testing.T) { replayEOS[float32](t) }
func replayEOS[T Float](t *testing.T) {
	t.Helper()
	fs := []func([]T) (T, error){func(a []T) (T, error) { return OmegaA[T](family(float64(a[0]))), nil }, func(a []T) (T, error) { return OmegaB[T](family(float64(a[0]))), nil }, func(a []T) (T, error) { return MFactor(family(float64(a[0])), a[1]) }, func(a []T) (T, error) { return Alpha(family(float64(a[0])), a[1], a[2]) }, func(a []T) (T, error) { return PureA(family(float64(a[0])), &Component[T]{a[1], a[2], a[3]}, a[4]) }, func(a []T) (T, error) { return PureDaDt(family(float64(a[0])), &Component[T]{a[1], a[2], a[3]}, a[4]) }, func(a []T) (T, error) { return PureB(family(float64(a[0])), &Component[T]{a[1], a[2], a[3]}) }}
	names := []string{"omega_a", "omega_b", "m_factor", "alpha", "pure_a", "pure_da_dt", "pure_b"}
	wants := [][3]int{{4, 0, 4}, {4, 0, 4}, {43, 3, 40}, {104, 20, 84}, {126, 18, 108}, {126, 18, 108}, {49, 13, 36}}
	for i, f := range fs {
		r := replay(t, names[i], f)
		t.Logf("%s: %+v", names[i], r)
		if [3]int{r.Rows, r.ErrorRows, r.XRows} != wants[i] {
			t.Errorf("%s: %+v", names[i], r)
		}
	}
}

func TestPureAProperties(t *testing.T) {
	c := Component[float64]{369.89, 4.2512e6, 0.1521}
	for _, f := range []Family{FamilySrk, FamilyPr, FamilyPr78} {
		a, err := Alpha(f, 0.3, 1.0)
		if err != nil || a != 1 {
			t.Fatal(a, err)
		}
		got, err := PureA(f, &c, c.Tc)
		rtc := GasConstant * c.Tc
		want := OmegaA[float64](f) * rtc * rtc / c.Pc
		if err != nil || abs(got-want) > 2*epsilon[float64]()*abs(want) {
			t.Fatal(got, err)
		}
		for _, temp := range []float64{200, 369.89, 600} {
			hi, e1 := PureA(f, &c, temp+1e-3)
			lo, e2 := PureA(f, &c, temp-1e-3)
			d, e3 := PureDaDt(f, &c, temp)
			if e1 != nil || e2 != nil || e3 != nil || abs(d-(hi-lo)/2e-3) > 1e-7*abs(d) {
				t.Fatal("derivative", f, temp)
			}
		}
	}
}

func TestPureAVanDerWaalsAndCoVolume(t *testing.T) {
	c := Component[float64]{369.89, 4.2512e6, 0.1521}
	for _, temp := range []float64{100, 369.89, 2000} {
		a, e1 := PureA(FamilyVanDerWaals, &c, temp)
		b, e2 := PureA(FamilyVanDerWaals, &c, 1)
		d, e3 := PureDaDt(FamilyVanDerWaals, &c, temp)
		if e1 != nil || e2 != nil || e3 != nil || a != b || d != 0 {
			t.Fatal("van der Waals")
		}
	}
	b, err := PureB(FamilyPr, &c)
	c.Tc *= 2
	twice, e2 := PureB(FamilyPr, &c)
	if err != nil || e2 != nil || abs(twice-2*b) > 2*epsilon[float64]()*abs(2*b) || OmegaB[float64](FamilyVanDerWaals) != 0.125 || OmegaA[float32](FamilyPr) != OmegaA[float32](FamilyPr78) {
		t.Fatal("co-volume")
	}
}

func TestComponentInputChecks(t *testing.T) {
	for _, v := range []struct {
		c    Component[float64]
		temp float64
		name string
	}{{Component[float64]{0, 0, 4}, -1, "tc"}, {Component[float64]{300, math.NaN(), 4}, -1, "pc"}, {Component[float64]{300, 5e6, 3.5}, -1, "omega"}, {Component[float64]{300, 5e6, .15}, -1, "t"}, {Component[float64]{300, 5e6, .15}, 1e9, "t"}} {
		_, err := PureA(FamilyPr, &v.c, v.temp)
		var bad *InvalidInputError
		if !errors.As(err, &bad) || bad.Name != v.name {
			t.Fatal(v, err)
		}
	}
	_, err := Alpha(FamilyPr78, float32(.7), 20)
	if !errorMatches("InvalidInput:tr", err) {
		t.Fatal(err)
	}
	_, err = MFactor(FamilySrk, math.Inf(1))
	if !errorMatches("InvalidInput:omega", err) {
		t.Fatal(err)
	}
	_, err = PureB[float64](FamilyPr, nil)
	if !errorMatches("InvalidInput:comp", err) {
		t.Fatal(err)
	}
}

func TestFamilyPhaseReduced(t *testing.T) {
	for _, f := range []Family{FamilyVanDerWaals, FamilySrk, FamilyPr, FamilyPr78} {
		d1, d2 := deltas[float64](f)
		if abs((d1-d2)-deltaDiff[float64](f)) > 4*epsilon[float64]() || f.String() == "" {
			t.Fatal(f)
		}
	}
	d1, d2 := deltas[float64](FamilyPr)
	if abs(d1*d2+1) > 4*epsilon[float64]() || mOf(FamilyPr78, .491) != mOf(FamilyPr, .491) || mOf(FamilyPr78, .8) <= mOf(FamilyPr, .8) {
		t.Fatal("PR78")
	}
	for _, p := range []Phase{PhaseLiquid, PhaseVapor, PhaseStable} {
		if p.String() == "" {
			t.Fatal(p)
		}
	}
	r := Reduced[float32]{.4, .01}
	z := float32(.9)
	a, b := deltas[float32](FamilyPr)
	want := ln((z+a*.01)/(z+b*.01)) / (a - b)
	if abs(r.LnZMinusB(z)-ln(z-.01)) > 4*epsilon[float32]() || abs(r.LogTerm(FamilyPr, z)-want) > 512*epsilon[float32]()*want {
		t.Fatal(r)
	}
	q := Reduced[float64]{0, .25}
	if q.LogTerm(FamilyVanDerWaals, .5) != .5 || q.LogTerm(FamilySrk, .5) != ln_1p(.5) || q.LnZMinusB(3.25) != ln(3.0) {
		t.Fatal("reduced branches")
	}
}

func TestAlphaFloatHelpers(t *testing.T) {
	type single float32
	if !is32[single]() || is32[float64]() || fromF64[single](.1) != single(.1) || epsilon[float64]() != 0x1p-52 || abs(math.Copysign(0, -1)) != 0 || sqrt(float32(4)) != 2 || exp(0.0) != 1 || cbrt(float32(-27)) != -3 || cos(0.0) != 1 || acos(1.0) != 0 || mul_add(float32(.5), 4, -2) != 0 {
		t.Fatal("float helpers")
	}
}

func TestComponentHelperChecks(t *testing.T) {
	if checkPositive("x", 0.0) == nil || checkPositive("x", math.NaN()) == nil || checkPositive("x", math.Inf(1)) == nil || checkFinite("x", math.Inf(-1)) == nil || checkFinite("x", -3.0) != nil || checkMinLen("work", 5, 6) == nil || checkMinLen("work", 6, 6) != nil {
		t.Fatal("checks")
	}
	for _, v := range [][]float64{{.5}, {.5, -.1}, {0, 0}, {math.NaN(), 1}, {math.MaxFloat64, math.MaxFloat64}} {
		if _, err := checkFractions("x", v, 2); err == nil {
			t.Fatal(v)
		}
	}
	if sum, err := checkFractions("x", []float32{0, 2}, 2); err != nil || sum != 2 {
		t.Fatal(sum, err)
	}
	if _, err := value(math.Inf(1)); !errors.Is(err, ErrNoValue) {
		t.Fatal(err)
	}
}
