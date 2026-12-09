//go:build cgo

package cubiceoscgo

import (
	"errors"
	"fmt"
	"math"
	"testing"

	c "github.com/ricemath/ricemath-cubic-eos-rust/go"
)

// stabilityAgreement dispatches TangentPlaneDistance and StabilityTest on both backends at each
// distinct (family, case, t, p) state of the pt_flash fixture rows. Error kinds must agree, and the
// values must agree within a bound of the type.
func stabilityAgreement[T c.Float](t *testing.T, a, b api[T], file string, eps float64) {
	t.Helper()
	data := cases()
	seen := map[string]bool{}
	calls, errs := 0, 0
	for _, row := range table(file) {
		if row[0] != "pt_flash" {
			continue
		}
		v := []T{T(number(row[1])), T(number(row[2])), T(number(row[3])), T(number(row[4]))}
		key := fmt.Sprint(row[1:5])
		if seen[key] {
			continue
		}
		seen[key] = true
		d := data[int(v[1])]
		tmA, wA, eA := stabilityCall(a, c.Family(v[0]), d, v[2], v[3])
		tmB, wB, eB := stabilityCall(b, c.Family(v[0]), d, v[2], v[3])
		calls++
		if errorKind(eA) != errorKind(eB) {
			t.Fatalf("%s %s stability_test: Go %v C %v", file, key, eA, eB)
		}
		if eA != nil {
			errs++
			continue
		}
		if !close64(float64(tmA), float64(tmB), eps) {
			t.Fatalf("%s %s stability_test: Go %.17g C %.17g", file, key, tmA, tmB)
		}
		dA, eA := tpdCall(a, c.Family(v[0]), d, wA, v[2], v[3])
		dB, eB := tpdCall(b, c.Family(v[0]), d, wB, v[2], v[3])
		if errorKind(eA) != errorKind(eB) {
			t.Fatalf("%s %s tangent_plane_distance: Go %v C %v", file, key, eA, eB)
		}
		if eA == nil && !close64(float64(dA), float64(dB), eps) {
			t.Fatalf("%s %s tangent_plane_distance: Go %.17g C %.17g", file, key, dA, dB)
		}
	}
	if calls == 0 {
		t.Fatalf("%s: no pt_flash state dispatched to stability_test", file)
	}
	t.Logf("%s: stability_test and tangent_plane_distance dispatched at %d states (%d error states)", file, calls, errs)
}

func close64(x, y, eps float64) bool {
	return math.Abs(x-y) <= 1024*eps*math.Max(1, math.Max(math.Abs(x), math.Abs(y)))
}

func stabilityCall[T c.Float](a api[T], f c.Family, d caseData, t, p T) (val T, out []T, err error) {
	mix, err := mixture(a, f, d)
	if err != nil {
		return 0, nil, err
	}
	n := mix.Count()
	w, x := make([]T, 6*n), make([]T, n)
	tm, err := a.StabilityTest(mix, values[T](d["x"]), t, p, w, x)
	return tm, x, err
}

func tpdCall[T c.Float](a api[T], f c.Family, d caseData, trial []T, t, p T) (T, error) {
	mix, err := mixture(a, f, d)
	if err != nil {
		return 0, err
	}
	return a.TangentPlaneDistance(mix, values[T](d["x"]), trial, t, p, make([]T, 6*mix.Count()))
}

// Given an oscillating f32 stability trial (case 3, PR, 120 K, 9 MPa: the state of
// tests/stability.rs convergence_limit), when the cgo binding runs, then it returns
// ErrNoConvergence as a *c.NoConvergenceError with a reason.
func TestStabilityNoConvergence(t *testing.T) {
	a, b := backends32()
	d := cases()[3]
	_, _, err := stabilityCall(b, c.Family(2), d, 120, 9e6)
	var nc *c.NoConvergenceError
	if !errors.Is(err, c.ErrNoConvergence) || !errors.As(err, &nc) || nc.Reason == "" {
		t.Fatalf("cgo: want *NoConvergenceError with a reason, got %v", err)
	}
	_, _, pureErr := stabilityCall(a, c.Family(2), d, 120, 9e6)
	t.Logf("cgo: %v; pure Go: %v", err, pureErr)
}

// Given a feed of the wrong length, when TPD and stability run on both backends, then each returns
// the documented InvalidInput error.
func TestStabilityMalformedShape(t *testing.T) {
	a, b := backends64()
	d := cases()[2]
	for i, be := range []api[float64]{a, b} {
		mix := must(mixture(be, c.Family(2), d))
		n := mix.Count()
		short := values[float64](d["x"])[:n-1]
		_, errS := be.StabilityTest(mix, short, 300, 1e6, make([]float64, 6*n), make([]float64, n))
		_, errT := be.TangentPlaneDistance(mix, values[float64](d["x"]), short, 300, 1e6, make([]float64, 6*n))
		for _, err := range []error{errS, errT} {
			var bad *c.InvalidInputError
			if !errors.As(err, &bad) {
				t.Fatalf("backend %d: want InvalidInputError, got %v", i, err)
			}
		}
		if errorKind(errS) != errorKind(errT) && errorKind(errS) == "-" {
			t.Fatalf("backend %d: kinds %s %s", i, errorKind(errS), errorKind(errT))
		}
	}
}
