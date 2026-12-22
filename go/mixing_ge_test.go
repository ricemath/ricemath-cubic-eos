package cubiceos

import (
	"math"
	"testing"
)

// Recalled test inputs, shared with tests/mixing_ge.rs; these are caller data, not property tables.
var geTestPairs = [2][2]Component[float64]{
	{{190.564, 4.5992e6, .01142}, {425.125, 3.796e6, .201}},
	{{304.13, 7.3773e6, .22394}, {369.83, 4.248e6, .1523}},
}

// Given generated mixing rows, when each rule and fugacity runs, then it meets the Rust bounds.
func replayMixingGe[T Float](t *testing.T, rel, absTol float64) {
	t.Helper()
	rows := dataTable(t, "mixing_ge.tsv").Rows
	if len(rows) != 288 {
		t.Fatal("missing mixing rows")
	}
	for _, r := range rows {
		pair := int(expansionNumber[float64](t, r[2]))
		cs := make([]Component[T], 2)
		for i, c := range geTestPairs[pair] {
			cs[i] = Component[T]{T(c.Tc), T(c.Pc), T(c.Omega)}
		}
		k, err := NewKijModel(2, []T{0, .03, .01, 0}, []T{0, 1e-4, -5e-5, 0}, []T{0, 2, -1, 0})
		if err != nil {
			t.Fatal(err)
		}
		f := Family(int(expansionNumber[float64](t, r[1])))
		m, err := NewMixtureGe(f, cs, k)
		if err != nil {
			t.Fatal(err)
		}
		temp, p := expansionNumber[T](t, r[3]), expansionNumber[T](t, r[4])
		xf := expansionNumber[float64](t, r[5])
		x := []T{T(xf), T(1 - xf)}
		x1, x2 := float64(x[0]), float64(x[1])
		ge := T(GasConstant * float64(temp) * .3 * x1 * x2)
		lg := []T{T(.3 * x2 * x2), T(.3 * x1 * x1)}
		w := make([]T, 2*GeWork)
		par, err := callGeRule(r[6], m, x, temp, ge, lg, w)
		if err != nil {
			t.Fatal(err)
		}
		want := []float64{expansionNumber[float64](t, r[7]), expansionNumber[float64](t, r[8]), expansionNumber[float64](t, r[9])}
		got := []T{par.A, par.B, 0}
		if r[0] == "ln_phi_ge" {
			got = make([]T, 2)
			err = LnPhiGe(m, par, temp, p, T(want[2]), w, got)
		} else {
			red := par.Reduced(temp, p)
			got[2], err = ZPhase(f, red.A, red.B, PhaseVapor)
		}
		if err != nil {
			t.Fatal(err)
		}
		for i, v := range got {
			if math.IsNaN(float64(v)) || math.Abs(float64(v)-want[i]) > rel*math.Abs(want[i])+absTol {
				t.Fatalf("%v: output %d got %v want %v", r, i, v, want[i])
			}
		}
	}
}

func TestMixingGeReferenceF64(t *testing.T) { replayMixingGe[float64](t, 1e-9, 1e-12) }
func TestMixingGeReferenceF32(t *testing.T) { replayMixingGe[float32](t, 1e-3, 1e-5) }

// Given malformed models or rule inputs, when called, then each entry point reports an error.
func TestMixingGeInvalid(t *testing.T) {
	_, a := NewKijModel[float64](0, nil, nil, nil)
	_, b := NewKijModel(2, []float64{0}, nil, nil)
	_, c := NewKijModel(1, []float64{1}, nil, nil)
	_, d := NewKijModel(1, []float64{math.NaN()}, nil, nil)
	k, err := NewKijModel[float64](2, nil, nil, nil)
	if err != nil {
		t.Fatal(err)
	}
	_, e := NewMixtureGe(FamilyPr, []Component[float64]{}, k)
	m, err := NewMixtureGe(FamilyPr, geTestPairs[0][:], k)
	if err != nil {
		t.Fatal(err)
	}
	x, w := []float64{.4, .6}, make([]float64, 2*GeWork)
	_, f := VdwAsymParams(m, x, 0, w)
	_, g := HuronVidalParams(m, x, 300, math.NaN(), x, w)
	_, h := WongSandlerParams(m, x, 300, 0, nil, w)
	i := LnPhiGe(m, GeParams[float64]{1, 1e-4}, 300, 1e5, 0, w, x)
	for _, err := range []error{a, b, c, d, e, f, g, h, i} {
		if err == nil {
			t.Fatal("invalid input accepted")
		}
	}
}

func callGeRule[T Float](rule string, m *MixtureGe[T], x []T, t, ge T, lg, w []T) (GeParams[T], error) {
	switch rule {
	case "vdw":
		return VdwAsymParams(m, x, t, w)
	case "hv":
		return HuronVidalParams(m, x, t, ge, lg, w)
	case "ws":
		return WongSandlerParams(m, x, t, ge, lg, w)
	default:
		panic("unknown mixing rule")
	}
}
