package cubiceos

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

func fdiff(f func(x []float64) float64, x []float64, i int) float64 {
	h := 1e-6 * math.Max(1, math.Abs(x[i]))
	a, b := append([]float64(nil), x...), append([]float64(nil), x...)
	a[i] += h
	b[i] -= h
	return (f(a) - f(b)) / (2 * h)
}

func TestEosUValuesBitsAndGradients(t *testing.T) {
	x := []float64{300, 5e6, 0.1, 250}
	u := []float64{1, 1e4, 0.01, 1}
	for _, fam := range []Family{FamilyVanDerWaals, FamilySrk, FamilyPr, FamilyPr78} {
		for k, plain := range []func(Family, *Component[float64], float64) (float64, error){PureA[float64], PureDaDt[float64]} {
			r := pureProp(fam, x, u, nil, k == 1)
			want := val(plain(fam, &Component[float64]{x[0], x[1], x[2]}, x[3]))
			if r.Err != nil || math.Float64bits(r.Value) != math.Float64bits(want) {
				t.Fatalf("%v %d: %v want %v", fam, k, r, want)
			}
			f := func(y []float64) float64 {
				v := val(plain(fam, &Component[float64]{y[0], y[1], y[2]}, y[3]))
				return v
			}
			var v float64
			for i := range x {
				d := fdiff(f, x, i)
				if fam == FamilyVanDerWaals && i == 2 {
					d = 0
				}
				if math.Abs(r.Gradient[i]-d) > 1e-5*math.Abs(d)+1e-12 {
					t.Fatalf("%v %d grad %d: %v vs %v", fam, k, i, r.Gradient[i], d)
				}
				v += r.Gradient[i] * r.Gradient[i] * u[i] * u[i]
			}
			if math.Abs(r.StdDev-math.Sqrt(v)) > 1e-12*r.StdDev {
				t.Fatalf("std %v want %v", r.StdDev, math.Sqrt(v))
			}
		}
	}
	e := Exact[float64]
	a := AlphaU(FamilyPr, Measured[float64]{0.2, 0.01}, Measured[float64]{0.8, 0.01})
	pa := val(Alpha(FamilyPr, 0.2, 0.8))
	if a.Err != nil || a.Value != pa || a.Gradient[1] >= 0 {
		t.Fatalf("alpha %v", a)
	}
	if z := AlphaU(FamilyPr, e(0.2), e(1)); z.StdDev != 0 || z.Value != 1 {
		t.Fatalf("exact %v", z)
	}
	if z := PureAU(FamilyPr, e(300), e(5e6), e(0.1), e(300)); z.StdDev != 0 || z.Err != nil {
		t.Fatalf("exact pure_a %v", z)
	}
	if z := PureDaDtU(FamilySrk, e(300), e(5e6), e(0.1), e(250)); z.StdDev != 0 || z.Value >= 0 {
		t.Fatalf("exact da_dt %v", z)
	}
}

func TestEosCorrelated(t *testing.T) {
	x, u := []float64{0.2, 0.8}, []float64{0.01, 0.02}
	c := [][]float64{{1, 0.5}, {0.5, 1}}
	r := AlphaPropagate(FamilyPr, x, u, c)
	g := r.Gradient
	want := math.Sqrt(g[0]*g[0]*u[0]*u[0] + g[1]*g[1]*u[1]*u[1] + 2*0.5*g[0]*g[1]*u[0]*u[1])
	if r.Err != nil || math.Abs(r.StdDev-want) > 1e-15 {
		t.Fatalf("%v want %v", r, want)
	}
}

func TestEosDiagnostics(t *testing.T) {
	var bs *BadStdDevError
	r := AlphaPropagate(FamilyPr, []float64{0.2, 0.8}, []float64{0.01, -1}, nil)
	if !errors.As(r.Err, &bs) || bs.Input != "tr" {
		t.Fatalf("%v", r.Err)
	}
	var bc *BadCorrelationError
	r = AlphaPropagate(FamilyPr, []float64{0.2, 0.8}, []float64{0.01, 1}, [][]float64{{1, 0.5}, {0.4, 1}})
	if !errors.As(r.Err, &bc) {
		t.Fatalf("%v", r.Err)
	}
	var ii *InvalidInputError
	if r = MFactorU(FamilyPr, Measured[float64]{5, 0.1}); !errors.As(r.Err, &ii) {
		t.Fatalf("%v", r.Err)
	}
	// near_limit warning names the input
	r = AlphaU(FamilyPr, Measured[float64]{0.2, 0.01}, Measured[float64]{0.8, 0.5})
	if r.Warning == nil || r.Warning.String() != "near_limit: tr" || !strings.Contains(r.String(), "(warning: near_limit: tr)") {
		t.Fatalf("%v", r)
	}
}

func TestEosPr78SeamCornerAndJump(t *testing.T) {
	var un *UnavailableError
	for _, w := range []float64{0.491, 0.48, 0.50} {
		r := MFactorU(FamilyPr78, Measured[float64]{w, 0.01})
		if !errors.As(r.Err, &un) || !errors.Is(r.Err, ErrUnavailable) || !math.IsNaN(r.Value) ||
			!strings.HasPrefix(r.Err.Error(), "unavailable: ") {
			t.Fatalf("w=%v: %v", w, r)
		}
	}
	if r := MFactorU(FamilyPr78, Measured[float64]{0.6, 0.01}); r.Warning != nil || r.Err != nil {
		t.Fatalf("%v", r)
	}
	if r := MFactorU(FamilyPr, Measured[float64]{0.491, 0.01}); r.Warning != nil || r.Err != nil {
		t.Fatalf("%v", r)
	}
	if r := MFactorU(FamilyPr78, Exact(0.491)); r.Warning != nil || r.Err != nil {
		t.Fatalf("%v", r)
	}
	c := MFactorU(FamilyPr78, Measured[float64]{0.491, 0.5})
	if c.Err != nil || c.Warning == nil || c.Warning.Input != "omega" || c.StdDev < 1.27*0.5 {
		t.Fatalf("%v", c)
	}
	if math.Abs(math.Abs(c.Gradient[0])*0.5-c.StdDev) > 1e-12 {
		t.Fatalf("scaled gradient %v std %v", c.Gradient, c.StdDev)
	}
}

func TestEosPr78PropagateJump(t *testing.T) {
	x := []float64{400, 4e6, 0.491, 300}
	u := []float64{0, 0, 0.01, 0}
	if !errors.Is(PureAPropagate(FamilyPr78, x, u, nil).Err, ErrUnavailable) ||
		!errors.Is(PureDaDtPropagate(FamilyPr78, x, u, nil).Err, ErrUnavailable) ||
		!errors.Is(AlphaPropagate(FamilyPr78, []float64{0.491, 0.75}, []float64{0.01, 0}, nil).Err, ErrUnavailable) {
		t.Fatal("expected unavailable")
	}
	if ok := PureAPropagate(FamilyPr78, x, []float64{1, 1e4, 0, 1}, nil); ok.Err != nil || ok.StdDev <= 0 {
		t.Fatalf("%v", ok)
	}
}

func TestEosFloat32CalculatesInFloat64(t *testing.T) {
	x := []float32{300, 5e6, 0.1, 250}
	u := []float32{1, 1e4, 0.01, 1}
	p := PureAPropagate(FamilyPr, x, u, nil)
	x64, u64 := make([]float64, 4), make([]float64, 4)
	for i := range x {
		x64[i], u64[i] = float64(x[i]), float64(u[i])
	}
	q := PureAPropagate(FamilyPr, x64, u64, nil)
	if p.Err != nil || p.StdDev != float32(q.StdDev) || p.Gradient[1] != float32(q.Gradient[1]) {
		t.Fatalf("%v %v", p, q)
	}
}

// val returns v and stops the test run when err is set: a reference value must be defined.
func val[V any](v V, err error) V {
	if err != nil {
		panic(err)
	}
	return v
}

// atoiOrZero reads an integer column; a column that holds no integer (no root index) gives 0.
func atoiOrZero(s string) int {
	n, err := strconv.Atoi(s)
	if err != nil {
		return 0
	}
	return n
}
