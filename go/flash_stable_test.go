package cubiceos

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

// Given tests/data/flash_stable.tsv, when PtFlashStable runs each row of one precision, then the two
// reference columns agree within k eps |b| (the bound of the Rust test) and the phase is two-phase.
func replayFlashStable[T Float](t *testing.T, precision string, want int) {
	t.Helper()
	count := 0
	for _, row := range dataTable(t, "flash_stable.tsv").Rows {
		if row[0] != "pt_flash_stable" || row[5] != precision {
			continue
		}
		c := caseOf(number(row[2]))
		mix, err := caseMixture[T](family(number(row[1])), c)
		require(t, err == nil, row, err)
		n := mix.Count()
		work, x, y := make([]T, FlashStableWork(n)), make([]T, n), make([]T, n)
		f, err := PtFlashStable(mix, caseSlice[T](c, "x"), T(number(row[3])), T(number(row[4])), work, x, y)
		require(t, err == nil && f.Phase == FlashPhaseTwoPhase, row, err, f)
		actual := append([]T{f.V, f.ZLiquid, f.ZVapor}, append(x, y...)...)
		for _, col := range []int{7, 8} {
			for i, s := range strings.Split(row[col], ",") {
				b, perr := strconv.ParseFloat(s, 64)
				require(t, perr == nil && i < len(actual), row, s)
				require(t, math.Abs(float64(actual[i])-b) <= number(row[6])*float64(epsilon[T]())*math.Abs(b), row, i, actual[i], b)
			}
		}
		count++
	}
	require(t, count == want, count)
}

func TestPtFlashStableReplayF64(t *testing.T) { replayFlashStable[float64](t, "64", 17) }
func TestPtFlashStableReplayF32(t *testing.T) { replayFlashStable[float32](t, "32", 17) }

// Given a stable feed, when flashed, then the result is Single with NaN V and x equals y.
func TestPtFlashStableSingle(t *testing.T) {
	mix, err := NewMixture(FamilyPr, []Component[float64]{{190.6, 4.6e6, 0.011}}, nil)
	require(t, err == nil, err)
	x, y := make([]float64, 1), make([]float64, 1)
	f, err := PtFlashStable(mix, []float64{1}, 300, 1e5, make([]float64, FlashStableWork(1)), x, y)
	require(t, err == nil && f.Phase == FlashPhaseSingle && math.IsNaN(f.V) && x[0] == 1 && y[0] == 1 && f.Iterations == 0, f, err)
}

// Given one bad argument at a time, when flashed, then the first error names that argument.
func TestPtFlashStableInvalidInput(t *testing.T) {
	c := caseOf(2)
	mix, err := caseMixture[float64](FamilyPr, c)
	require(t, err == nil, err)
	for _, name := range []string{"z", "t", "p", "work", "x", "y"} {
		z, temp, pr := []float64{0.5, 0.5}, 300.0, 1e6
		work, x, y := make([]float64, 28), make([]float64, 2), make([]float64, 2)
		switch name {
		case "z":
			z = []float64{0, 0}
		case "t":
			temp = math.NaN()
		case "p":
			pr = 0
		case "work":
			work = nil
		case "x":
			x = nil
		case "y":
			y = nil
		}
		_, err := PtFlashStable(mix, z, temp, pr, work, x, y)
		var bad *InvalidInputError
		require(t, errors.As(err, &bad) && bad.Name == name, name, err)
	}
}
