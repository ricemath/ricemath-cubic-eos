package cubiceos

import (
	"errors"
	"math"
	"testing"
)

// Given the critical rows of the reference data, when CriticalPointOf and CriticalPointFrom run,
// then T, P and V agree at 1e-5 relative (3e-3 in float32 is not claimed: float64 only).
func TestCriticalReplay(t *testing.T) {
	table := dataTable(t, "critical_replay.tsv")
	count := 0
	for _, f := range table.Rows {
		if f[0] != "critical_point" && f[0] != "critical_point_from" {
			continue
		}
		num := func(i int) float64 { return alphaNum(t, f[i]) }
		c := caseOf(num(2))
		mix, err := caseMixture[float64](family(num(1)), c)
		if err != nil {
			t.Fatal(err)
		}
		n := mix.Count()
		z := caseSlice[float64](c, "x")
		work := make([]float64, CriticalWorkSize(n))
		var got CriticalPoint[float64]
		if f[0] == "critical_point" {
			got, err = CriticalPointOf(mix, z, work)
		} else {
			got, err = CriticalPointFrom(mix, z, num(3)*1.01, num(5)*1.01, work)
		}
		if err != nil {
			t.Fatalf("%v: %v", f, err)
		}
		for _, pair := range [][2]float64{{got.T, num(3)}, {got.P, num(4)}, {got.V, num(5)}} {
			if math.Abs(pair[0]-pair[1]) > 1e-5*math.Abs(pair[1]) {
				t.Fatalf("%v: got %v want %v", f, pair[0], pair[1])
			}
		}
		count++
	}
	if count != 12 {
		t.Fatalf("rows %d", count)
	}
}

// Given invalid input, when the critical functions run, then InvalidInputError comes back.
func TestCriticalInvalid(t *testing.T) {
	c := caseOf(2)
	mix, err := caseMixture[float64](family(1), c)
	if err != nil {
		t.Fatal(err)
	}
	z := caseSlice[float64](c, "x")
	work := make([]float64, CriticalWorkSize(mix.Count()))
	if _, err := CriticalPointFrom(mix, z, -1, 1e-4, work); !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
	if _, err := CriticalPointOf(mix, z, work[:3]); !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
	zero := append([]float64{0}, z[1:]...)
	if _, err := CriticalPointFrom(mix, zero, 300, 1e-4, work); !errors.Is(err, ErrInvalidInput) {
		t.Fatal(err)
	}
	if CriticalWorkSize(math.MaxInt) != math.MaxInt {
		t.Fatal("overflow")
	}
}
