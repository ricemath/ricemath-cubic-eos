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

func TestMixtureKijRules(t *testing.T) {
	comps := []Component[float64]{{190.6, 4.6e6, .011}, {425.1, 3.8e6, .2}}
	for _, k := range [][]float64{{0, .1, .2, 0}, {.1, 0, 0, 0}, {0, 1, 1, 0}, {0, math.NaN(), math.NaN(), 0}, {0, .1, .1}} {
		_, err := NewMixture(FamilyPr, comps, k)
		require(t, errorMatches("InvalidInput:kij", err), k, err)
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

func TestMixtureCasesReplay(t *testing.T) {
	rows := table("fixtures/cases.tsv").Rows
	for _, row := range rows {
		c := caseOf(number(row[0]))
		require(t, c[row[1]] != nil || row[2] == "-", row)
	}
	t.Logf("cases.tsv: %d rows", len(rows))
	require(t, len(rows) == 89, len(rows))
}
