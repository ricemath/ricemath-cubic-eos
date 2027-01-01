package cubiceos

import (
	"errors"
	"math"
	"testing"
)

var gePairs = [2][2][3]float64{
	{{190.564, 4.5992e6, 0.01142}, {425.125, 3.796e6, 0.201}},
	{{304.13, 7.3773e6, 0.22394}, {369.83, 4.248e6, 0.1523}},
}

var (
	geKa = []float64{0, 0.03, 0.01, 0}
	geKb = []float64{0, 1e-4, -5e-5, 0}
	geKc = []float64{0, 2, -1, 0}
)

const geMargules = 0.3

func geInputs[T Float](pair int, _ Family) ([]Component[T], *KijModel[T]) {
	comps := make([]Component[T], 2)
	for i, c := range gePairs[pair] {
		comps[i] = Component[T]{T(c[0]), T(c[1]), T(c[2])}
	}
	conv := func(s []float64) []T {
		out := make([]T, len(s))
		for i, v := range s {
			out[i] = T(v)
		}
		return out
	}
	k, err := NewKijModel(2, conv(geKa), conv(geKb), conv(geKc))
	if err != nil {
		panic(err)
	}
	return comps, k
}

func geClose[T Float](y T, o float64) bool {
	rel, abs := 1e-9, 1e-12
	if is32[T]() {
		rel, abs = 1e-3, 1e-5
	}
	return math.Abs(float64(y)-o) <= rel*math.Abs(o)+abs
}

func replayGeParams[T Float](t *testing.T) {
	t.Helper()
	codes := map[string]GeMethod{"vdw_asym_params": GeVdwAsym, "huron_vidal_params": GeHuronVidal, "wong_sandler_params": GeWongSandler}
	count := 0
	for _, row := range dataTable(t, "mixing_ge.tsv").Rows {
		method, ok := codes[row[0]]
		if !ok {
			continue
		}
		comps, k := geInputs[T](int(number(row[2])), family(number(row[1])))
		x1, temp := number(row[5]), T(number(row[3]))
		x := []T{T(x1), T(1 - x1)}
		ge := T(8.31446261815324 * number(row[3]) * geMargules * x1 * (1 - x1))
		lng := []T{T(geMargules * (1 - x1) * (1 - x1)), T(geMargules * x1 * x1)}
		got, err := GeParams(method, family(number(row[1])), comps, k, x, temp, ge, lng)
		require(t, err == nil && geClose(got.A, number(row[7])) && geClose(got.B, number(row[8])), row, got, err)
		count++
	}
	require(t, count == 144, count)
}

func TestGeParamsReplayF64(t *testing.T) { replayGeParams[float64](t) }
func TestGeParamsReplayF32(t *testing.T) { replayGeParams[float32](t) }

func TestGeParamsInvalidInput(t *testing.T) {
	comps, k := geInputs[float64](0, FamilyPr)
	var bad *InvalidInputError
	_, err := GeParams(GeHuronVidal, FamilyPr, comps, k, []float64{0.5, 0.5}, 300, 10, []float64{0.1})
	require(t, errors.As(err, &bad) && bad.Name == "ln_gamma", err)
	_, err = GeParams(GeVdwAsym, FamilyPr, comps, k, []float64{0.5, 0.5}, -1, 0, nil)
	require(t, errors.As(err, &bad) && bad.Name == "t", err)
	_, err = GeParams(GeMethod(7), FamilyPr, comps, k, []float64{0.5, 0.5}, 300, 0, nil)
	require(t, errors.As(err, &bad) && bad.Name == "method", err)
}

func TestKijValue(t *testing.T) {
	// Matches the examples of the Rust model: 0.1 + 1e-4 * 300 = 0.13, and an asymmetric pair.
	v, err := KijValue(2, []float64{0, 0.1, 0.1, 0}, []float64{0, 1e-4, 1e-4, 0}, nil, 0, 1, 300)
	require(t, err == nil && math.Abs(v-0.13) < 1e-15, v, err)
	v, err = KijValue(2, []float64{0, 0.02, -0.01, 0}, nil, nil, 1, 0, 300)
	require(t, err == nil && v == -0.01, v, err)
	v, err = KijValue(2, nil, nil, []float64{0, 6, 6, 0}, 0, 1, 300)
	require(t, err == nil && math.Abs(v-0.02) < 1e-15, v, err)
	var bad *InvalidInputError
	_, err = KijValue[float64](2, nil, nil, nil, 2, 0, 300)
	require(t, errors.As(err, &bad) && bad.Name == "i", err)
	_, err = KijValue(2, []float64{0.1, 0, 0, 0}, nil, nil, 0, 1, 300)
	require(t, errors.As(err, &bad) && bad.Name == "kij_a", err)
}

// Given generated mixing-rule rows, when GeLnPhi runs, then all three outputs match.
func replayGeLnPhi[T Float](t *testing.T) {
	t.Helper()
	count := 0
	for _, row := range dataTable(t, "mixing_ge.tsv").Rows {
		if row[0] != "ln_phi_ge" {
			continue
		}
		f := family(number(row[1]))
		comps, k := geInputs[T](int(number(row[2])), f)
		x1, temp, p := number(row[5]), T(number(row[3])), T(number(row[4]))
		method := map[string]GeMethod{"vdw": GeVdwAsym, "hv": GeHuronVidal, "ws": GeWongSandler}[row[6]]
		ge := T(GasConstant * number(row[3]) * geMargules * x1 * (1 - x1))
		lng := []T{T(geMargules * (1 - x1) * (1 - x1)), T(geMargules * x1 * x1)}
		out := make([]T, 2)
		z, err := GeLnPhi(method, f, comps, k, []T{T(x1), T(1 - x1)}, temp, p, PhaseVapor, ge, lng, out)
		require(t, err == nil && geClose(out[0], number(row[7])) && geClose(out[1], number(row[8])) && geClose(z, number(row[9])), row, out, z, err)
		count++
	}
	require(t, count == 144, count)
}

func TestGeLnPhiReplayF64(t *testing.T) { replayGeLnPhi[float64](t) }
func TestGeLnPhiReplayF32(t *testing.T) { replayGeLnPhi[float32](t) }

// Given invalid state or output arguments, when called, then errors name the input.
func TestGeLnPhiInvalidInput(t *testing.T) {
	comps, k := geInputs[float64](0, FamilyPr)
	for _, tc := range []struct {
		p    float64
		out  []float64
		name string
	}{
		{-1, make([]float64, 2), "p"},
		{math.NaN(), make([]float64, 2), "p"},
		{1e6, make([]float64, 1), "out"},
	} {
		_, err := GeLnPhi(GeVdwAsym, FamilyPr, comps, k, []float64{0.5, 0.5}, 300, tc.p, PhaseVapor, 0, nil, tc.out)
		var bad *InvalidInputError
		require(t, errors.As(err, &bad) && bad.Name == tc.name, err)
	}
	_, err := GeLnPhi(GeVdwAsym, FamilyPr, comps, k, []float64{-1, 2}, 300, 1e6, PhaseVapor, 0, nil, make([]float64, 2))
	require(t, err != nil, err)
}
