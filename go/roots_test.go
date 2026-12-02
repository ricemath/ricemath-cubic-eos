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
