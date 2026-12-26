package cubiceos

import (
	"errors"
	"math"
	"testing"
)

// Given the critical rows of the reference data, when CriticalPoint and CriticalPointFrom run,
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
		var got CriticalResult[float64]
		if f[0] == "critical_point" {
			got, err = CriticalPoint(mix, z, work)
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
	if _, err := CriticalPoint(mix, z, work[:3]); !errors.Is(err, ErrInvalidInput) {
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

// Given the joined-branch mixture of the Rust test, when FullPhaseEnvelope runs, then the
// critical point sits between the branches and the maxima bound every sample.
func TestFullPhaseEnvelope(t *testing.T) {
	comps := []Component[float64]{{190.56, 4.5992e6, 0.0114}, {425.125, 3.796e6, 0.201}}
	mix, err := NewMixture(FamilyPr, comps, nil)
	if err != nil {
		t.Fatal(err)
	}
	z := []float64{0.4, 0.6}
	maxima := make([][2]float64, 0, 2)
	for _, step := range []float64{1.0 / 32, 1.0 / 64} {
		points, inc := make([]EnvelopePoint[float64], 801), make([]float64, 1602)
		work := make([]float64, FullEnvelopeWorkSize(2))
		s, err := FullPhaseEnvelope(mix, z, 250, FullEnvelopeOptions[float64]{step, 400}, work, points, inc)
		if err != nil {
			t.Fatal(err)
		}
		k := s.CriticalIndex
		if k <= 0 || k+1 >= s.Written || points[k].T != s.Critical.T || points[k].P != s.Critical.P || points[k].ZLiquid != points[k].ZVapor || inc[2*k] != 0.4 || inc[2*k+1] != 0.6 {
			t.Fatalf("join %+v", s)
		}
		for _, nb := range []int{k - 1, k + 1} {
			d := math.Abs(math.Log(points[nb].T/s.Critical.T)) + math.Abs(math.Log(points[nb].P/s.Critical.P))
			if d > 8*step {
				t.Fatalf("neighbour %d at %v", nb, d)
			}
		}
		for _, p := range points[:s.Written] {
			if p.T > s.MaxTemperature.T || p.P > s.MaxPressure.P {
				t.Fatal("maximum below a sample")
			}
		}
		maxima = append(maxima, [2]float64{s.MaxTemperature.T, s.MaxPressure.P})
	}
	for i := 0; i < 2; i++ {
		if math.Abs(maxima[0][i]-maxima[1][i]) > 1e-5*maxima[1][i] {
			t.Fatalf("maxima %v", maxima)
		}
	}
}

// Given invalid input, when FullPhaseEnvelope runs, then InvalidInputError comes back.
func TestFullPhaseEnvelopeInvalid(t *testing.T) {
	c := caseOf(2)
	mix, err := caseMixture[float64](family(2), c)
	if err != nil {
		t.Fatal(err)
	}
	z := caseSlice[float64](c, "x")
	work := make([]float64, FullEnvelopeWorkSize(mix.Count()))
	out, inc := make([]EnvelopePoint[float64], 3), make([]float64, 6)
	for name, o := range map[string]FullEnvelopeOptions[float64]{"step": {0, 1}, "points": {0.1, 0}, "out": {0.1, 5}} {
		if _, err := FullPhaseEnvelope(mix, z, 180, o, work, out, inc); !errors.Is(err, ErrInvalidInput) {
			t.Fatalf("%s: %v", name, err)
		}
	}
	if FullEnvelopeWorkSize(math.MaxInt) != math.MaxInt {
		t.Fatal("overflow")
	}
}
