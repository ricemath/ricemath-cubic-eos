package cubiceos

import (
	"math"
	"testing"
)

func residualFunctions[T Float]() []func(*Mixture[T], []T, T, T, T, []T) (T, error) {
	return []func(*Mixture[T], []T, T, T, T, []T) (T, error){ResidualEnthalpy[T], ResidualEntropy[T], ResidualGibbs[T]}
}

func TestResidualEnthalpyEntropyGibbsReplayF64(t *testing.T) { replayResidual[float64](t) }
func TestResidualEnthalpyEntropyGibbsReplayF32(t *testing.T) { replayResidual[float32](t) }
func replayResidual[T Float](t *testing.T) {
	t.Helper()
	for i, name := range []string{"residual_enthalpy", "residual_entropy", "residual_gibbs"} {
		r := replay(t, name, func(a []T) (T, error) {
			return mixtureRow(a, func(m *Mixture[T], x, w []T) (T, error) {
				return residualFunctions[T]()[i](m, x, a[2], a[3], a[4], w)
			})
		})
		t.Logf("%s: %+v", name, r)
		require(t, [3]int{r.Rows, r.ErrorRows, r.XRows} == [3]int{85, 17, 68}, r)
	}
}

func phaseCase(code float64, f Family) (mix *Mixture[float64], x, work []float64) {
	c := caseOf(code)
	return mix, caseSlice[float64](c, "x"), make([]float64, 3*mix.Count())
	return mix, caseSlice[float64](c, "x"), make([]float64, 3*mix.Count())
}

// Given invalid arguments, when each departure runs, then errors.As identifies the first argument.
func TestResidualEnthalpyEntropyGibbsInputChecksAndOrder(t *testing.T) {
	mix, x, w := phaseCase(2, FamilyPr)
	b := must(MixtureParams(mix, x, 250, w)).Reduced(250, 2e6).B
	for _, fn := range residualFunctions[float64]() {
		for _, z := range []float64{0, b * .5, b, math.NaN(), math.Inf(1)} {
			_, err := fn(mix, x, 250, 2e6, z, w)
			require(t, errorMatches("InvalidInput:z", err), err)
		}
		for _, a := range []struct {
			x          []float64
			temp, p, z float64
			name       string
		}{
			{nil, 0, 0, 0, "x"}, {x, 0, 0, 0, "t"}, {x, 250, 0, 0, "p"}, {x, 250, 2e6, 0, "z"}, {x, 250, 2e6, 1, "work"},
		} {
			_, err := fn(mix, a.x, a.temp, a.p, a.z, nil)
			require(t, errorMatches("InvalidInput:"+a.name, err), a, err)
		}
	}
}

func mixtureRow[T Float](a []T, f func(*Mixture[T], []T, []T) (T, error)) (T, error) {
	c := caseOf(float64(a[1]))
	mix, err := caseMixture[T](family(float64(a[0])), c)
	if err != nil {
		return 0, err
	}
	return f(mix, caseSlice[T](c, "x"), make([]T, 3*mix.Count()))
}
