//go:build cgo

package cubiceoscgo

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"sync"
	"testing"

	c "github.com/ricemath/ricemath-cubic-eos-rust/go"
	"github.com/ricemath/ricemath-cubic-eos-rust/go/internal/fixture"
)

type api[T c.Float] struct {
	OmegaA               func(c.Family) T
	OmegaB               func(c.Family) T
	MFactor              func(c.Family, T) (T, error)
	Alpha                func(c.Family, T, T) (T, error)
	PureA                func(c.Family, *c.Component[T], T) (T, error)
	PureDaDt             func(c.Family, *c.Component[T], T) (T, error)
	PureB                func(c.Family, *c.Component[T]) (T, error)
	WilsonK              func(*c.Component[T], T, T) (T, error)
	WilsonLnK            func(*c.Component[T], T, T) (T, error)
	WilsonPressure       func(*c.Component[T], T) (T, error)
	NewMixture           func(c.Family, []c.Component[T], []T) (*c.Mixture[T], error)
	MixtureParams        func(*c.Mixture[T], []T, T, []T) (c.MixParams[T], error)
	ZRoots               func(c.Family, T, T) (c.Roots[T], error)
	ZPhase               func(c.Family, T, T, c.Phase) (T, error)
	RachfordRice         func([]T, []T) (T, error)
	PhaseCompositions    func([]T, []T, T, []T, []T) error
	LnPhi                func(*c.Mixture[T], []T, T, T, T, []T, []T) error
	ResidualEnthalpy     func(*c.Mixture[T], []T, T, T, T, []T) (T, error)
	ResidualEntropy      func(*c.Mixture[T], []T, T, T, T, []T) (T, error)
	ResidualGibbs        func(*c.Mixture[T], []T, T, T, T, []T) (T, error)
	Pressure             func(*c.Mixture[T], []T, T, T, []T) (T, error)
	TranslatedVolume     func([]T, []T, T) (T, error)
	LnPhiShift           func(T, T, T) (T, error)
	PtFlash              func(*c.Mixture[T], []T, T, T, []T, []T, []T) (c.Flash[T], error)
	TangentPlaneDistance func(*c.Mixture[T], []T, []T, T, T, []T) (T, error)
	StabilityTest        func(*c.Mixture[T], []T, T, T, []T, []T) (T, error)
}

func backends64() (api[float64], api[float64]) {
	return api[float64]{
		OmegaA: c.OmegaA[float64], OmegaB: c.OmegaB[float64], MFactor: c.MFactor[float64], Alpha: c.Alpha[float64],
		PureA: c.PureA[float64], PureDaDt: c.PureDaDt[float64], PureB: c.PureB[float64], WilsonK: c.WilsonK[float64],
		WilsonLnK: c.WilsonLnK[float64], WilsonPressure: c.WilsonPressure[float64], NewMixture: c.NewMixture[float64], MixtureParams: c.MixtureParams[float64],
		ZRoots: c.ZRoots[float64], ZPhase: c.ZPhase[float64], RachfordRice: c.RachfordRice[float64], PhaseCompositions: c.PhaseCompositions[float64],
		LnPhi: c.LnPhi[float64], ResidualEnthalpy: c.ResidualEnthalpy[float64], ResidualEntropy: c.ResidualEntropy[float64], ResidualGibbs: c.ResidualGibbs[float64],
		Pressure: c.Pressure[float64], TranslatedVolume: c.TranslatedVolume[float64], LnPhiShift: c.LnPhiShift[float64], PtFlash: c.PtFlash[float64],
		TangentPlaneDistance: c.TangentPlaneDistance[float64], StabilityTest: c.StabilityTest[float64],
	}, api[float64]{
		OmegaA: OmegaA, OmegaB: OmegaB, MFactor: MFactor, Alpha: Alpha,
		PureA: PureA, PureDaDt: PureDaDt, PureB: PureB, WilsonK: WilsonK,
		WilsonLnK: WilsonLnK, WilsonPressure: WilsonPressure, NewMixture: NewMixture, MixtureParams: MixtureParams,
		ZRoots: ZRoots, ZPhase: ZPhase, RachfordRice: RachfordRice, PhaseCompositions: PhaseCompositions,
		LnPhi: LnPhi, ResidualEnthalpy: ResidualEnthalpy, ResidualEntropy: ResidualEntropy, ResidualGibbs: ResidualGibbs,
		Pressure: Pressure, TranslatedVolume: TranslatedVolume, LnPhiShift: LnPhiShift, PtFlash: PtFlash,
		TangentPlaneDistance: TangentPlaneDistance, StabilityTest: StabilityTest,
	}
}

func backends32() (api[float32], api[float32]) {
	return api[float32]{
		OmegaA: c.OmegaA[float32], OmegaB: c.OmegaB[float32], MFactor: c.MFactor[float32], Alpha: c.Alpha[float32],
		PureA: c.PureA[float32], PureDaDt: c.PureDaDt[float32], PureB: c.PureB[float32], WilsonK: c.WilsonK[float32],
		WilsonLnK: c.WilsonLnK[float32], WilsonPressure: c.WilsonPressure[float32], NewMixture: c.NewMixture[float32], MixtureParams: c.MixtureParams[float32],
		ZRoots: c.ZRoots[float32], ZPhase: c.ZPhase[float32], RachfordRice: c.RachfordRice[float32], PhaseCompositions: c.PhaseCompositions[float32],
		LnPhi: c.LnPhi[float32], ResidualEnthalpy: c.ResidualEnthalpy[float32], ResidualEntropy: c.ResidualEntropy[float32], ResidualGibbs: c.ResidualGibbs[float32],
		Pressure: c.Pressure[float32], TranslatedVolume: c.TranslatedVolume[float32], LnPhiShift: c.LnPhiShift[float32], PtFlash: c.PtFlash[float32],
		TangentPlaneDistance: c.TangentPlaneDistance[float32], StabilityTest: c.StabilityTest[float32],
	}, api[float32]{
		OmegaA: OmegaAF32, OmegaB: OmegaBF32, MFactor: MFactorF32, Alpha: AlphaF32,
		PureA: PureAF32, PureDaDt: PureDaDtF32, PureB: PureBF32, WilsonK: WilsonKF32,
		WilsonLnK: WilsonLnKF32, WilsonPressure: WilsonPressureF32, NewMixture: NewMixtureF32, MixtureParams: MixtureParamsF32,
		ZRoots: ZRootsF32, ZPhase: ZPhaseF32, RachfordRice: RachfordRiceF32, PhaseCompositions: PhaseCompositionsF32,
		LnPhi: LnPhiF32, ResidualEnthalpy: ResidualEnthalpyF32, ResidualEntropy: ResidualEntropyF32, ResidualGibbs: ResidualGibbsF32,
		Pressure: PressureF32, TranslatedVolume: TranslatedVolumeF32, LnPhiShift: LnPhiShiftF32, PtFlash: PtFlashF32,
		TangentPlaneDistance: TangentPlaneDistanceF32, StabilityTest: StabilityTestF32,
	}
}

func must[V any](v V, err error) V {
	if err != nil {
		panic(err)
	}
	return v
}
func number(s string) float64      { return must(strconv.ParseFloat(s, 64)) }
func table(name string) [][]string { return must(fixture.Read("../../tests/fixtures/" + name)).Rows }

type caseData map[string][]float64

func cases() map[int]caseData {
	out := map[int]caseData{}
	for _, r := range table("cases.tsv") {
		id := int(number(r[0]))
		if out[id] == nil {
			out[id] = caseData{}
		}
		out[id][r[1]] = must(fixture.Floats(r[2], ","))
	}
	return out
}

func values[T c.Float](v []float64) []T {
	out := make([]T, len(v))
	for i, x := range v {
		out[i] = T(x)
	}
	return out
}

func mixture[T c.Float](a api[T], f c.Family, d caseData) (*c.Mixture[T], error) {
	comps := make([]c.Component[T], len(d["tc"]))
	for i := range comps {
		comps[i] = c.Component[T]{Tc: T(d["tc"][i]), Pc: T(d["pc"][i]), Omega: T(d["omega"][i])}
	}
	return a.NewMixture(f, comps, values[T](d["kij"]))
}

func evaluate[T c.Float](a api[T], name string, v []T, data map[int]caseData) (T, error) {
	f := c.Family(v[0])
	comp := &c.Component[T]{}
	switch name {
	case "omega_a":
		return a.OmegaA(f), nil
	case "omega_b":
		return a.OmegaB(f), nil
	case "m_factor":
		return a.MFactor(f, v[1])
	case "alpha":
		return a.Alpha(f, v[1], v[2])
	case "pure_a", "pure_da_dt", "pure_b":
		comp.Tc, comp.Pc, comp.Omega = v[1], v[2], v[3]
		if name == "pure_b" {
			return a.PureB(f, comp)
		}
		return map[string]func(c.Family, *c.Component[T], T) (T, error){"pure_a": a.PureA, "pure_da_dt": a.PureDaDt}[name](f, comp, v[4])
	case "wilson_k", "wilson_ln_k", "wilson_pressure":
		comp.Tc, comp.Pc, comp.Omega = v[0], v[1], v[2]
		if name == "wilson_pressure" {
			return a.WilsonPressure(comp, v[3])
		}
		return map[string]func(*c.Component[T], T, T) (T, error){"wilson_k": a.WilsonK, "wilson_ln_k": a.WilsonLnK}[name](comp, v[3], v[4])
	case "ln_phi_shift":
		return a.LnPhiShift(v[0], v[1], v[2])
	case "z_phase":
		return a.ZPhase(f, v[1], v[2], c.Phase(v[3]))
	case "z_roots":
		r, err := a.ZRoots(f, v[1], v[2])
		if v[3] == 0 {
			return T(r.Count), err
		}
		return r.Z[int(v[3])-1], err
	default:
		return evaluateSlices(a, name, v, data)
	}
}

func evaluateSlices[T c.Float](a api[T], name string, v []T, data map[int]caseData) (T, error) {
	switch name {
	case "rachford_rice", "phase_compositions", "translated_volume":
		d := data[int(v[0])]
		z, k := values[T](d["x"]), values[T](d["k"])
		if name == "rachford_rice" {
			return a.RachfordRice(z, k)
		}
		if name == "translated_volume" {
			return a.TranslatedVolume(z, values[T](d["c"]), v[1])
		}
		xy := make([]T, 2*len(z))
		err := a.PhaseCompositions(z, k, v[1], xy[:len(z)], xy[len(z):])
		return xy[int(v[2])], err
	default:
		return evaluateMixture(a, name, v, data)
	}
}

func evaluateMixture[T c.Float](a api[T], name string, v []T, data map[int]caseData) (T, error) {
	d := data[int(v[1])]
	mix, err := mixture(a, c.Family(v[0]), d)
	if err != nil {
		return 0, err
	}
	n := mix.Count()
	x, y, w := make([]T, n), make([]T, n), make([]T, 6*n)
	feed := values[T](d["x"])
	switch name {
	case "mixture_params":
		p, err := a.MixtureParams(mix, feed, v[2], w)
		return append([]T{p.A, p.B, p.DaDt}, w[2*n:3*n]...)[int(v[3])], err
	case "ln_phi":
		err := a.LnPhi(mix, feed, v[2], v[3], v[4], w, x)
		return x[int(v[5])], err
	case "pressure":
		return a.Pressure(mix, feed, v[2], v[3], w)
	case "residual_enthalpy":
		return a.ResidualEnthalpy(mix, feed, v[2], v[3], v[4], w)
	case "residual_entropy":
		return a.ResidualEntropy(mix, feed, v[2], v[3], v[4], w)
	case "residual_gibbs":
		return a.ResidualGibbs(mix, feed, v[2], v[3], v[4], w)
	case "pt_flash":
		r, err := a.PtFlash(mix, feed, v[2], v[3], w, x, y)
		all := append([]T{r.V, T(r.Phase), r.ZLiquid, r.ZVapor}, x...)
		all = append(all, y...)
		return all[int(v[4])], err
	default:
		panic("missing fixture function: " + name)
	}
}

func errorKind(err error) string {
	var bad *c.InvalidInputError
	switch {
	case err == nil:
		return "-"
	case errors.As(err, &bad):
		return "InvalidInput:" + bad.Name
	case errors.Is(err, c.ErrNoValue):
		return "NoValue"
	case errors.Is(err, c.ErrNoConvergence):
		return "NoConvergence"
	default:
		return err.Error()
	}
}

// Given every fixture row, when both backends run, then oracle bounds and error kinds agree.
func TestAgreement(t *testing.T) {
	a, b := backends64()
	agreement(t, a, b, "values.tsv", 0x1p-52)
	x, y := backends32()
	agreement(t, x, y, "values_f32.tsv", 0x1p-23)
}

func agreement[T c.Float](t *testing.T, a, b api[T], file string, eps float64) {
	t.Helper()
	data := cases()
	equal, good := 0, 0
	for i, row := range table(file) {
		args := make([]T, 0, 7)
		for _, s := range row[1:8] {
			if s != "-" {
				args = append(args, T(number(s)))
			}
		}
		x, ex := evaluate(a, row[0], args, data)
		y, ey := evaluate(b, row[0], args, data)
		if errorKind(ex) != row[8] || errorKind(ey) != row[8] {
			t.Fatalf("%s row %d %s: Go %v C %v want %s", file, i, row[0], ex, ey, row[8])
		}
		if ex != nil {
			continue
		}
		good++
		oracle, bound := number(row[9]), number(row[11])*eps*number(row[10])
		if !(math.Abs(float64(x)-oracle) <= bound && math.Abs(float64(y)-oracle) <= bound && math.Abs(float64(x)-float64(y)) <= 2*bound) {
			t.Fatalf("%s row %d %s: Go %.17g C %.17g oracle %.17g bound %g", file, i, row[0], x, y, oracle, bound)
		}
		if math.Float64bits(float64(x)) == math.Float64bits(float64(y)) {
			equal++
		}
	}
	t.Logf("%s: equal bits %d / %d value rows", file, equal, good)
}

// Given eight independent callers, when valid and invalid calls overlap, then each owns its result and error.
func TestConcurrentDetails(t *testing.T) {
	var wg sync.WaitGroup
	for id := range 8 {
		wg.Add(1)
		go func() {
			defer wg.Done()
			for j := range 30 {
				w := float64(id) / 10
				if (id+j)%2 == 0 {
					w = math.NaN()
				}
				want, ew := c.MFactor(c.FamilyPr, w)
				got, eg := MFactor(c.FamilyPr, w)
				if errorKind(ew) != errorKind(eg) || (ew == nil && math.Abs(got-want) > 32*0x1p-52*math.Abs(want)) {
					t.Errorf("caller %d: %g %v; want %g %v", id, got, eg, want, ew)
				}
				_, ep := PureA(c.FamilyPr, &c.Component[float64]{Tc: -float64(id + 1), Pc: 1, Omega: 0}, -1)
				var bad *c.InvalidInputError
				if !errors.As(ep, &bad) || bad.Name != "tc" {
					t.Errorf("caller %d: %v", id, ep)
				}
			}
		}()
	}
	wg.Wait()
}

func benchmark(b *testing.B, name string, a api[float64]) {
	data := cases()
	var args []float64
	for _, row := range table("values.tsv") {
		if row[0] == name && row[8] == "-" {
			for _, s := range row[1:8] {
				if s != "-" {
					args = append(args, number(s))
				}
			}
			break
		}
	}
	if len(args) == 0 {
		b.Fatal("no good row")
	}
	b.ResetTimer()
	for range b.N {
		if _, err := evaluate(a, name, args, data); err != nil {
			b.Fatal(err)
		}
	}
}
func BenchmarkOmegaAGo(b *testing.B)   { a, _ := backends64(); benchmark(b, "omega_a", a) }
func BenchmarkOmegaACgo(b *testing.B)  { _, a := backends64(); benchmark(b, "omega_a", a) }
func BenchmarkPtFlashGo(b *testing.B)  { a, _ := backends64(); benchmark(b, "pt_flash", a) }
func BenchmarkPtFlashCgo(b *testing.B) { _, a := backends64(); benchmark(b, "pt_flash", a) }

// Given the non-fixture C operations, when both backends run, then reduction, stability and named errors agree.
func TestOtherOperations(t *testing.T) {
	a, b := backends64()
	otherOperations(t, a, b, Reduced, 0x1p-52)
	x, y := backends32()
	otherOperations(t, x, y, ReducedF32, 0x1p-23)
}

func otherOperations[T c.Float](t *testing.T, a, b api[T], reduce func(c.MixParams[T], T, T) (c.Reduced[T], error), eps float64) {
	t.Helper()
	data := cases()
	m := must(mixture(b, c.FamilyPr, data[2]))
	feed := values[T](data[2]["x"])
	n := m.Count()
	p := must(b.MixtureParams(m, feed, 300, make([]T, 3*n)))
	r := must(reduce(p, 300, 1e6))
	want := p.Reduced(300, 1e6)
	if math.Abs(float64(r.A-want.A)) > 16*eps*math.Abs(float64(want.A)) || math.Abs(float64(r.B-want.B)) > 16*eps*math.Abs(float64(want.B)) {
		t.Fatal(r, want)
	}
	for _, api := range []api[T]{a, b} {
		w, out := make([]T, 6*n), make([]T, n)
		distance, err := api.TangentPlaneDistance(m, feed, feed, 300, 1e6, w)
		if err != nil || math.Abs(float64(distance)) > 128*eps {
			t.Fatal(distance, err)
		}
		distance, err = api.StabilityTest(m, feed, 300, 1e6, w, out)
		if err != nil || math.IsNaN(float64(distance)) {
			t.Fatal(distance, err)
		}
		_, err = api.TangentPlaneDistance(m, feed, feed, 300, 1e6, nil)
		if errorKind(err) != "InvalidInput:work" {
			t.Fatal(err)
		}
		_, err = api.StabilityTest(m, feed, 300, 1e6, nil, out)
		if errorKind(err) != "InvalidInput:work" {
			t.Fatal(err)
		}
	}
	_, err := reduce(p, 0, 1e6)
	if errorKind(err) != "InvalidInput:t" {
		t.Fatal(err)
	}
	_, err = PureA(c.FamilyPr, nil, 300)
	if err == nil || !strings.Contains(err.Error(), "null_pointer") {
		t.Fatal(err)
	}
}
