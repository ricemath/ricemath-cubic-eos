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

func fixtureMixRR[T Float](name string, a []T) (T, error) {
	if name == "mixture_params" {
		c := caseOf(float64(a[1]))
		mix, err := caseMixture[T](family(float64(a[0])), c)
		if err != nil {
			return 0, err
		}
		w := make([]T, 3*mix.Count())
		p, err := MixtureParams(mix, caseSlice[T](c, "x"), a[2], w)
		return append([]T{p.A, p.B, p.DaDt}, w[2*mix.Count():]...)[index(float64(a[3]))], err
	}
	c := caseOf(float64(a[0]))
	z, k := caseSlice[T](c, "x"), caseSlice[T](c, "k")
	if name == "rachford_rice" {
		return RachfordRice(z, k)
	}
	xy := make([]T, 2*len(z))
	err := PhaseCompositions(z, k, a[1], xy[:len(z)], xy[len(z):])
	return xy[index(float64(a[2]))], err
}
func TestMixtureRachfordRiceReplayF64(t *testing.T) { replayMixRR[float64](t) }
func TestMixtureRachfordRiceReplayF32(t *testing.T) { replayMixRR[float32](t) }
func replayMixRR[T Float](t *testing.T) {
	t.Helper()
	for i, name := range []string{"mixture_params", "rachford_rice", "phase_compositions"} {
		r := replay(t, name, func(a []T) (T, error) { return fixtureMixRR(name, a) })
		t.Logf("%s: %+v", name, r)
		require(t, [3]int{r.Rows, r.ErrorRows, r.XRows} == [][3]int{{515, 11, 504}, {10, 3, 7}, {145, 7, 138}}[i], r)
	}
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
