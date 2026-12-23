package cubiceos

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func energyClose[T Float](t *testing.T, got T, want float64) {
	t.Helper()
	rel, absolute := 2e-8, 1e-8
	if is32[T]() {
		rel, absolute = 3e-3, 3e-4
	}
	if math.Abs(float64(got)-want) > absolute+rel*math.Abs(want) || !isFinite(got) {
		t.Fatalf("got %v, want %v", got, want)
	}
}

// Given generated caloric targets, when PH/PS solve, then both precisions agree with Rust's reference bounds.
func energyReplay[T Float](t *testing.T, name string) {
	t.Helper()
	table := dataTable(t, name)
	for row, f := range table.Rows {
		t.Run(f[0]+"/"+f[1]+"/"+f[2]+"/"+f[3]+"/"+f[4]+"/"+f[8], func(t *testing.T) {
			num := func(i int) float64 { return alphaNum(t, f[i]) }
			c := caseOf(num(2))
			mix, err := caseMixture[T](family(num(1)), c)
			if err != nil {
				t.Fatal(err)
			}
			n := mix.Count()
			cp := make([]IdealGasCp[T], n)
			for i := range cp {
				cp[i] = IdealGasCp[T]{[]T{T(30 + 5*i), T(0.01), T(0.00001)}, 300, 1e5, T(100 * i), T(i)}
			}
			z := caseSlice[T](c, "x")
			input := EnergyFlashInput[T]{T(num(5)), T(num(6)), T(num(4) * 0.95), T(num(4) * 1.05)}
			work, x, y := make([]T, 6*n+1), make([]T, n+1), make([]T, n+1)
			work[6*n], x[n], y[n] = -1, -1, -1
			solve := PhFlash[T]
			if f[0] == "ps_flash" {
				solve = PsFlash[T]
			}
			got, err := solve(mix, z, cp, input, work, x, y)
			if err != nil {
				t.Fatalf("row %d: %v", row, err)
			}
			for _, pair := range [][2]float64{{float64(got.T), num(4)}, {float64(got.Flash.V), num(8)}, {float64(got.Flash.ZLiquid), num(9)}, {float64(got.Flash.ZVapor), num(10)}} {
				energyClose(t, T(pair[0]), pair[1])
			}
			for j, out := range [][]T{x, y} {
				for i, s := range strings.Split(f[11+j], "~") {
					energyClose(t, out[i], alphaNum(t, s))
				}
			}
			if work[6*n] != -1 || x[n] != -1 || y[n] != -1 {
				t.Fatal("tail changed")
			}
			scaled := make([]T, n)
			for i, v := range z {
				scaled[i] = 4 * v
			}
			other, err := solve(mix, scaled, cp, input, work, x, y)
			if err != nil {
				t.Fatal(err)
			}
			energyClose(t, other.T, float64(got.T))
			var sum T
			for _, v := range z {
				sum += v
			}
			for i := range z {
				energyClose(t, T(T(1-other.Flash.V)*x[i])+T(other.Flash.V*y[i]), float64(z[i]/sum))
			}
			if f[3] != "pt" && (got.Flash.Phase != FlashPhaseTwoPhase || got.Flash.Iterations != 0) {
				t.Fatal("missing saturation path")
			}
		})
	}
	if len(table.Rows) != 64 {
		t.Fatalf("got %d rows", len(table.Rows))
	}
}

func TestEnergyFlashReferences(t *testing.T) {
	t.Run("f64", func(t *testing.T) { energyReplay[float64](t, "flash_energy.tsv") })
	t.Run("f32", func(t *testing.T) { energyReplay[float32](t, "flash_energy_f32.tsv") })
}

// Given invalid inputs, when either flash runs, then the first invalid argument is named.
func TestEnergyFlashInvalidInputs(t *testing.T) {
	mix, err := NewMixture(FamilyPr, []Component[float64]{{190.6, 4.6e6, 0.011}}, nil)
	if err != nil {
		t.Fatal(err)
	}
	base := IdealGasCp[float64]{[]float64{30}, 300, 1e5, 0, 0}
	good := EnergyFlashInput[float64]{1e5, 0, 250, 400}
	for _, solve := range []func(*Mixture[float64], []float64, []IdealGasCp[float64], EnergyFlashInput[float64], []float64, []float64, []float64) (EnergyFlash[float64], error){PhFlash[float64], PsFlash[float64]} {
		check := func(cp []IdealGasCp[float64], in EnergyFlashInput[float64], z []float64, lengths [3]int, name string) {
			t.Helper()
			_, err := solve(mix, z, cp, in, make([]float64, lengths[0]), make([]float64, lengths[1]), make([]float64, lengths[2]))
			var bad *InvalidInputError
			if !errors.As(err, &bad) || bad.Name != name {
				t.Fatalf("want %s, got %v", name, err)
			}
		}
		cp := []IdealGasCp[float64]{base}
		lengths := [3]int{6, 1, 1}
		check(nil, good, []float64{1}, lengths, "ideal")
		for _, z := range [][]float64{nil, {0}, {-1}, {math.NaN()}, {math.Inf(1)}} {
			check(cp, good, z, lengths, "z")
		}
		for _, bad := range []float64{0, -1, math.NaN(), math.Inf(1)} {
			for _, field := range []string{"p", "t_min", "t_max", "t_ref", "p_ref"} {
				in, model := good, base
				switch field {
				case "p":
					in.P = bad
				case "t_min":
					in.TMin = bad
				case "t_max":
					in.TMax = bad
				case "t_ref":
					model.TRef = bad
				case "p_ref":
					model.PRef = bad
				}
				check([]IdealGasCp[float64]{model}, in, []float64{1}, lengths, field)
			}
		}
		energyCheckNonfinite(check, base, good, lengths)
		in := good
		in.Target = 1e20
		if _, err := solve(mix, []float64{1}, cp, in, make([]float64, 6), make([]float64, 1), make([]float64, 1)); !errors.Is(err, ErrNoValue) {
			t.Fatalf("unbracketed: %v", err)
		}
	}
}

func energyCheckNonfinite(check func([]IdealGasCp[float64], EnergyFlashInput[float64], []float64, [3]int, string), base IdealGasCp[float64], good EnergyFlashInput[float64], lengths [3]int) {
	cp := []IdealGasCp[float64]{base}
	for _, bad := range []float64{math.NaN(), math.Inf(1)} {
		for _, field := range []string{"target", "h_ref", "s_ref", "coefficients"} {
			in, model := good, base
			switch field {
			case "target":
				in.Target = bad
			case "h_ref":
				model.HRef = bad
			case "s_ref":
				model.SRef = bad
			case "coefficients":
				model.Coefficients = []float64{bad}
			}
			check([]IdealGasCp[float64]{model}, in, []float64{1}, lengths, field)
		}
	}

	model := base
	model.Coefficients = nil
	check([]IdealGasCp[float64]{model}, good, []float64{1}, lengths, "coefficients")
	for _, hi := range []float64{250, 249} {
		in := good
		in.TMax = hi
		check(cp, in, []float64{1}, lengths, "t_max")
	}
	for i, name := range []string{"work", "x", "y"} {
		short := lengths
		short[i]--
		check(cp, good, []float64{1}, short, name)
	}
}

// Given one active component, when its target is in the dome, then inactive caloric data cannot change the split.
func TestEnergyFlashInactiveComponent(t *testing.T) {
	comps := []Component[float64]{{425.125, 3.796e6, 0.201}, {190.6, 4.6e6, 0.011}}
	mix, err := NewMixture(FamilyPr, comps, nil)
	if err != nil {
		t.Fatal(err)
	}
	pure, err := NewMixture(FamilyPr, comps[1:], nil)
	if err != nil {
		t.Fatal(err)
	}
	sat, err := SaturationTemperature(FamilyPr, &comps[1], 1e6)
	if err != nil {
		t.Fatal(err)
	}
	roots, err := SaturationZ(FamilyPr, &comps[1], sat)
	if err != nil {
		t.Fatal(err)
	}
	base := IdealGasCp[float64]{[]float64{30}, sat, 1e6, 0, 0}
	inactive := base
	inactive.HRef, inactive.SRef = 1e20, -1e20
	for _, entropy := range []bool{false, true} {
		solve, residual := PhFlash[float64], ResidualEnthalpy[float64]
		if entropy {
			solve, residual = PsFlash[float64], ResidualEntropy[float64]
		}
		liquid, err := residual(pure, []float64{1}, sat, 1e6, roots[0], make([]float64, 6))
		if err != nil {
			t.Fatal(err)
		}
		vapor, err := residual(pure, []float64{1}, sat, 1e6, roots[1], make([]float64, 6))
		if err != nil {
			t.Fatal(err)
		}
		x, y := make([]float64, 2), make([]float64, 2)
		got, err := solve(mix, []float64{0, 4}, []IdealGasCp[float64]{inactive, base}, EnergyFlashInput[float64]{1e6, (liquid + vapor) / 2, sat * 0.95, sat * 1.05}, make([]float64, 12), x, y)
		if err != nil {
			t.Fatal(err)
		}
		energyClose(t, got.T, sat)
		energyClose(t, got.Flash.V, 0.5)
		if got.Flash.Iterations != 0 || x[0] != 0 || y[0] != 0 || x[1] != 1 || y[1] != 1 {
			t.Fatal("inactive component affected saturation split")
		}
	}
}
