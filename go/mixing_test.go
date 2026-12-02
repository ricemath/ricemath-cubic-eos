package cubiceos

import (
	"math"
	"testing"
)

func caseSlice[T Float](c fixtureCase, key string) []T {
	out := make([]T, len(c[key]))
	for i, v := range c[key] {
		out[i] = T(v)
	}
	return out
}

func caseMixture[T Float](f Family, c fixtureCase) (*Mixture[T], error) {
	comps := make([]Component[T], len(c["tc"]))
	for i := range comps {
		comps[i] = Component[T]{T(c["tc"][i]), T(c["pc"][i]), T(c["omega"][i])}
	}
	return NewMixture(f, comps, caseSlice[T](c, "kij"))
}

func mixtureReplay[T Float](a []T) (T, error) {
	c := caseOf(float64(a[1]))
	mix, err := caseMixture[T](family(float64(a[0])), c)
	if err != nil {
		return 0, err
	}
	w := make([]T, 3*mix.Count())
	p, err := MixtureParams(mix, caseSlice[T](c, "x"), a[2], w)
	if err != nil {
		return 0, err
	}
	code := index(float64(a[3]))
	if code < 3 {
		return []T{p.A, p.B, p.DaDt}[code], nil
	}
	return w[2*mix.Count()+code-3], nil
}
func TestMixtureReplayF64(t *testing.T) { replayMix[float64](t) }
func TestMixtureReplayF32(t *testing.T) { replayMix[float32](t) }
func replayMix[T Float](t *testing.T) {
	t.Helper()
	r := replay(t, "mixture_params", mixtureReplay[T])
	t.Logf("mixture_params: %+v", r)
	require(t, [3]int{r.Rows, r.ErrorRows, r.XRows} == [3]int{515, 11, 504}, r)
}
func TestMixtureD2aDt2ReplayF64(t *testing.T) { replayD2[float64](t) }
func TestMixtureD2aDt2ReplayF32(t *testing.T) { replayD2[float32](t) }
func replayD2[T Float](t *testing.T) {
	t.Helper()
	name := choose(is32[T](), "mixing_d2a_f32.tsv", "mixing_d2a.tsv")
	values, errors := 0, 0
	for _, row := range table("data/" + name).Rows {
		mix, err := caseMixture[T](family(number(row[1])), caseOf(number(row[2])))
		var got T
		if err == nil {
			got, err = MixtureD2aDt2(mix, caseSlice[T](caseOf(number(row[2])), "x"), T(number(row[3])), make([]T, 3*mix.Count()))
		}
		if row[4][0] == 'I' {
			errors++
			require(t, errorMatches(row[4], err), row, err)
			continue
		}
		values++
		require(t, err == nil && math.Abs(float64(got)-number(row[4])) <= number(row[6])*float64(epsilon[T]())*number(row[5]), row, got, err)
	}
	t.Logf("%s: values=%d errors=%d", name, values, errors)
	require(t, values == 160 && errors == 5, values, errors)
}
func nearMix(a, b, k float64) bool { return abs(a-b) <= k*epsilon[float64]()*abs(b) }
func TestMixtureCompositionScaleAndSum(t *testing.T) {
	c := caseOf(4)
	mix := must(caseMixture[float64](FamilyPr, c))
	x, w := caseSlice[float64](c, "x"), make([]float64, 3*mix.Count())
	p := must(MixtureParams(mix, x, 250, w))
	var total, sum float64
	for _, v := range x {
		total += v
	}
	for i, v := range x {
		sum += v / total * w[2*mix.Count()+i]
		x[i] *= 4
	}
	q := must(MixtureParams(mix, x, 250, w))
	require(t, nearMix(p.A, q.A, 4) && nearMix(p.B, q.B, 4) && nearMix(sum, p.A, 8), p, q, sum)
}

func TestMixtureKijAndOrder(t *testing.T) {
	c := caseOf(8)
	mix := must(caseMixture[float64](FamilySrk, c))
	zero := must(NewMixture(FamilySrk, mix.Components(), nil))
	w := make([]float64, 6)
	p := must(MixtureParams(mix, []float64{.3, .7}, 300, w))
	q := must(MixtureParams(zero, []float64{.3, .7}, 300, w))
	rev := must(NewMixture(FamilySrk, []Component[float64]{mix.Components()[1], mix.Components()[0]}, caseSlice[float64](c, "kij")))
	r := must(MixtureParams(rev, []float64{.7, .3}, 300, w))
	require(t, p.A < q.A && nearMix(p.A, r.A, 8) && nearMix(p.B, r.B, 8) && nearMix(p.DaDt, r.DaDt, 8), p, q, r)
}

func TestMixtureKijRules(t *testing.T) {
	comps := []Component[float64]{{190.6, 4.6e6, .011}, {425.1, 3.8e6, .2}}
	for _, k := range [][]float64{{0, .1, .2, 0}, {.1, 0, 0, 0}, {0, 1, 1, 0}, {0, math.NaN(), math.NaN(), 0}, {0, .1, .1}} {
		_, err := NewMixture(FamilyPr, comps, k)
		require(t, errorMatches("InvalidInput:kij", err), k, err)
	}
	_, err := NewMixture[float64](FamilyPr, nil, nil)
	require(t, errorMatches("InvalidInput:comps", err), err)
	mix := must(NewMixture(FamilyPr, comps, nil))
	require(t, mix.Kij(1, 0) == 0 && mix.Count() == 2 && len(mix.Components()) == 2 && mix.Family() == FamilyPr, "accessors")
	good := must(NewMixture(FamilyPr, comps, []float64{0, .1, .1, 0}))
	require(t, good.Kij(0, 1) == .1 && good.Kij(4, 0) == 0, "kij lookup")
	for i, name := range []string{"tc", "pc", "omega"} {
		bad := []Component[float64]{{0, 0, 4}, {300, 0, 4}, {300, 1e6, 4}}[i]
		_, err := NewMixture(FamilyPr, []Component[float64]{bad}, []float64{1})
		require(t, errorMatches("InvalidInput:"+name, err), name, err)
	}
}

func TestMixturePureLimitsAndMixParamsReduced(t *testing.T) {
	c := Component[float64]{425.1, 3.8e6, .2}
	for _, comps := range [][]Component[float64]{{c}, {c, c}} {
		mix := must(NewMixture(FamilyPr78, comps, nil))
		x := choose(len(comps) == 1, []float64{2}, []float64{.3, .7})
		p := must(MixtureParams(mix, x, 300, make([]float64, 3*mix.Count())))
		require(t, nearMix(p.A, must(PureA(FamilyPr78, &c, 300)), 8) && nearMix(p.DaDt, must(PureDaDt(FamilyPr78, &c, 300)), 8) && p.B == must(PureB(FamilyPr78, &c)), p)
		r := p.Reduced(300, 1e5)
		rt := GasConstant * 300
		require(t, r.A == p.A*1e5/(rt*rt) && r.B == p.B*1e5/rt, r)
	}
}

func TestMixtureParamsInputChecks(t *testing.T) {
	mix := must(NewMixture(FamilySrk, []Component[float64]{{190.6, 4.6e6, .011}, {425.1, 3.8e6, .2}}, nil))
	for _, a := range []struct {
		x    []float64
		temp float64
		work int
		name string
	}{
		{nil, math.NaN(), 0, "x"},
		{[]float64{.5}, 300, 6, "x"},
		{[]float64{.5, -.5}, 300, 6, "x"},
		{[]float64{0, 0}, 300, 6, "x"},
		{[]float64{math.Inf(1), 1}, 300, 6, "x"},
		{[]float64{math.NaN(), 1}, 300, 6, "x"},
		{[]float64{math.MaxFloat64, math.MaxFloat64}, 300, 6, "x"},
		{[]float64{.5, .5}, math.NaN(), 0, "t"},
		{[]float64{.5, .5}, 0, 6, "t"},
		{[]float64{.5, .5}, 1e6, 6, "t"},
		{[]float64{.5, .5}, 300, 5, "work"},
		{[]float64{.5, .5}, 1e6, 0, "work"},
	} {
		_, err := MixtureParams(mix, a.x, a.temp, make([]float64, a.work))
		require(t, errorMatches("InvalidInput:"+a.name, err), a, err)
		_, err = MixtureD2aDt2(mix, a.x, a.temp, make([]float64, a.work))
		require(t, errorMatches("InvalidInput:"+a.name, err), a, err)
	}
}

func TestMixtureD2aDt2CentralDifferenceAndProperties(t *testing.T) {
	comps := []Component[float64]{{190.564, 4.5992e6, .01142}, {369.89, 4.2512e6, .1521}}
	mix := must(NewMixture(FamilyPr, comps, nil))
	w, x := make([]float64, 6), []float64{.4, .6}
	d := must(MixtureD2aDt2(mix, x, 300, w))
	before := must(MixtureParams(mix, x, 299.99, w)).DaDt
	after := must(MixtureParams(mix, x, 300.01, w)).DaDt
	scaled := must(MixtureD2aDt2(mix, []float64{1.6, 2.4}, 300, w))
	require(t, isFinite(d) && abs(d-(after-before)/.02) < 1e-9 && abs(d-scaled) < 1e-12, d)
	vdw := must(NewMixture(FamilyVanDerWaals, comps, nil))
	require(t, must(MixtureD2aDt2(vdw, x, 300, w)) == 0, "vdw")
}

func TestMixtureCasesReplay(t *testing.T) {
	rows := table("fixtures/cases.tsv").Rows
	require(t, len(rows) == 89, len(rows))
	seen := make(map[string]bool)
	for _, row := range rows {
		c := caseOf(number(row[0]))
		require(t, c[row[1]] != nil || row[2] == "-", row)
		if seen[row[0]] || len(c["tc"]) == 0 {
			continue
		}
		seen[row[0]] = true
		mix, err := caseMixture[float64](FamilyPr, c)
		if name := map[string]string{"30": "kij", "33": "pc", "34": "kij"}[row[0]]; name != "" {
			require(t, errorMatches("InvalidInput:"+name, err), row, err)
			continue
		}
		require(t, err == nil, row, err)
		_, err = MixtureParams(mix, c["x"], 300, make([]float64, 3*mix.Count()))
		if row[0] == "31" || row[0] == "32" {
			require(t, errorMatches("InvalidInput:x", err), row, err)
		} else {
			require(t, err == nil, row, err)
		}
	}
	t.Logf("cases.tsv: %d rows, %d component cases", len(rows), len(seen))
}

func TestMixtureNonfiniteResultsAndWorkTail(t *testing.T) {
	mix := must(NewMixture(FamilyPr, []Component[float64]{{math.MaxFloat64, 1, .1}}, nil))
	_, err := MixtureParams(mix, []float64{1}, 300, make([]float64, 3))
	require(t, errorMatches("NoValue", err), err)
	_, err = MixtureD2aDt2(mix, []float64{1}, 300, make([]float64, 3))
	require(t, errorMatches("NoValue", err), err)
	normal := must(caseMixture[float64](FamilyPr, caseOf(1)))
	w := []float64{0, 0, 0, 7}
	_, err = MixtureParams(normal, []float64{1}, 300, w)
	require(t, err == nil && w[3] == 7, w, err)
	_, err = MixtureD2aDt2(normal, []float64{1}, 300, w)
	require(t, err == nil && w[3] == 7, w, err)
}
