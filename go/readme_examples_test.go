package cubiceos_test

import (
	"bytes"
	"fmt"
	"io"
	"os"
	"testing"

	cubiceos "ricemath.com/cubic-eos"
)

// readmeExamples holds the examples of go/README.md. Each body between the docs:begin and docs:end
// markers is the Go block of one function section, and its printed output is the text block after it.
func readmeExamples() map[string]func() {
	check := func(err error) {
		if err != nil {
			panic(err)
		}
	}
	comp := cubiceos.Component[float64]{Tc: 190.564, Pc: 4599200, Omega: 0.01142}
	comps := []cubiceos.Component[float64]{comp, {Tc: 305.322, Pc: 4872200, Omega: 0.0995}}
	mix, err := cubiceos.NewMixture(cubiceos.FamilyPr, comps, nil)
	check(err)
	x, w, k := []float64{0.7, 0.3}, []float64{0.6, 0.4}, []float64{2.5, 0.3}
	t, p := 150.0, 1.0e6
	work := make([]float64, 64)
	xo, yo, out, kw := make([]float64, 2), make([]float64, 2), make([]float64, 2), make([]float64, 2)
	params, err := cubiceos.MixtureParams(mix, x, t, work)
	check(err)
	red := params.Reduced(t, p)
	zl, err := cubiceos.ZPhase(cubiceos.FamilyPr, red.A, red.B, cubiceos.PhaseLiquid)
	check(err)
	return mergeEnv(&readmeEnv{check, comp, comps, mix, x, w, k, t, p, work, xo, yo, out, kw, params, red, zl})
}

// mergeEnv builds the four parts of the examples from one environment.
func mergeEnv(e *readmeEnv) map[string]func() {
	return mergeExamples(readmeExamples0(e), readmeExamples1(e), readmeExamples2(e), readmeExamples3(e), readmeEnergyExamples(e))
}

// mergeExamples joins the parts of the examples into one map.
func mergeExamples(parts ...map[string]func()) map[string]func() {
	all := map[string]func(){}
	for _, part := range parts {
		for key, run := range part {
			all[key] = run
		}
	}
	return all
}

type readmeEnv struct {
	check                 func(error)
	comp                  cubiceos.Component[float64]
	comps                 []cubiceos.Component[float64]
	mix                   *cubiceos.Mixture[float64]
	x, w, k               []float64
	t, p                  float64
	work, xo, yo, out, kw []float64
	params                cubiceos.MixParams[float64]
	red                   cubiceos.Reduced[float64]
	zl                    float64
}

// readmeExamples0 holds a part of the examples.
func readmeExamples0(e *readmeEnv) map[string]func() {
	check := e.check
	comp := e.comp
	comps := e.comps
	mix := e.mix
	return map[string]func(){
		"omega_a": func() {
			// docs:begin omega_a
			fmt.Printf("%.6g\n", cubiceos.OmegaA[float64](cubiceos.FamilyPr))
			// docs:end
		},
		"omega_b": func() {
			// docs:begin omega_b
			fmt.Printf("%.6g\n", cubiceos.OmegaB[float64](cubiceos.FamilyPr))
			// docs:end
		},
		"m_factor": func() {
			// docs:begin m_factor
			v, err := cubiceos.MFactor(cubiceos.FamilyPr, 0.01142)
			check(err)
			fmt.Printf("%.6g\n", v)
			// docs:end
		},
		"alpha": func() {
			// docs:begin alpha
			v, err := cubiceos.Alpha(cubiceos.FamilyPr, 0.01142, 0.8)
			check(err)
			fmt.Printf("%.6g\n", v)
			// docs:end
		},
		"pure_a": func() {
			// docs:begin pure_a
			v, err := cubiceos.PureA(cubiceos.FamilyPr, &comp, 150.0)
			check(err)
			fmt.Printf("%.6g\n", v)
			// docs:end
		},
		"pure_da_dt": func() {
			// docs:begin pure_da_dt
			v, err := cubiceos.PureDaDt(cubiceos.FamilyPr, &comp, 150.0)
			check(err)
			fmt.Printf("%.6g\n", v)
			// docs:end
		},
		"pure_b": func() {
			// docs:begin pure_b
			v, err := cubiceos.PureB(cubiceos.FamilyPr, &comp)
			check(err)
			fmt.Printf("%.6g\n", v)
			// docs:end
		},
		"new": func() {
			// docs:begin new
			m, err := cubiceos.NewMixture(cubiceos.FamilyPr, comps, []float64{0, 0.01, 0.01, 0})
			check(err)
			fmt.Println(m.Count(), m.Kij(0, 1))
			// docs:end
		},
		"family": func() {
			// docs:begin family
			fmt.Println(mix.Family())
			// docs:end
		},
		"components": func() {
			// docs:begin components
			fmt.Println(len(mix.Components()))
			// docs:end
		},
		"count": func() {
			// docs:begin count
			fmt.Println(mix.Count())
			// docs:end
		},
		"kij": func() {
			// docs:begin kij
			fmt.Println(mix.Kij(0, 1))
			// docs:end
		},
	}
}

// readmeExamples1 holds a part of the examples.
func readmeExamples1(e *readmeEnv) map[string]func() {
	check := e.check
	mix := e.mix
	x := e.x
	t := e.t
	p := e.p
	work := e.work
	out := e.out
	params := e.params
	red := e.red
	zl := e.zl
	return map[string]func(){
		"mixture_params": func() {
			// docs:begin mixture_params
			m, err := cubiceos.MixtureParams(mix, x, t, work)
			check(err)
			fmt.Printf("%.6g %.6g %.6g\n", m.A, m.B, m.DaDt)
			// docs:end
		},
		"mixture_d2a_dt2": func() {
			// docs:begin mixture_d2a_dt2
			v, err := cubiceos.MixtureD2aDt2(mix, x, t, work)
			check(err)
			fmt.Printf("%.6g\n", v)
			// docs:end
		},
		"reduced": func() {
			// docs:begin reduced
			r := params.Reduced(t, p)
			fmt.Printf("%.6g %.6g\n", r.A, r.B)
			// docs:end
		},
		"log_term": func() {
			// docs:begin log_term
			fmt.Printf("%.6g\n", red.LogTerm(cubiceos.FamilyPr, zl))
			// docs:end
		},
		"ln_z_minus_b": func() {
			// docs:begin ln_z_minus_b
			fmt.Printf("%.6g\n", red.LnZMinusB(zl))
			// docs:end
		},
		"z_roots": func() {
			// docs:begin z_roots
			r, err := cubiceos.ZRoots(cubiceos.FamilyPr, red.A, red.B)
			check(err)
			fmt.Printf("%d %.6g\n", r.Count, r.Z[:r.Count])
			// docs:end
		},
		"z_phase": func() {
			// docs:begin z_phase
			v, err := cubiceos.ZPhase(cubiceos.FamilyPr, red.A, red.B, cubiceos.PhaseVapor)
			check(err)
			fmt.Printf("%.6g\n", v)
			// docs:end
		},
		"pressure": func() {
			// docs:begin pressure
			v, err := cubiceos.Pressure(mix, x, t, 1.0e-4, work)
			check(err)
			fmt.Printf("%.6g\n", v)
			// docs:end
		},
		"translated_volume": func() {
			// docs:begin translated_volume
			v, err := cubiceos.TranslatedVolume(x, []float64{1e-6, 2e-6}, 5.0e-5)
			check(err)
			fmt.Printf("%.6g\n", v)
			// docs:end
		},
		"ln_phi_shift": func() {
			// docs:begin ln_phi_shift
			v, err := cubiceos.LnPhiShift(1e-6, t, p)
			check(err)
			fmt.Printf("%.6g\n", v)
			// docs:end
		},
		"ln_phi": func() {
			// docs:begin ln_phi
			err := cubiceos.LnPhi(mix, x, t, p, zl, work, out)
			check(err)
			fmt.Printf("%.6g %.6g\n", out[0], out[1])
			// docs:end
		},
		"residual_enthalpy": func() {
			// docs:begin residual_enthalpy
			v, err := cubiceos.ResidualEnthalpy(mix, x, t, p, zl, work)
			check(err)
			fmt.Printf("%.6g\n", v)
			// docs:end
		},
	}
}

// readmeExamples2 holds a part of the examples.
func readmeExamples2(e *readmeEnv) map[string]func() {
	check := e.check
	comp := e.comp
	comps := e.comps
	mix := e.mix
	x := e.x
	k := e.k
	t := e.t
	p := e.p
	work := e.work
	xo := e.xo
	yo := e.yo
	kw := e.kw
	zl := e.zl
	return map[string]func(){
		"residual_entropy": func() {
			// docs:begin residual_entropy
			v, err := cubiceos.ResidualEntropy(mix, x, t, p, zl, work)
			check(err)
			fmt.Printf("%.6g\n", v)
			// docs:end
		},
		"residual_gibbs": func() {
			// docs:begin residual_gibbs
			v, err := cubiceos.ResidualGibbs(mix, x, t, p, zl, work)
			check(err)
			fmt.Printf("%.6g\n", v)
			// docs:end
		},
		"rachford_rice": func() {
			// docs:begin rachford_rice
			v, err := cubiceos.RachfordRice(x, k)
			check(err)
			fmt.Printf("%.6g\n", v)
			// docs:end
		},
		"phase_compositions": func() {
			// docs:begin phase_compositions
			err := cubiceos.PhaseCompositions(x, k, 0.3, xo, yo)
			check(err)
			fmt.Printf("%.6g %.6g %.6g %.6g\n", xo[0], xo[1], yo[0], yo[1])
			// docs:end
		},
		"wilson_k": func() {
			// docs:begin wilson_k
			v, err := cubiceos.WilsonK(&comp, t, p)
			check(err)
			fmt.Printf("%.6g\n", v)
			// docs:end
		},
		"wilson_ln_k": func() {
			// docs:begin wilson_ln_k
			v, err := cubiceos.WilsonLnK(&comp, t, p)
			check(err)
			fmt.Printf("%.6g\n", v)
			// docs:end
		},
		"wilson_pressure": func() {
			// docs:begin wilson_pressure
			v, err := cubiceos.WilsonPressure(&comp, t)
			check(err)
			fmt.Printf("%.6g\n", v)
			// docs:end
		},
		"wilson_bubble_pressure": func() {
			// docs:begin wilson_bubble_pressure
			v, err := cubiceos.WilsonBubblePressure(comps, x, t)
			check(err)
			fmt.Printf("%.6g\n", v)
			// docs:end
		},
		"wilson_dew_pressure": func() {
			// docs:begin wilson_dew_pressure
			v, err := cubiceos.WilsonDewPressure(comps, x, t)
			check(err)
			fmt.Printf("%.6g\n", v)
			// docs:end
		},
		"wilson_bubble_temperature": func() {
			// docs:begin wilson_bubble_temperature
			v, err := cubiceos.WilsonBubbleTemperature(comps, x, p)
			check(err)
			fmt.Printf("%.6g\n", v)
			// docs:end
		},
		"wilson_dew_temperature": func() {
			// docs:begin wilson_dew_temperature
			v, err := cubiceos.WilsonDewTemperature(comps, x, p)
			check(err)
			fmt.Printf("%.6g\n", v)
			// docs:end
		},
		"wilson_vapor_fraction": func() {
			// docs:begin wilson_vapor_fraction
			v, err := cubiceos.WilsonVaporFraction(comps, x, t, p, kw)
			check(err)
			fmt.Printf("%.6g\n", v)
			// docs:end
		},
	}
}

// readmeExamples3 holds a part of the examples.
func readmeExamples3(e *readmeEnv) map[string]func() {
	check := e.check
	comp := e.comp
	comps := e.comps
	mix := e.mix
	x := e.x
	w := e.w
	t := e.t
	p := e.p
	work := e.work
	xo := e.xo
	yo := e.yo
	out := e.out
	kw := e.kw
	return map[string]func(){
		"wilson_flash": func() {
			// docs:begin wilson_flash
			v, err := cubiceos.WilsonFlash(comps, x, t, p, kw, xo, yo)
			check(err)
			fmt.Printf("%.6g %.6g\n", v, xo[0])
			// docs:end
		},
		"pt_flash": func() {
			// docs:begin pt_flash
			f, err := cubiceos.PtFlash(mix, x, t, p, work, xo, yo)
			check(err)
			fmt.Printf("%d %.6g %.6g %.6g %d\n", f.Phase, f.V, f.ZLiquid, f.ZVapor, f.Iterations)
			// docs:end
		},
		"pt_flash_stable": func() {
			// docs:begin pt_flash_stable
			f, err := cubiceos.PtFlashStable(mix, x, t, p, work, xo, yo)
			check(err)
			fmt.Printf("%d %.6g %.6g %.6g %d\n", f.Phase, f.V, f.ZLiquid, f.ZVapor, f.Iterations)
			// docs:end
		},
		"kij_value": func() {
			// docs:begin kij_value
			v, err := cubiceos.KijValue(2, []float64{0, 0.1, 0.1, 0}, []float64{0, 1e-4, 1e-4, 0}, nil, 0, 1, 300)
			check(err)
			fmt.Printf("%.6g\n", v)
			// docs:end
		},
		"ge_params": func() {
			// docs:begin ge_params
			model, err := cubiceos.NewKijModel(2, []float64{0, 0.03, 0.01, 0}, nil, nil)
			check(err)
			v, err := cubiceos.GeParams(cubiceos.GeVdwAsym, cubiceos.FamilyPr, comps, model, x, t, 0, nil)
			check(err)
			fmt.Printf("%.6g %.6g\n", v.A, v.B)
			// docs:end
		},
		"tangent_plane_distance": func() {
			// docs:begin tangent_plane_distance
			v, err := cubiceos.TangentPlaneDistance(mix, x, w, t, p, work)
			check(err)
			fmt.Printf("%.6g\n", v)
			// docs:end
		},
		"stability_test": func() {
			// docs:begin stability_test
			v, err := cubiceos.StabilityTest(mix, x, t, p, work, out)
			check(err)
			fmt.Printf("%.6g\n", v)
			// docs:end
		},
		"saturation_pressure": func() {
			// docs:begin saturation_pressure
			v, err := cubiceos.SaturationPressure(cubiceos.FamilyPr, &comp, t)
			check(err)
			fmt.Printf("%.6g\n", v)
			// docs:end
		},
		"saturation_z": func() {
			// docs:begin saturation_z
			v, err := cubiceos.SaturationZ(cubiceos.FamilyPr, &comp, t)
			check(err)
			fmt.Printf("%.6g %.6g\n", v[0], v[1])
			// docs:end
		},
		"saturation_temperature": func() {
			// docs:begin saturation_temperature
			v, err := cubiceos.SaturationTemperature(cubiceos.FamilyPr, &comp, p)
			check(err)
			fmt.Printf("%.6g\n", v)
			// docs:end
		},
		"bubble_pressure": func() {
			// docs:begin bubble_pressure
			v, err := cubiceos.BubblePressure(mix, x, 170.0, work, yo)
			check(err)
			fmt.Printf("%.6g\n", v)
			// docs:end
		},
		"dew_pressure": func() {
			// docs:begin dew_pressure
			v, err := cubiceos.DewPressure(mix, x, 170.0, work, xo)
			check(err)
			fmt.Printf("%.6g\n", v)
			// docs:end
		},
	}
}

// runReadmeExample runs one example and returns what it prints.
func runReadmeExample(t *testing.T, run func()) string {
	t.Helper()
	old := os.Stdout
	reader, writer, err := os.Pipe()
	if err != nil {
		t.Fatal(err)
	}
	os.Stdout = writer
	func() {
		defer func() { os.Stdout = old }()
		run()
	}()
	if err := writer.Close(); err != nil {
		t.Fatal(err)
	}
	var buf bytes.Buffer
	if _, err := io.Copy(&buf, reader); err != nil {
		t.Fatal(err)
	}
	return buf.String()
}

func readmeEnergyExamples(e *readmeEnv) map[string]func() {
	check, mix, x, work, xo, yo := e.check, e.mix, e.x, e.work, e.xo, e.yo
	return map[string]func(){
		"ph_flash": func() {
			// docs:begin ph_flash
			cp := []cubiceos.IdealGasCp[float64]{
				{Coefficients: []float64{30}, TRef: 300, PRef: 1e5},
				{Coefficients: []float64{35}, TRef: 300, PRef: 1e5},
			}
			result, err := cubiceos.PhFlash(mix, x, cp,
				cubiceos.EnergyFlashInput[float64]{P: 1e5, Target: 0, TMin: 280, TMax: 340}, work, xo, yo)
			check(err)
			fmt.Printf("%.3f K %s\n", result.T, result.Flash.Phase)
			// docs:end
		},
		"ps_flash": func() {
			// docs:begin ps_flash
			cp := []cubiceos.IdealGasCp[float64]{
				{Coefficients: []float64{30}, TRef: 300, PRef: 1e5},
				{Coefficients: []float64{35}, TRef: 300, PRef: 1e5},
			}
			result, err := cubiceos.PsFlash(mix, x, cp,
				cubiceos.EnergyFlashInput[float64]{P: 1e5, Target: 0, TMin: 220, TMax: 340}, work, xo, yo)
			check(err)
			fmt.Printf("%.3f K %s\n", result.T, result.Flash.Phase)
			// docs:end
		},
	}
}
