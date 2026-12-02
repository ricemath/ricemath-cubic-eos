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

func near(a, b, k float64) bool { return math.Abs(a-b) <= k*epsilon[float64]()*math.Abs(b) }

// Given valid phases, when departures and scaled feeds are used, then g=h-Ts and normalization hold.
func TestResidualPhaseIdentitiesAndCompositionScale(t *testing.T) {
	for _, code := range []float64{2, 4} {
		for f := FamilyVanDerWaals; f <= FamilyPr78; f++ {
			mix, x, w := phaseCase(code, f)
			scaled := append([]float64(nil), x...)
			for i := range scaled {
				scaled[i] *= 3
			}
			for _, state := range [][2]float64{{250, 2e6}, {400, 1e7}} {
				temp, p := state[0], state[1]
				r := must(MixtureParams(mix, x, temp, w)).Reduced(temp, p)
				for _, z := range []float64{.2, .8, 1.5} {
					if z <= r.B {
						continue
					}
					h := must(ResidualEnthalpy(mix, x, temp, p, z, w))
					s := must(ResidualEntropy(mix, x, temp, p, z, w))
					g := must(ResidualGibbs(mix, x, temp, p, z, w))
					require(t, math.Abs(g-(h-temp*s)) <= 64*epsilon[float64]()*math.Max(math.Abs(h), math.Abs(temp*s)), h, s, g)
					if f == FamilyVanDerWaals {
						require(t, near(s, GasConstant*math.Log(z-r.B), 16), s)
					}
					for i, fn := range residualFunctions[float64]() {
						other := must(fn(mix, scaled, temp, p, z, w))
						require(t, near(other, []float64{h, s, g}[i], 16), f, code, temp, z, other)
					}
				}
			}
		}
	}
}

// Given low pressure and Z=1, when departures are evaluated, then they approach zero.
func TestResidualIdealGasLimit(t *testing.T) {
	for _, code := range []float64{2, 4} {
		for f := FamilyVanDerWaals; f <= FamilyPr78; f++ {
			mix, x, w := phaseCase(code, f)
			for _, temp := range []float64{250, 400} {
				for _, fn := range residualFunctions[float64]() {
					v := must(fn(mix, x, temp, 1, 1, w))
					require(t, math.Abs(v) < 1e-3, f, code, temp, v)
				}
			}
		}
	}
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

// Given extreme temperatures, when departures run, then mixture errors pass through for both precisions.
func TestResidualMixtureErrors(t *testing.T) {
	residualMixtureErrors[float64](t)
	residualMixtureErrors[float32](t)
}

func residualMixtureErrors[T Float](t *testing.T) {
	t.Helper()
	mix := must(caseMixture[T](FamilyPr, caseOf(2)))
	x, w := caseSlice[T](caseOf(2), "x"), make([]T, 3*mix.Count())
	tiny := T(choose(is32[T](), float64(math.SmallestNonzeroFloat32), math.SmallestNonzeroFloat64))
	for _, fn := range residualFunctions[T]() {
		_, err := fn(mix, x, T(1e6), T(2e6), T(1), w)
		require(t, errorMatches("InvalidInput:t", err), err)
		_, err = fn(mix, x, tiny, T(2e6), T(1), w)
		require(t, errorMatches("NoValue", err), err)
	}
}
