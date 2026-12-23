package cubiceos

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func TestUncertainIndependentAndExact(t *testing.T) {
	lims := []Limit{PositiveLimit("a"), PositiveLimit("b")}
	in := []Measured[float64]{{2, 0.1}, {3, 0.2}}
	r := Propagate(5.0, lims, in, []float64{3, -4}, nil)
	want := math.Sqrt(9*0.01 + 16*0.04)
	if r.Err != nil || math.Abs(r.StdDev-want) > 1e-15 || len(r.Gradient) != 2 {
		t.Fatalf("got %v want %v", r, want)
	}
	ex := Propagate(5.0, lims, []Measured[float64]{Exact(2.0), Exact(3.0)}, []float64{3, -4}, nil)
	if ex.Err != nil || ex.StdDev != 0 || ex.Warning != nil {
		t.Fatalf("exact: %v", ex)
	}
}

func TestUncertainCorrelated(t *testing.T) {
	lims := []Limit{PositiveLimit("a"), PositiveLimit("b"), PositiveLimit("c")}
	in := []Measured[float64]{{2, 0.1}, {3, 0.2}, {4, 0.3}}
	g := []float64{1, 2, -1}
	c := [][]float64{{1, -0.5, 0.2}, {-0.5, 1, 0.1}, {0.2, 0.1, 1}}
	var v float64
	for i := range g {
		for j := range g {
			v += g[i] * g[j] * in[i].StdDev * in[j].StdDev * c[i][j]
		}
	}
	r := Propagate(1.0, lims, in, g, c)
	if r.Err != nil || math.Abs(r.StdDev-math.Sqrt(v)) > 1e-15 {
		t.Fatalf("got %v want %v", r, math.Sqrt(v))
	}
	for _, bad := range [][][]float64{
		{{1, 0.5, 0}, {0.4, 1, 0}, {0, 0, 1}},
		{{1, 0, 0}, {0, 2, 0}, {0, 0, 1}},
		{{1, 0.9, -0.9}, {0.9, 1, 0.9}, {-0.9, 0.9, 1}},
		{{1, 0}, {0, 1}},
		{{1, math.NaN(), 0}, {math.NaN(), 1, 0}, {0, 0, 1}},
	} {
		var be *BadCorrelationError
		if e := Propagate(1.0, lims, in, g, bad).Err; !errors.As(e, &be) || !errors.Is(e, ErrBadCorrelation) {
			t.Fatalf("matrix %v: %v", bad, e)
		}
	}
}

func TestUncertainInvalidStdDev(t *testing.T) {
	lims := []Limit{PositiveLimit("alpha")}
	for _, u := range []float64{-1, math.Inf(1), math.NaN()} {
		err := Validate(lims, []Measured[float64]{{1, u}})
		var be *BadStdDevError
		if !errors.As(err, &be) || be.Input != "alpha" || !strings.Contains(err.Error(), "std_dev") {
			t.Fatalf("u=%v: %v", u, err)
		}
		if _, e := NewMeasured(1.0, u); !errors.Is(e, ErrBadStdDev) {
			t.Fatalf("NewMeasured %v", e)
		}
	}
	if _, e := NewMeasured(float32(1), 0.5); e != nil {
		t.Fatal(e)
	}
}

func TestUncertainRangeWarning(t *testing.T) {
	lims := []Limit{PositiveLimit("temperature")}
	r := Propagate(1.0, lims, []Measured[float64]{{1, 0.6}}, []float64{1}, nil)
	if r.Err != nil || r.Warning == nil || r.Warning.Kind != "near_limit" || r.Warning.Input != "temperature" {
		t.Fatalf("got %v", r)
	}
	if !strings.Contains(r.String(), "near_limit: temperature") {
		t.Fatal(r.String())
	}
	q := Propagate(1.0, lims, []Measured[float64]{{1, 0.1}}, []float64{1}, nil)
	if q.Warning != nil || strings.Contains(q.String(), "warning") {
		t.Fatalf("got %v", q)
	}
}

func TestUncertainInvalidNominal(t *testing.T) {
	for _, x := range []float64{0, -1, math.NaN()} {
		err := Validate([]Limit{PositiveLimit("p")}, []Measured[float64]{{x, 0.1}})
		var ie *InvalidInputError
		if !errors.As(err, &ie) || !errors.Is(err, ErrInvalidInput) || ie.Name != "p" {
			t.Fatalf("x=%v: %v", x, err)
		}
	}
}
