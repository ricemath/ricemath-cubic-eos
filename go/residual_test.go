package cubiceos

import (
	"math"
	"testing"
)

type residualFunc[T Float] func(*Mixture[T], []T, T, T, T, []T) (T, error)

func residualFunctions[T Float]() []residualFunc[T] {
	return []residualFunc[T]{ResidualEnthalpy[T], ResidualEntropy[T], ResidualGibbs[T]}
}

func TestResidualReplayF64(t *testing.T) { replayResidual[float64](t) }
func TestResidualReplayF32(t *testing.T) { replayResidual[float32](t) }
func replayResidual[T Float](t *testing.T) {
	t.Helper()
	for i, name := range []string{"residual_enthalpy", "residual_entropy", "residual_gibbs"} {
		r := replay(t, name, func(a []T) (T, error) {
			c := caseOf(float64(a[1]))
			mix, err := caseMixture[T](family(float64(a[0])), c)
			if err != nil {
				return 0, err
			}
			return residualFunctions[T]()[i](mix, caseSlice[T](c, "x"), a[2], a[3], a[4], make([]T, 3*mix.Count()))
		})
		t.Logf("%s: %+v", name, r)
		require(t, [3]int{r.Rows, r.ErrorRows, r.XRows} == [3]int{85, 17, 68}, r)
	}
}

func phaseCase(code float64, f Family) (*Mixture[float64], []float64, []float64) {
	c := caseOf(code)
	mix := must(caseMixture[float64](f, c))
	return mix, caseSlice[float64](c, "x"), make([]float64, 3*mix.Count())
}

// Given invalid arguments, when each departure runs, then errors.As identifies the first argument.
func TestResidualInputChecksAndOrder(t *testing.T) {
	mix, x, w := phaseCase(2, FamilyPr)
	b := must(MixtureParams(mix, x, 250, w)).Reduced(250, 2e6).B
	for _, fn := range residualFunctions[float64]() {
		for _, z := range []float64{0, b * .5, b, math.NaN(), math.Inf(1)} {
			_, err := fn(mix, x, 250, 2e6, z, w)
			require(t, errorMatches("InvalidInput:z", err), err)
		}
		for _, temp := range []float64{0, -1, math.NaN(), math.Inf(1)} {
			_, err := fn(mix, x, temp, 2e6, 1, w)
			require(t, errorMatches("InvalidInput:t", err), err)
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

