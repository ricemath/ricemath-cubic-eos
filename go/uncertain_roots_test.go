package cubiceos

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

// rootRow is one row of tests/data/uncertain_reference.tsv for a root or saturation function.
type rootRow struct {
	fn, output string
	family     Family
	which      int
	x, grad    []float64
	value      float64
}

func isRootFn(name string) bool {
	return strings.HasPrefix(name, "z_roots") || strings.HasPrefix(name, "z_phase") || strings.HasPrefix(name, "saturation_")
}

func rootRows(t *testing.T) []rootRow {
	t.Helper()
	raw := repoFile(t, "tests/data/uncertain_reference.tsv")
	var rows []rootRow
	for _, l := range strings.Split(strings.TrimSpace(string(raw)), "\n")[2:] {
		c := strings.Split(l, "\t")
		if !isRootFn(c[0]) {
			continue
		}
		fam := val(strconv.Atoi(c[1]))
		which := val(strconv.Atoi(c[3]))
		v := val(strconv.ParseFloat(c[6], 64))
		rows = append(rows, rootRow{c[0], c[5], Family(fam), which, floats(t, c[4]), floats(t, c[7]), v})
	}
	return rows
}

func compOfF(x []float64) *Component[float64] { return compOf(x) }

// replayRoot runs the Propagate form and the U form of a row and gives both values and the
// plain value.
func replayRoot(t *testing.T, r *rootRow) (res Result[float64], plain, uVal float64) {
	t.Helper()
	x, zero := r.x, make([]float64, len(r.x))
	m := measuredAll(x)
	switch r.fn {
	case "z_roots":
		p, u := ZRootsPropagate(r.family, x, zero, nil), ZRootsU(r.family, m[0], m[1])
		pl := val(ZRoots(r.family, x[0], x[1]))
		return p.Z[r.which], pl.Z[r.which], u.Z[r.which].Value
	case "z_phase":
		plain = val(ZPhase(r.family, x[0], x[1], Phase(r.which)))
		return ZPhasePropagate(r.family, x, zero, Phase(r.which), nil), plain, ZPhaseU(r.family, m[0], m[1], Phase(r.which)).Value
	case "saturation_pressure":
		plain = val(SaturationPressure(r.family, compOfF(x), x[3]))
		return SaturationPressurePropagate(r.family, x, zero, nil), plain, SaturationPressureU(r.family, m[0], m[1], m[2], m[3]).Value
	case "saturation_temperature":
		plain = val(SaturationTemperature(r.family, compOfF(x), x[3]))
		return SaturationTemperaturePropagate(r.family, x, zero, nil), plain, SaturationTemperatureU(r.family, m[0], m[1], m[2], m[3]).Value
	case "saturation_z":
		p, u := SaturationZPropagate(r.family, x, zero, nil), SaturationZU(r.family, m[0], m[1], m[2], m[3])
		pl := val(SaturationZ(r.family, compOfF(x), x[3]))
		if r.output == "z_v" {
			return p.ZV, pl[1], u.ZV.Value
		}
		return p.ZL, pl[0], u.ZL.Value
	}
	t.Fatalf("unknown function %s", r.fn)
	return
}

// checkRoot compares value and gradient with the row.
func checkRoot(t *testing.T, r *rootRow, res Result[float64]) {
	t.Helper()
	if !near(res.Value, r.value, 1e-8) || len(res.Gradient) != len(r.grad) {
		t.Fatalf("%s %v: value %v want %v", r.fn, r.x, res.Value, r.value)
	}
	rel, scale := 1e-9, 0.0
	if strings.HasPrefix(r.fn, "saturation") {
		rel = 1e-7
	}
	for _, w := range r.grad {
		scale = math.Max(scale, math.Abs(w))
	}
	for i, w := range r.grad {
		if g := res.Gradient[i]; !near(g, w, rel) && math.Abs(g-w) > 1e-9*scale*1e-3 {
			t.Fatalf("%s %v: gradient %d is %v want %v", r.fn, r.x, i, g, w)
		}
	}
}

// Given the mpmath rows, when each of the five functions runs with exact inputs, then the
// value has the bits of the plain call and value and gradient match the row.
func TestRootsSaturationReplayReference(t *testing.T) {
	seen := map[string]int{}
	for _, r := range rootRows(t) {
		res, plain, uVal := replayRoot(t, &r)
		if res.Err != nil {
			t.Fatalf("%s %v: %v", r.fn, r.x, res.Err)
		}
		if math.Float64bits(res.Value) != math.Float64bits(plain) || math.Float64bits(uVal) != math.Float64bits(plain) {
			t.Fatalf("%s %v: value is not the plain value", r.fn, r.x)
		}
		checkRoot(t, &r, res)
		seen[r.fn]++
	}
	for _, fn := range []string{"z_roots", "z_phase", "saturation_pressure", "saturation_temperature", "saturation_z"} {
		if seen[fn] == 0 {
			t.Errorf("no reference row replayed for %s", fn)
		}
	}
}

// Given exact inputs, when each form runs, then std_dev is 0 and the gradient is complete.
func TestRootsSaturationExactInputs(t *testing.T) {
	m := Exact[float64]
	r := ZRootsU(FamilyPr, m(0.3), m(0.03))
	if r.Err != nil || r.Count != 3 || r.Z[0].StdDev != 0 || r.Z[2].Err != nil {
		t.Fatalf("roots: %+v", r)
	}
	one := ZRootsU(FamilyPr, m(0), m(0.125))
	if one.Count != 1 || !errors.Is(one.Z[2].Err, ErrUnavailable) {
		t.Fatalf("unused slot: %+v", one)
	}
	if z := ZPhaseU(FamilyPr, m(0), m(0.125), PhaseStable); z.Err != nil || z.StdDev != 0 {
		t.Fatalf("phase: %+v", z)
	}
	if p := SaturationPressureU(FamilyPr, m(190.6), m(4.6e6), m(0.011), m(140)); p.Err != nil || p.StdDev != 0 {
		t.Fatalf("pressure: %+v", p)
	}
	if z := SaturationZU(FamilyPr, m(190.6), m(4.6e6), m(0.011), m(140)); z.Err != nil || z.ZL.StdDev != 0 || z.ZV.StdDev != 0 {
		t.Fatalf("z: %+v", z)
	}
	if s := SaturationTemperatureU(FamilyPr, m(190.6), m(4.6e6), m(0.011), m(1e5)); s.Err != nil || s.StdDev != 0 {
		t.Fatalf("temperature: %+v", s)
	}
	p := SaturationPressurePropagate(FamilyPr, []float64{190.6, 4.6e6, 0.011, 140}, []float64{0.1, 1e4, 0.001, 0.1}, nil)
	if p.Err != nil || len(p.Gradient) != 4 || p.Gradient[3] <= 0 || p.StdDev <= 0 {
		t.Fatalf("propagate: %+v", p)
	}
}

// Given linked inputs with a correlation matrix, when the forms run, then the std_dev is
// sqrt(g C g) of the gradient, and the matrix changes it.
func TestRootsSaturationLinkedInputs(t *testing.T) {
	x, u := []float64{190.6, 4.6e6, 0.011, 140}, []float64{0.1, 1e4, 0.001, 0.1}
	corr := [][]float64{{1, 0.3, 0, 0.5}, {0.3, 1, 0, 0}, {0, 0, 1, 0}, {0.5, 0, 0, 1}}
	want := func(g []float64) float64 {
		v := 0.0
		for i := range g {
			for j := range g {
				v += g[i] * g[j] * u[i] * u[j] * corr[i][j]
			}
		}
		return math.Sqrt(v)
	}
	r := SaturationPressurePropagate(FamilyPr, x, u, corr)
	if r.Err != nil || !near(r.StdDev, want(r.Gradient), 1e-12) {
		t.Fatalf("pressure %+v", r)
	}
	if free := SaturationPressurePropagate(FamilyPr, x, u, nil); near(free.StdDev, r.StdDev, 1e-6) {
		t.Fatal("the correlation did not change the std_dev")
	}
	z := SaturationZPropagate(FamilyPr, x, u, corr)
	if z.Err != nil || !near(z.ZV.StdDev, want(z.ZV.Gradient), 1e-12) || !near(z.ZL.StdDev, want(z.ZL.Gradient), 1e-12) {
		t.Fatalf("z %+v", z)
	}
	xt, ut := []float64{190.6, 4.6e6, 0.011, 1e5}, []float64{0.1, 1e4, 0.001, 100}
	st := SaturationTemperaturePropagate(FamilyPr, xt, ut, corr)
	u = ut
	if st.Err != nil || !near(st.StdDev, want(st.Gradient), 1e-12) {
		t.Fatalf("temperature %+v", st)
	}
	ab, uab := []float64{0.5, 0.05}, []float64{0.01, 0.001}
	rho := [][]float64{{1, 0.8}, {0.8, 1}}
	zp := ZPhasePropagate(FamilyPr, ab, uab, PhaseVapor, rho)
	g := zp.Gradient
	v := g[0]*g[0]*uab[0]*uab[0] + g[1]*g[1]*uab[1]*uab[1] + 2*0.8*g[0]*g[1]*uab[0]*uab[1]
	if zp.Err != nil || !near(zp.StdDev, math.Sqrt(v), 1e-12) {
		t.Fatalf("phase %+v", zp)
	}
	zr := ZRootsPropagate(FamilyPr, ab, uab, rho)
	if zr.Err != nil || zr.Z[0].Err != nil || zr.Z[0].StdDev <= 0 {
		t.Fatalf("roots %+v", zr)
	}
}

// Given a gradient, when the input moves, then the result moves as the slope says (finite
// differences of the plain function).
func TestRootsSaturationSlopesMatchPlainCalls(t *testing.T) {
	f := FamilyPr
	x := []float64{190.6, 4.6e6, 0.011, 140}
	u := []float64{0.1, 1e4, 0.001, 0.1}
	sp := SaturationPressurePropagate(f, x, u, nil)
	for i := range x {
		h := 1e-5 * math.Max(math.Abs(x[i]), 1e-3)
		hi, lo := append([]float64(nil), x...), append([]float64(nil), x...)
		hi[i] += h
		lo[i] -= h
		a := val(SaturationPressure(f, compOfF(hi), hi[3]))
		b := val(SaturationPressure(f, compOfF(lo), lo[3]))
		if !near(sp.Gradient[i], (a-b)/(2*h), 1e-5) {
			t.Fatalf("pressure slope %d: %v vs %v", i, sp.Gradient[i], (a-b)/(2*h))
		}
	}
	ab := []float64{0.5, 0.05}
	zp := ZPhasePropagate(f, ab, []float64{0.01, 0.001}, PhaseVapor, nil)
	for i := range ab {
		h := 1e-6
		hi, lo := append([]float64(nil), ab...), append([]float64(nil), ab...)
		hi[i] += h
		lo[i] -= h
		a := val(ZPhase(f, hi[0], hi[1], PhaseVapor))
		b := val(ZPhase(f, lo[0], lo[1], PhaseVapor))
		if !near(zp.Gradient[i], (a-b)/(2*h), 1e-6) {
			t.Fatalf("phase slope %d", i)
		}
	}
}

// Given a stable-root switch, a root-count fold and the PR78 switch within 2 std_dev, when the
// forms run, then each seam gives a corner with a warning or an unavailable output.
func TestRootsSaturationSeams(t *testing.T) {
	f := FamilyPr
	c := &Component[float64]{Tc: 190.6, Pc: 4.6e6, Omega: 0.011}
	pSat := val(SaturationPressure(f, c, 140))
	al := val(PureA(f, c, 140.0))
	b := val(PureB(f, c))
	rt := GasConstant * 140
	a, bb := al*pSat/(rt*rt), b*pSat/rt
	st := ZPhasePropagate(f, []float64{a, bb}, []float64{0, 1e-3 * bb}, PhaseStable, nil)
	if !errors.Is(st.Err, ErrUnavailable) || !math.IsNaN(st.Value) {
		t.Fatalf("stable switch: %+v", st)
	}
	// a fold: the root count changes within 2 std_dev
	lo, hi := 0.0, 0.3
	for i := 0; i < 80; i++ {
		mid := lo + (hi-lo)/2
		if r := val(ZRoots(f, mid, 0.03)); r.Count == 1 {
			lo = mid
		} else {
			hi = mid
		}
	}
	r := ZRootsU(f, Measured[float64]{hi * 1.001, hi * 1e-3}, Exact(0.03))
	for i := 0; i < r.Count; i++ {
		if r.Z[i].Err == nil && r.Z[i].Warning == nil {
			t.Fatalf("slot %d: no warning at a fold: %+v", i, r.Z[i])
		}
	}
	// PR78 switch at omega 0.491
	m := func(v, u float64) Measured[float64] { return Measured[float64]{v, u} }
	g := FamilyPr78
	ok := func(r Result[float64]) bool {
		return (r.Err == nil && r.Warning != nil) || errors.Is(r.Err, ErrUnavailable)
	}
	if p := SaturationPressureU(g, m(540, 0), m(2.7e6, 0), m(0.491, 0), m(378, 0)); p.Warning != nil || p.Err != nil {
		t.Fatalf("no seam expected: %+v", p)
	}
	if p := SaturationPressureU(g, m(540, 0), m(2.7e6, 0), m(0.491, 0.01), m(378, 0)); !ok(p) {
		t.Fatalf("pressure seam: %+v", p)
	}
	z := SaturationZU(g, m(540, 0), m(2.7e6, 0), m(0.491, 0.01), m(378, 0))
	if z.Err != nil || !ok(z.ZL) || !ok(z.ZV) {
		t.Fatalf("z seam: %+v", z)
	}
	if s := SaturationTemperatureU(g, m(540, 0), m(2.7e6, 0), m(0.491, 0.01), m(1e5, 0)); !ok(s) {
		t.Fatalf("temperature seam: %+v", s)
	}
}

// Given bad std_dev, bad matrices and bad plain inputs, when the forms run, then the errors
// are those of the Rust forms.
func TestRootsSaturationErrors(t *testing.T) {
	ab := []float64{0.5, 0.05}
	if r := ZRootsPropagate(FamilyPr, ab, []float64{math.NaN(), 0}, nil); !errors.Is(r.Err, ErrBadStdDev) {
		t.Fatal(r.Err)
	}
	if r := ZPhasePropagate(FamilyPr, ab, []float64{math.Inf(1), 0}, PhaseStable, nil); !errors.Is(r.Err, ErrBadStdDev) {
		t.Fatal(r.Err)
	}
	bad := [][]float64{{1, 2}, {2, 1}}
	if r := ZRootsPropagate(FamilyPr, ab, []float64{0.1, 0.1}, bad); !errors.Is(r.Err, ErrBadCorrelation) {
		t.Fatal(r.Err)
	}
	if r := ZPhasePropagate(FamilyPr, ab, []float64{0.1, 0.1}, PhaseLiquid, bad); !errors.Is(r.Err, ErrBadCorrelation) {
		t.Fatal(r.Err)
	}
	var in *InvalidInputError
	if r := ZPhaseU(FamilyPr, Exact(-1.0), Exact(0.1), PhaseLiquid); !errors.As(r.Err, &in) {
		t.Fatal(r.Err)
	}
	if r := SaturationZU(FamilyPr, Exact(190.6), Exact(4.6e6), Exact(0.011), Exact(200.0)); r.Err == nil {
		t.Fatal("t above tc must fail")
	}
	if r := SaturationPressurePropagate(FamilyPr, []float64{190.6, 4.6e6, 0.011, 140}, []float64{-1, 0, 0, 0}, nil); !errors.Is(r.Err, ErrBadStdDev) {
		t.Fatal(r.Err)
	}
}

// Given float32 inputs, when the forms run, then the value is the plain float32 result.
func TestRootsSaturationFloat32(t *testing.T) {
	m := func(v float32) Measured[float32] { return Measured[float32]{v, v * 1e-4} }
	r := SaturationPressureU(FamilyPr, m(190.6), m(4.6e6), m(0.011), m(140))
	plain := val(SaturationPressure(FamilyPr, &Component[float32]{Tc: 190.6, Pc: 4.6e6, Omega: 0.011}, 140))
	if r.Err != nil || r.Value != plain || r.StdDev <= 0 {
		t.Fatalf("%+v", r)
	}
}
