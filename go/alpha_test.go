package cubiceos

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

func alphaNum(t *testing.T, s string) float64 {
	t.Helper()
	v, err := strconv.ParseFloat(s, 64)
	if err != nil {
		t.Fatal(err)
	}
	return v
}

// alphaReplayInputs reads the mixture and alpha form of one reference row.
func alphaReplayInputs[T Float](t *testing.T, c []string) (*Mixture[T], AlphaForm[T], []T) {
	t.Helper()
	fam := FamilyPr
	if c[1] == "Srk" {
		fam = FamilySrk
	}
	form := AlphaForm[T]{P1: T(alphaNum(t, c[3])), P2: T(alphaNum(t, c[4])), P3: T(alphaNum(t, c[5]))}
	switch c[2] {
	case "rk":
		form.Kind = AlphaRk1949
	case "twu":
		form.Kind = AlphaTwu
	default:
		form.Kind = AlphaMathiasCopeman
	}
	componentFields := strings.Split(c[6], ";")
	comps := make([]Component[T], 0, len(componentFields))
	for _, s := range componentFields {
		v := strings.Split(s, ":")
		comps = append(comps, Component[T]{T(alphaNum(t, v[0])), T(alphaNum(t, v[1])), T(alphaNum(t, v[2]))})
	}
	fractionFields := strings.Split(c[7], ";")
	x := make([]T, 0, len(fractionFields))
	for _, s := range fractionFields {
		x = append(x, T(alphaNum(t, s)))
	}
	n := len(comps)
	kij := make([]T, n*n)
	for i := 0; i < n; i++ {
		for j := 0; j < n; j++ {
			if i != j {
				kij[i*n+j] = T(alphaNum(t, c[8]))
			}
		}
	}
	mix, err := NewMixture(fam, comps, kij)
	if err != nil {
		t.Fatal(err)
	}
	return mix, form, x
}

// alphaReplayValue evaluates the operation named by one reference row.
func alphaReplayValue[T Float](t *testing.T, c []string) (T, error) {
	t.Helper()
	mix, form, x := alphaReplayInputs[T](t, c)
	fam, comps, n := mix.family, mix.comps, mix.Count()
	tt, arg := T(alphaNum(t, c[9])), T(alphaNum(t, c[10]))
	phase := PhaseVapor
	if c[11] == "Liquid" {
		phase = PhaseLiquid
	}
	idx := int(alphaNum(t, c[12]))
	forms := make([]AlphaForm[T], n)
	for i := range forms {
		forms[i] = form
	}
	work := make([]T, AlphaWork*n)
	cond := AlphaConditions[T]{T: tt, P: arg, Phase: phase}
	pick := func(d AlphaDerivs[T], e error) (T, error) { return [3]T{d.Value, d.D1, d.D2}[idx], e }
	var got T
	var err error
	switch c[0] {
	case "alpha_derivs":
		got, err = pick(AlphaDerivations(form, comps[0].Tc, tt))
	case "pure_a_derivs":
		got, err = pick(PureADerivations(fam, form, &comps[0], tt))
	case "pressure_alpha":
		got, err = PressureAlpha(fam, form, &comps[0], tt, arg)
	case "z_alpha":
		got, err = ZAlpha(fam, form, &comps[0], tt, arg, phase)
	case "ln_phi_alpha":
		got, _, err = LnPhiAlpha(fam, form, &comps[0], tt, arg, phase)
	case "mixture_pressure_alpha":
		got, err = MixturePressureAlpha(mix, forms, x, tt, arg, work)
	case "mixture_z_alpha":
		got, err = MixtureZAlpha(mix, forms, x, cond, work)
	case "mixture_ln_phi_alpha":
		out := make([]T, n)
		_, err = MixtureLnPhiAlpha(mix, forms, x, cond, work, out)
		got = out[idx]
	default:
		t.Fatalf("unknown op %s", c[0])
	}
	return got, err
}

// alphaReplay replays every row of tests/data/alpha.tsv with the tolerance of tests/alpha.rs.
func alphaReplay[T Float](t *testing.T, tol float64) int {
	t.Helper()
	rows := 0
	for _, c := range dataTable(t, "alpha.tsv").Rows {
		got, err := alphaReplayValue[T](t, c)
		want := alphaNum(t, c[13])
		if err != nil {
			t.Fatalf("%v: %v", c, err)
		}
		if math.Abs(float64(got)-want) > tol*math.Max(math.Abs(want), 1e-3) {
			t.Fatalf("%v: got %v", c, got)
		}
		rows++
	}
	return rows
}

func TestAlphaReplayFloat64(t *testing.T) {
	if n := alphaReplay[float64](t, 1e-9); n < 500 {
		t.Fatalf("only %d rows", n)
	}
}

func TestAlphaReplayFloat32(t *testing.T) {
	if n := alphaReplay[float32](t, 2e-3); n < 500 {
		t.Fatalf("only %d rows", n)
	}
}

func TestAlphaInvalidInput(t *testing.T) {
	_, err := AlphaDerivations(AlphaForm[float64]{}, 190.6, -1)
	var bad *InvalidInputError
	if !errors.As(err, &bad) || bad.Name != "t" {
		t.Fatalf("got %v", err)
	}
	_, err = AlphaDerivations(AlphaForm[float64]{Kind: AlphaTwu, P1: math.NaN()}, 190.6, 200)
	if !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("got %v", err)
	}
}

func TestAlphaKijOutsideMatrixIsZero(t *testing.T) {
	comps := []Component[float64]{{190.564, 4.5992e6, 0.01142}, {425.125, 3.796e6, 0.201}}
	mix, err := NewMixture(FamilySrk, comps, []float64{0, 0.03, 0.03, 0})
	if err != nil {
		t.Fatal(err)
	}
	for _, ij := range [][2]int{{2, 0}, {0, 2}, {2, 2}, {-1, 0}} {
		if got := alphaKij(mix, ij[0], ij[1]); got != 0 {
			t.Fatalf("kij%v = %v", ij, got)
		}
	}
	if alphaKij(mix, 0, 1) != 0.03 {
		t.Fatal("inside value changed")
	}
}
