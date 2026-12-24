package cubiceos

import (
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

type refRow struct {
	fn, output string
	family     Family
	form       AlphaForm[float64]
	phase      Phase
	x, grad    []float64
	value      float64
}

func floats(t *testing.T, s string) []float64 {
	t.Helper()
	parts := strings.Split(s, ",")
	out := make([]float64, 0, len(parts))
	for _, p := range parts {
		v, err := strconv.ParseFloat(p, 64)
		if err != nil {
			t.Fatal(err)
		}
		out = append(out, v)
	}
	return out
}

func refRows(t *testing.T) []refRow {
	t.Helper()
	raw, err := os.ReadFile("../tests/data/uncertain_reference.tsv")
	if err != nil {
		t.Fatal(err)
	}
	var rows []refRow
	for _, l := range strings.Split(strings.TrimSpace(string(raw)), "\n")[2:] {
		c := strings.Split(l, "\t")
		if strings.HasPrefix(c[0], "z_roots") || strings.HasPrefix(c[0], "z_phase") || strings.HasPrefix(c[0], "saturation_") {
			continue
		}
		fam, _ := strconv.Atoi(c[1])
		r := refRow{fn: c[0], output: c[5], family: Family(fam), phase: PhaseLiquid, x: floats(t, c[4]), grad: floats(t, c[7])}
		if c[3] == "1" {
			r.phase = PhaseVapor
		}
		kind, par, _ := strings.Cut(c[2], ":")
		switch kind {
		case "twu", "mc":
			p := floats(t, par)
			r.form = AlphaForm[float64]{AlphaTwu, p[0], p[1], p[2]}
			if kind == "mc" {
				r.form.Kind = AlphaMathiasCopeman
			}
		}
		r.value, _ = strconv.ParseFloat(c[6], 64)
		rows = append(rows, r)
	}
	return rows
}

func near(a, b, rel float64) bool {
	return math.Abs(a-b) <= rel*math.Max(math.Abs(a), math.Abs(b))+1e-300
}

func checkRow(t *testing.T, r refRow, v float64, g []float64) {
	t.Helper()
	if !near(v, r.value, 1e-9) || len(g) != len(r.grad) {
		t.Fatalf("%s %v %v %s: value %v want %v", r.fn, r.family, r.x, r.output, v, r.value)
	}
	for i, e := range r.grad {
		if (e == 0 && g[i] != 0) || (e != 0 && !near(g[i], e, 1e-9)) {
			t.Fatalf("%s %v %v %s: gradient %d is %v want %v", r.fn, r.family, r.x, r.output, i, g[i], e)
		}
	}
}

func pick3(name string, a AlphaDerivsResult[float64]) Result[float64] {
	return map[string]Result[float64]{"value": a.Value, "d1": a.D1, "d2": a.D2}[name]
}

func measuredAll(x []float64) []Measured[float64] {
	m := make([]Measured[float64], len(x))
	for i, v := range x {
		m[i] = Exact(v)
	}
	return m
}

// replayRow runs the Propagate form and the U form of a row; they must agree bit for bit.
func replayRow(t *testing.T, r refRow) (res Result[float64]) {
	t.Helper()
	x, zero, m := r.x, make([]float64, len(r.x)), measuredAll(r.x)
	f, form := r.family, r.form
	switch r.fn {
	case "pure_b":
		res = PureBPropagate(f, x, zero, nil)
		if u := PureBU(f, m[0], m[1], m[2]); u.Value != res.Value {
			t.Fatal("U form differs")
		}
		if plain, _ := PureB(f, compOf(x)); plain != res.Value {
			t.Fatal("plain differs")
		}
	case "alpha_derivs":
		res = pick3(r.output, AlphaDerivationsPropagate(form, x, zero, nil))
		if u := pick3(r.output, AlphaDerivationsU(form, m[0], m[1])); u.Value != res.Value {
			t.Fatal("U form differs")
		}
	case "pure_a_derivs":
		res = pick3(r.output, PureADerivationsPropagate(f, form, x, zero, nil))
		if u := pick3(r.output, PureADerivationsU(f, form, m[0], m[1], m[2], m[3])); u.Value != res.Value {
			t.Fatal("U form differs")
		}
	case "pressure_alpha":
		res = PressureAlphaPropagate(f, form, x, zero, nil)
		if u := PressureAlphaU(f, form, m[0], m[1], m[2], m[3], m[4]); u.Value != res.Value {
			t.Fatal("U form differs")
		}
	case "z_alpha":
		res = ZAlphaPropagate(f, form, x, zero, r.phase, nil)
		if u := ZAlphaU(f, form, m[0], m[1], m[2], m[3], m[4], r.phase); u.Value != res.Value {
			t.Fatal("U form differs")
		}
	default:
		res = replayOther(t, r)
	}
	if res.Err != nil {
		t.Fatalf("%s %v: %v", r.fn, r.x, res.Err)
	}
	return res
}

func replayOther(t *testing.T, r refRow) (res Result[float64]) {
	t.Helper()
	x, zero, m := r.x, make([]float64, len(r.x)), measuredAll(r.x)
	f, form := r.family, r.form
	switch r.fn {
	case "ln_phi_alpha":
		p := LnPhiAlphaPropagate(f, form, x, zero, r.phase, nil)
		res = p.LnPhi
		if r.output == "z" {
			res = p.Z
		}
		if u := LnPhiAlphaU(f, form, m[0], m[1], m[2], m[3], m[4], r.phase); u.LnPhi.Value != p.LnPhi.Value || u.Z.Value != p.Z.Value {
			t.Fatal("U form differs")
		}
	case "ln_phi_shift":
		res = LnPhiShiftPropagate(x, zero, nil)
		if u := LnPhiShiftU(m[0], m[1], m[2]); u.Value != res.Value {
			t.Fatal("U form differs")
		}
	case "wilson_k":
		res = WilsonKPropagate(x, zero, nil)
		if u := WilsonKU(m[0], m[1], m[2], m[3], m[4]); u.Value != res.Value {
			t.Fatal("U form differs")
		}
	case "wilson_ln_k":
		res = WilsonLnKPropagate(x, zero, nil)
		if u := WilsonLnKU(m[0], m[1], m[2], m[3], m[4]); u.Value != res.Value {
			t.Fatal("U form differs")
		}
	case "wilson_pressure":
		res = WilsonPressurePropagate(x, zero, nil)
		if u := WilsonPressureU(m[0], m[1], m[2], m[3]); u.Value != res.Value {
			t.Fatal("U form differs")
		}
	default:
		t.Fatalf("unknown function %s", r.fn)
	}
	return res
}

func TestUncertainRestReplaysTheReferenceRows(t *testing.T) {
	seen := map[string]int{}
	for _, r := range refRows(t) {
		res := replayRow(t, r)
		checkRow(t, r, res.Value, res.Gradient)
		seen[r.fn]++
	}
	for _, name := range []string{"pure_b", "alpha_derivs", "pure_a_derivs", "pressure_alpha", "z_alpha", "ln_phi_alpha", "ln_phi_shift", "wilson_k", "wilson_ln_k", "wilson_pressure"} {
		if seen[name] == 0 {
			t.Fatalf("no reference row replayed for %s", name)
		}
	}
}

func TestUncertainRestExactInputsGiveZeroStdDev(t *testing.T) {
	e := Exact[float64]
	x := []float64{369.89, 4.2512e6, 0.1521, 300, 1e6}
	m := measuredAll(x)
	if r := ZAlphaU(FamilyPr, AlphaForm[float64]{}, m[0], m[1], m[2], m[3], m[4], PhaseVapor); r.Err != nil || r.StdDev != 0 {
		t.Fatalf("z %v", r)
	}
	l := LnPhiAlphaU(FamilyPr, AlphaForm[float64]{}, m[0], m[1], m[2], m[3], m[4], PhaseVapor)
	if l.Err != nil || l.LnPhi.StdDev != 0 || l.Z.StdDev != 0 {
		t.Fatalf("ln phi %v", l)
	}
	a := AlphaDerivationsU(AlphaForm[float64]{}, e(190), e(150))
	if a.Err != nil || a.Value.StdDev != 0 || a.D1.StdDev != 0 || a.D2.StdDev != 0 {
		t.Fatalf("alpha %v", a)
	}
	if r := WilsonPressureU(m[0], m[1], m[2], m[3]); r.Err != nil || r.StdDev != 0 {
		t.Fatalf("wilson %v", r)
	}
}

func TestUncertainRestLinkedInputsUseTheCorrelationMatrix(t *testing.T) {
	x := []float64{190.564, 4599200, 0.01142, 152.4512, 1e5}
	u := []float64{0.5, 1e4, 0, 0.3, 100}
	c := [][]float64{{1, 0.4, 0, 0.5, 0}, {0.4, 1, 0, 0, 0.3}, {0, 0, 1, 0, 0}, {0.5, 0, 0, 1, 0}, {0, 0.3, 0, 0, 1}}
	r := WilsonKPropagate(x, u, c)
	var v float64
	for i := range x {
		for j := range x {
			v += r.Gradient[i] * r.Gradient[j] * u[i] * u[j] * c[i][j]
		}
	}
	if r.Err != nil || !near(r.StdDev, math.Sqrt(v), 1e-12) {
		t.Fatalf("%v want %v", r, math.Sqrt(v))
	}
	if ind := WilsonKPropagate(x, u, nil); near(ind.StdDev, r.StdDev, 1e-6) {
		t.Fatal("the correlation must change the std_dev")
	}
	var bc *BadCorrelationError
	bad := [][]float64{{1, 0.5, 0, 0, 0}, {0.4, 1, 0, 0, 0}, {0, 0, 1, 0, 0}, {0, 0, 0, 1, 0}, {0, 0, 0, 0, 1}}
	if r := WilsonLnKPropagate(x, u, bad); !errors.As(r.Err, &bc) {
		t.Fatalf("%v", r.Err)
	}
	if r := PureBPropagate(FamilyPr, x[:3], u[:3], c[:3]); !errors.Is(r.Err, ErrBadCorrelation) {
		t.Fatalf("%v", r.Err)
	}
}

func TestUncertainRestMathiasCopemanSeam(t *testing.T) {
	form := AlphaForm[float64]{AlphaMathiasCopeman, 0.7, 0.2, 0.1}
	a := AlphaDerivationsU(form, Exact(190.0), Measured[float64]{190, 0.5})
	if a.Err != nil || a.Value.Err != nil || a.Value.Warning == nil || a.D1.Err != nil {
		t.Fatalf("%v", a)
	}
	var un *UnavailableError
	if !errors.As(a.D2.Err, &un) || !strings.HasPrefix(a.D2.Err.Error(), "unavailable: ") || !math.IsNaN(a.D2.Value) {
		t.Fatalf("d2 must be unavailable: %v", a.D2)
	}
	far := AlphaDerivationsU(form, Exact(190.0), Measured[float64]{150, 0.5})
	if far.Value.Err != nil || far.D1.Err != nil || far.D2.Err != nil {
		t.Fatalf("%v", far)
	}
	rk := AlphaDerivationsU(AlphaForm[float64]{}, Exact(190.0), Measured[float64]{190, 0.5})
	if rk.D2.Err != nil || rk.Value.Warning != nil {
		t.Fatalf("%v", rk)
	}
	checkSeamWarnings(t, form)
}

func checkSeamWarnings(t *testing.T, form AlphaForm[float64]) {
	t.Helper()
	e := Exact[float64]
	tt := Measured[float64]{190, 0.5}
	if pa := PureADerivationsU(FamilyPr, form, e(190), e(4.6e6), e(0.01), tt); pa.Value.Warning == nil {
		t.Fatalf("%v", pa)
	}
	if p := PressureAlphaU(FamilyPr, form, e(190), e(4.6e6), e(0.01), tt, e(1e-3)); p.Err != nil || p.Warning == nil || p.Warning.Input != "t" {
		t.Fatalf("%v", p)
	}
	if z := ZAlphaU(FamilyPr, form, e(190), e(4.6e6), e(0.01), tt, e(1e6), PhaseVapor); z.Err != nil || z.Warning == nil || z.Warning.Input != "t" {
		t.Fatalf("%v", z)
	}
	if l := LnPhiAlphaU(FamilyPr, form, e(190), e(4.6e6), e(0.01), tt, e(1e6), PhaseVapor); l.Err != nil || l.LnPhi.Warning == nil {
		t.Fatalf("%v", l)
	}
}

func TestUncertainRestRefusesBadInputsAsThePlainCall(t *testing.T) {
	var bs *BadStdDevError
	r := WilsonKPropagate([]float64{190, 4e6, 0.1, 150, 1e5}, []float64{1, 1, 0, -1, 1}, nil)
	if !errors.As(r.Err, &bs) || bs.Input != "t" {
		t.Fatalf("%v", r.Err)
	}
	var ii *InvalidInputError
	if r := LnPhiShiftPropagate([]float64{1e-5, -300, 1e5}, []float64{0, 0, 0}, nil); !errors.As(r.Err, &ii) {
		t.Fatalf("%v", r.Err)
	}
	r = PressureAlphaPropagate(FamilyPr, AlphaForm[float64]{}, []float64{190, 4.6e6, 0.01, 250, 1e-9}, make([]float64, 5), nil)
	if !errors.As(r.Err, &ii) {
		t.Fatalf("%v", r.Err)
	}
	if a := AlphaDerivationsPropagate(AlphaForm[float64]{}, []float64{190, -1}, []float64{0, 0}, nil); !errors.As(a.Err, &ii) {
		t.Fatalf("%v", a.Err)
	}
	w := WilsonPressureU(Exact(190.0), Exact(4.6e6), Exact(0.01), Measured[float64]{150, 80})
	if w.Err != nil || w.Warning == nil || w.Warning.String() != "near_limit: t" {
		t.Fatalf("%v", w)
	}
}

func TestUncertainRestFloat32CalculatesInFloat64(t *testing.T) {
	x := []float32{190.564, 4.5992e6, 0.01142, 150, 1e5}
	u := []float32{0.5, 1e4, 0, 0.3, 100}
	p := WilsonKPropagate(x, u, nil)
	x64, u64 := make([]float64, 5), make([]float64, 5)
	for i := range x {
		x64[i], u64[i] = float64(x[i]), float64(u[i])
	}
	q := WilsonKPropagate(x64, u64, nil)
	plain, _ := WilsonK(compOf(x), x[3], x[4])
	if p.Err != nil || p.Gradient[3] != float32(q.Gradient[3]) || p.Value != plain {
		t.Fatalf("%v %v", p, q)
	}
}
