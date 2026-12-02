package cubiceos

import (
	"math"
	"testing"
)

func TestRootsZPhaseReplayF64(t *testing.T) { replayRoots[float64](t) }
func TestRootsZPhaseReplayF32(t *testing.T) { replayRoots[float32](t) }
func replayRoots[T Float](t *testing.T) {
	t.Helper()
	r := replay(t, "z_roots", func(a []T) (T, error) {
		r, err := ZRoots(family(float64(a[0])), a[1], a[2])
		if err != nil {
			return 0, err
		}
		i := index(float64(a[3]))
		if i == 0 {
			return T(r.Count), nil
		}
		return r.Z[i-1], nil
	})
	t.Logf("z_roots: %+v", r)
	require(t, [3]int{r.Rows, r.ErrorRows, r.XRows} == [3]int{358, 10, 348}, r)
	r = replay(t, "z_phase", func(a []T) (T, error) { return ZPhase(family(float64(a[0])), a[1], a[2], phase(float64(a[3]))) })
	t.Logf("z_phase: %+v", r)
	require(t, [3]int{r.Rows, r.ErrorRows, r.XRows} == [3]int{462, 9, 453}, r)
}

// Given representative states, when solved, then roots satisfy the cubic, sort, and minimize Gibbs.
func TestRootsCubicResidualOrderAndZPhaseStability(t *testing.T) {
	for f := FamilyVanDerWaals; f <= FamilyPr78; f++ {
		for _, state := range [][2]float64{{.5, .01}, {2, .1}, {1e-3, 1e-6}, {.05, .05}} {
			a, b := state[0], state[1]
			d1, d2 := deltas[float64](f)
			u, w := d1+d2, d1*d2
			c2, c1, c0 := (u-1)*b-1, (a+w*b*b)-u*b*(b+1), -(a*b + w*b*b*(b+1))
			r := must(ZRoots(f, a, b))
			require(t, r.Count >= 1 && r.Count <= 3, r)
			previous := b
			for _, z := range r.Z[:r.Count] {
				res := ((z+c2)*z+c1)*z + c0
				scale := math.Pow(math.Abs(z), 3) + math.Abs(c2)*z*z + math.Abs(c1)*math.Abs(z) + math.Abs(c0)
				require(t, math.Abs(res) <= 64*epsilon[float64]()*scale && z > previous, f, a, b, z)
				previous = z
			}
			for _, z := range r.Z[r.Count:] {
				require(t, math.Float64bits(z) == 0, r)
			}
			checkPhaseStability(t, f, a, b, r)
		}
	}
}

func checkPhaseStability(t *testing.T, f Family, a, b float64, r Roots[float64]) {
	t.Helper()
	l, v, s := must(ZPhase(f, a, b, PhaseLiquid)), must(ZPhase(f, a, b, PhaseVapor)), must(ZPhase(f, a, b, PhaseStable))
	require(t, l == r.Z[0] && v == r.Z[r.Count-1] && l <= s && s <= v, r, l, v, s)
	d1, d2 := deltas[float64](f)
	gibbs := func(z float64) float64 {
		term := b / z
		if f != FamilyVanDerWaals {
			term = math.Log((z+d1*b)/(z+d2*b)) / (d1 - d2)
		}
		return (z - 1) - math.Log(z-b) - (a/b)*term
	}
	found := false
	for _, z := range r.Z[:r.Count] {
		found = found || z == s
		require(t, gibbs(s) <= gibbs(z)+64*epsilon[float64]()*(1+math.Abs(gibbs(z))), f, a, b, s, z)
	}
	require(t, found, r, s)
}

// Given A=0, when either precision is used, then the only physical root is 1+B.
func TestRootsIdealGasRoot(t *testing.T) { zeroAttraction[float64](t); zeroAttraction[float32](t) }

func zeroAttraction[T Float](t *testing.T) {
	t.Helper()
	for f := FamilyVanDerWaals; f <= FamilyPr78; f++ {
		for _, b := range []T{.01, .1, 1e-6, .05} {
			r := must(ZRoots(f, T(0), b))
			require(t, r.Count == 1 && abs(r.Z[0]-(1+b)) <= 16*epsilon[T]()*(1+b), r)
		}
	}
}

// Given small B, when f32 roots are compared to f64 at identical inputs, then all three remain accurate.
func TestRootsSmallLiquidRootsF32(t *testing.T) {
	a, b := float32(2.5e-3), float32(1e-6)
	r32, r64 := must(ZRoots(FamilyPr, a, b)), must(ZRoots(FamilyPr, float64(a), float64(b)))
	require(t, r32.Count == 3 && r64.Count == 3, r32, r64)
	for i, z := range r32.Z {
		require(t, math.Abs(float64(z)-r64.Z[i]) <= 64*float64(epsilon[float32]())*math.Abs(r64.Z[i]), r32, r64)
	}
}

// Given invalid inputs, when roots or any phase are requested, then the first argument is named.
func TestRootsZPhaseInputChecks(t *testing.T) {
	for _, a := range []struct {
		a, b float64
		name string
	}{
		{-1, .01, "a"}, {-1, 0, "a"}, {.5, 0, "b"}, {math.NaN(), .01, "a"}, {.5, math.NaN(), "b"}, {math.Inf(1), .01, "a"}, {.5, math.Inf(1), "b"},
	} {
		_, err := ZRoots(FamilyPr, a.a, a.b)
		require(t, errorMatches("InvalidInput:"+a.name, err), err)
		for p := PhaseLiquid; p <= PhaseStable; p++ {
			_, err = ZPhase(FamilyPr, a.a, a.b, p)
			require(t, errorMatches("InvalidInput:"+a.name, err), err)
		}
	}
}

// Given huge finite coefficients, when roots are requested, then overflow is NoValue.
func TestRootsOverflow(t *testing.T) {
	_, err := ZRoots(FamilyPr, math.MaxFloat64, math.MaxFloat64)
	require(t, errorMatches("NoValue", err), err)
}
