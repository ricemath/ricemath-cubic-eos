package cubiceos

import "testing"

func TestReplayF64(t *testing.T) { replayEOS[float64](t) }
func TestReplayF32(t *testing.T) { replayEOS[float32](t) }
func replayEOS[T Float](t *testing.T) {
	t.Helper()
	fs := []func([]T) (T, error){func(a []T) (T, error) { return OmegaA[T](family(float64(a[0]))), nil }, func(a []T) (T, error) { return OmegaB[T](family(float64(a[0]))), nil }, func(a []T) (T, error) { return MFactor(family(float64(a[0])), a[1]) }, func(a []T) (T, error) { return Alpha(family(float64(a[0])), a[1], a[2]) }, func(a []T) (T, error) { return PureA(family(float64(a[0])), &Component[T]{a[1], a[2], a[3]}, a[4]) }, func(a []T) (T, error) { return PureDaDt(family(float64(a[0])), &Component[T]{a[1], a[2], a[3]}, a[4]) }, func(a []T) (T, error) { return PureB(family(float64(a[0])), &Component[T]{a[1], a[2], a[3]}) }}
	names := []string{"omega_a", "omega_b", "m_factor", "alpha", "pure_a", "pure_da_dt", "pure_b"}
	wants := [][3]int{{4, 0, 4}, {4, 0, 4}, {43, 3, 40}, {104, 20, 84}, {126, 18, 108}, {126, 18, 108}, {49, 13, 36}}
	for i, f := range fs {
		r := replay(t, names[i], f)
		t.Logf("%s: %+v", names[i], r)
		if [3]int{r.Rows, r.ErrorRows, r.XRows} != wants[i] {
			t.Errorf("%s: %+v", names[i], r)
		}
	}
}
