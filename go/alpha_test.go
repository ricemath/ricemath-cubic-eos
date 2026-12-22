package cubiceos

import (
	"fmt"
	"math"
	"strconv"
	"strings"
	"testing"
)

func expansionNumber[T Float](t *testing.T, s string) T {
	t.Helper()
	v, err := strconv.ParseFloat(s, 64)
	if err != nil {
		t.Fatal(err)
	}
	return T(v)
}

// Given all alpha reference rows, when each native call runs, then it meets the Rust tolerance.
func replayAlpha[T Float](t *testing.T, tol float64) {
	t.Helper()
	rows := dataTable(t, "alpha.tsv").Rows
	if len(rows) < 500 {
		t.Fatal("missing reference rows")
	}
	for _, c := range rows {
		f := FamilyPr
		if c[1] == "Srk" {
			f = FamilySrk
		}
		form := alphaRowForm[T](t, c)
		var comps []Component[T]
		for _, s := range strings.Split(c[6], ";") {
			v := strings.Split(s, ":")
			comps = append(comps, Component[T]{expansionNumber[T](t, v[0]), expansionNumber[T](t, v[1]), expansionNumber[T](t, v[2])})
		}
		var x []T
		for _, s := range strings.Split(c[7], ";") {
			x = append(x, expansionNumber[T](t, s))
		}
		n := len(comps)
		k, forms := make([]T, n*n), make([]AlphaForm[T], n)
		for i := range n {
			forms[i] = form
			for j := range n {
				if i != j {
					k[i*n+j] = expansionNumber[T](t, c[8])
				}
			}
		}
		mix, err := NewMixture(f, comps, k)
		if err != nil {
			t.Fatal(err)
		}
		temp, arg := expansionNumber[T](t, c[9]), expansionNumber[T](t, c[10])
		phase := PhaseVapor
		if c[11] == "Liquid" {
			phase = PhaseLiquid
		}
		idx, err := strconv.Atoi(c[12])
		if err != nil {
			t.Fatal(err)
		}
		work, out := make([]T, AlphaWork*n), make([]T, n)
		cond := Conditions[T]{temp, arg, phase}
		got, err := callAlphaRow(c[0], f, form, comps, temp, arg, phase, idx, mix, forms, x, cond, work, out)
		want := expansionNumber[float64](t, c[13])
		if err != nil || math.IsNaN(float64(got)) || math.Abs(float64(got)-want) > tol*math.Max(math.Abs(want), 1e-3) {
			t.Fatalf("%v: got %v, error %v", c, got, err)
		}
	}
}

func TestAlphaReferenceF64(t *testing.T) { replayAlpha[float64](t, 1e-9) }
func TestAlphaReferenceF32(t *testing.T) { replayAlpha[float32](t, 2e-3) }

// Given invalid inputs, when each alpha operation runs, then it rejects the input.
func TestAlphaInvalid(t *testing.T) {
	f := AlphaForm[float64]{Kind: AlphaRk1949}
	c := Component[float64]{190.6, 4.6e6, .011}
	m, err := NewMixture(FamilySrk, []Component[float64]{c}, nil)
	if err != nil {
		t.Fatal(err)
	}
	w := make([]float64, AlphaWork)
	_, a := AlphaDerivs(f, 0, 300)
	_, b := PureADerivs(FamilySrk, f, &Component[float64]{}, 300)
	_, d := PressureAlpha(FamilySrk, f, &c, 300, 0)
	_, e := ZAlpha(FamilySrk, f, &c, 300, 0, PhaseVapor)
	_, g := LnPhiAlpha(FamilySrk, f, &c, 300, 0, PhaseVapor)
	_, h := MixturePressureAlpha(m, nil, []float64{1}, 300, 1e-3, w)
	_, i := MixtureZAlpha(m, []AlphaForm[float64]{f}, []float64{1}, Conditions[float64]{300, 1e5, PhaseVapor}, nil)
	_, j := MixtureLnPhiAlpha(m, []AlphaForm[float64]{f}, []float64{1}, Conditions[float64]{300, 1e5, PhaseVapor}, w, nil)
	for _, e := range []error{a, b, d, e, g, h, i, j} {
		if e == nil {
			t.Fatal("invalid input accepted")
		}
	}
	for _, kind := range []AlphaKind{AlphaTwu, AlphaMathiasCopeman} {
		for p := range 3 {
			fm := AlphaForm[float64]{Kind: kind}
			params := []*float64{&fm.P1, &fm.P2, &fm.P3}
			*params[p] = math.NaN()
			if _, err := AlphaDerivs(fm, c.Tc, 300); err == nil {
				t.Fatal("nonfinite parameter accepted")
			}
		}
	}
}

func ExampleAlphaDerivs() {
	d, err := AlphaDerivs(AlphaForm[float64]{Kind: AlphaRk1949}, 190.0, 190.0)
	fmt.Printf("alpha = %.0f, error = %v\n", d.Value, err)
	// Output: alpha = 1, error = <nil>
}

func callAlphaRow[T Float](op string, f Family, form AlphaForm[T], comps []Component[T], temp, arg T, phase Phase, idx int, mix *Mixture[T], forms []AlphaForm[T], x []T, cond Conditions[T], work, out []T) (T, error) {
	var err error
	var got T
	var d AlphaDerivatives[T]
	switch op {
	case "alpha_derivs":
		d, err = AlphaDerivs(form, comps[0].Tc, temp)
		got = []T{d.Value, d.D1, d.D2}[idx]
	case "pure_a_derivs":
		d, err = PureADerivs(f, form, &comps[0], temp)
		got = []T{d.Value, d.D1, d.D2}[idx]
	case "pressure_alpha":
		got, err = PressureAlpha(f, form, &comps[0], temp, arg)
	case "z_alpha":
		got, err = ZAlpha(f, form, &comps[0], temp, arg, phase)
	case "ln_phi_alpha":
		var r AlphaFugacity[T]
		r, err = LnPhiAlpha(f, form, &comps[0], temp, arg, phase)
		got = r.LnPhi
	case "mixture_pressure_alpha":
		got, err = MixturePressureAlpha(mix, forms, x, temp, arg, work)
	case "mixture_z_alpha":
		got, err = MixtureZAlpha(mix, forms, x, cond, work)
	case "mixture_ln_phi_alpha":
		_, err = MixtureLnPhiAlpha(mix, forms, x, cond, work, out)
		got = out[idx]
	default:
		panic("unknown alpha operation")
	}
	return got, err
}

func alphaRowForm[T Float](t *testing.T, c []string) AlphaForm[T] {
	t.Helper()
	form := AlphaForm[T]{Kind: AlphaRk1949}
	if c[2] == "twu" {
		form.Kind = AlphaTwu
	}
	if c[2] == "mc" {
		form.Kind = AlphaMathiasCopeman
	}
	form.P1, form.P2, form.P3 = expansionNumber[T](t, c[3]), expansionNumber[T](t, c[4]), expansionNumber[T](t, c[5])
	return form
}
