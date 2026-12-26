package cubiceos

import (
	"errors"
	"math"
	"sort"
	"strings"
	"testing"
)

func envelopeReplay[T Float](t *testing.T, precision string) {
	t.Helper()
	var rows [][]string
	for _, f := range dataTable(t, "envelope.tsv").Rows {
		if (f[0] == "phase_envelope" || f[0] == "phase_envelope_with_options") && f[4] == precision {
			rows = append(rows, f)
		}
	}
	sort.SliceStable(rows, func(i, j int) bool {
		a, b := rows[i], rows[j]
		for _, k := range []int{0, 1, 3} {
			if a[k] != b[k] {
				return a[k] < b[k]
			}
		}
		return len(a[5]) < len(b[5]) || (len(a[5]) == len(b[5]) && a[5] < b[5])
	})
	if len(rows) != 72 {
		t.Fatalf("rows %d", len(rows))
	}
	eps := float64(epsilon[T]())
	for g := 0; g < len(rows); g += 8 {
		first := rows[g]
		num := func(i int) float64 { return alphaNum(t, first[i]) }
		c := caseOf(2)
		mix, err := caseMixture[T](family(num(1)), c)
		if err != nil {
			t.Fatal(err)
		}
		n := mix.Count()
		work := make([]T, EnvelopeWorkSize(n))
		points := make([]EnvelopePoint[T], 8)
		inc := make([]T, 8*n)
		z := caseSlice[T](c, "x")
		if first[0] == "phase_envelope" {
			_, err = PhaseEnvelope(mix, z, 180, work, points, inc)
		} else {
			o := DefaultEnvelopeOptions[T](8)
			o.Branch = choose(first[3] == "0", EnvelopeBubble, EnvelopeDew)
			_, err = PhaseEnvelopeWithOptions(mix, z, 180, o, work, points, inc)
		}
		if err != nil {
			t.Fatalf("%v: %v", first[:6], err)
		}
		for index, f := range rows[g : g+8] {
			actual := append([]float64{float64(points[index].T), float64(points[index].P)}, func() []float64 {
				var v []float64
				for _, x := range inc[index*n : (index+1)*n] {
					v = append(v, float64(x))
				}
				return v
			}()...)
			for _, col := range []int{7, 8} {
				for i, s := range strings.Split(f[col], ",") {
					want := alphaNum(t, s)
					if math.Abs(actual[i]-want) > 32768*eps*math.Abs(want) {
						t.Fatalf("%v: %v != %v", f[:6], actual[i], want)
					}
				}
			}
		}
	}
}

// Given the envelope rows of the reference data, when both Go functions run, then each sample
// meets the bound of the Rust test (32768 eps relative) in both precisions.
func TestEnvelopeReplay(t *testing.T) {
	t.Run("f64", func(t *testing.T) { envelopeReplay[float64](t, "64") })
	t.Run("f32", func(t *testing.T) { envelopeReplay[float32](t, "32") })
}

// Given invalid input, when the envelope functions run, then InvalidInputError comes back.
func TestEnvelopeInvalid(t *testing.T) {
	c := caseOf(2)
	mix, err := caseMixture[float64](family(2), c)
	if err != nil {
		t.Fatal(err)
	}
	n := mix.Count()
	z := caseSlice[float64](c, "x")
	work := make([]float64, EnvelopeWorkSize(n))
	out, inc := make([]EnvelopePoint[float64], 2), make([]float64, 2*n)
	bad := DefaultEnvelopeOptions[float64](2)
	bad.Step = 2
	for name, run := range map[string]func() (EnvelopeSummary, error){
		"step":   func() (EnvelopeSummary, error) { return PhaseEnvelopeWithOptions(mix, z, 180, bad, work, out, inc) },
		"t":      func() (EnvelopeSummary, error) { return PhaseEnvelope(mix, z, -1, work, out, inc) },
		"work":   func() (EnvelopeSummary, error) { return PhaseEnvelope(mix, z, 180, work[:4], out, inc) },
		"points": func() (EnvelopeSummary, error) { return PhaseEnvelope(mix, z, 180, work, nil, inc) },
		"inc":    func() (EnvelopeSummary, error) { return PhaseEnvelope(mix, z, 180, work, out, inc[:1]) },
		"z":      func() (EnvelopeSummary, error) { return PhaseEnvelope(mix, z[:1], 180, work, out, inc) },
	} {
		if s, err := run(); !errors.Is(err, ErrInvalidInput) || s.Written != 0 {
			t.Fatalf("%s: %v %v", name, s, err)
		}
	}
	if EnvelopeWorkSize(math.MaxInt) != math.MaxInt {
		t.Fatal("overflow")
	}
}
