package cubiceos_test

import (
	"fmt"

	cubiceos "ricemath.com/cubic-eos"
)

func readmeExpansion(e *readmeEnv) map[string]func() {
	check, comp, comps, mix, x, work, out := e.check, e.comp, e.comps, e.mix, e.x, e.work, e.out
	form := cubiceos.AlphaForm[float64]{Kind: cubiceos.AlphaRk1949}
	forms := []cubiceos.AlphaForm[float64]{form, form}
	cond := cubiceos.Conditions[float64]{T: 300, P: 1e5, Phase: cubiceos.PhaseVapor}
	return map[string]func(){
		"alpha_derivs": func() {
			// docs:begin alpha_derivs
			d, err := cubiceos.AlphaDerivs(form, comp.Tc, comp.Tc)
			check(err)
			fmt.Printf("%.6g\n", d.Value)
			// docs:end
		},
		"pure_a_derivs": func() {
			// docs:begin pure_a_derivs
			d, err := cubiceos.PureADerivs(cubiceos.FamilyPr, form, &comp, 300.0)
			check(err)
			fmt.Printf("%.6g\n", d.Value)
			// docs:end
		},
		"pressure_alpha": func() {
			// docs:begin pressure_alpha
			v, err := cubiceos.PressureAlpha(cubiceos.FamilyPr, form, &comp, 300.0, 1e-3)
			check(err)
			fmt.Printf("%.6g\n", v)
			// docs:end
		},
		"z_alpha": func() {
			// docs:begin z_alpha
			v, err := cubiceos.ZAlpha(cubiceos.FamilyPr, form, &comp, 300.0, 1e5, cubiceos.PhaseVapor)
			check(err)
			fmt.Printf("%.6g\n", v)
			// docs:end
		},
		"ln_phi_alpha": func() {
			// docs:begin ln_phi_alpha
			v, err := cubiceos.LnPhiAlpha(cubiceos.FamilyPr, form, &comp, 300.0, 1e5, cubiceos.PhaseVapor)
			check(err)
			fmt.Printf("%.6g %.6g\n", v.LnPhi, v.Z)
			// docs:end
		},
		"mixture_pressure_alpha": func() {
			// docs:begin mixture_pressure_alpha
			v, err := cubiceos.MixturePressureAlpha(mix, forms, x, 300.0, 1e-3, work)
			check(err)
			fmt.Printf("%.6g\n", v)
			// docs:end
		},
		"mixture_z_alpha": func() {
			// docs:begin mixture_z_alpha
			v, err := cubiceos.MixtureZAlpha(mix, forms, x, cond, work)
			check(err)
			fmt.Printf("%.6g\n", v)
			// docs:end
		},
		"mixture_ln_phi_alpha": func() {
			// docs:begin mixture_ln_phi_alpha
			z, err := cubiceos.MixtureLnPhiAlpha(mix, forms, x, cond, work, out)
			check(err)
			fmt.Printf("%.6g %.6g %.6g\n", z, out[0], out[1])
			// docs:end
		},
	}
}

func readmeMixingExpansion(e *readmeEnv) map[string]func() {
	check, comps, x, work, out := e.check, e.comps, e.x, e.work, e.out
	kij, err := cubiceos.NewKijModel[float64](2, nil, nil, nil)
	check(err)
	gm, err := cubiceos.NewMixtureGe(cubiceos.FamilyPr, comps, kij)
	check(err)
	return map[string]func(){
		"kij_model": func() {
			// docs:begin kij_model
			k, err := cubiceos.NewKijModel(2, []float64{0, .03, .01, 0}, nil, nil)
			check(err)
			fmt.Printf("%.6g\n", k.Value(0, 1, 300))
			// docs:end
		},
		"mixture_ge": func() {
			// docs:begin mixture_ge
			m, err := cubiceos.NewMixtureGe(cubiceos.FamilyPr, comps, kij)
			check(err)
			fmt.Printf("%d %v\n", m.Count(), m.Family())
			// docs:end
		},
		"value": func() {
			// docs:begin value
			fmt.Printf("%.6g\n", kij.Value(0, 1, 300))
			// docs:end
		},
		"vdw_asym_params": func() {
			// docs:begin vdw_asym_params
			v, err := cubiceos.VdwAsymParams(gm, x, 300.0, work)
			check(err)
			fmt.Printf("%.6g %.6g\n", v.A, v.B)
			// docs:end
		},
		"huron_vidal_params": func() {
			// docs:begin huron_vidal_params
			v, err := cubiceos.HuronVidalParams(gm, x, 300.0, 0.0, []float64{0, 0}, work)
			check(err)
			fmt.Printf("%.6g %.6g\n", v.A, v.B)
			// docs:end
		},
		"wong_sandler_params": func() {
			// docs:begin wong_sandler_params
			v, err := cubiceos.WongSandlerParams(gm, x, 300.0, 0.0, []float64{0, 0}, work)
			check(err)
			fmt.Printf("%.6g %.6g\n", v.A, v.B)
			// docs:end
		},
		"ln_phi_ge": func() {
			// docs:begin ln_phi_ge
			v, err := cubiceos.VdwAsymParams(gm, x, 300.0, work)
			check(err)
			r := v.Reduced(300, 1e5)
			z, err := cubiceos.ZPhase(gm.Family(), r.A, r.B, cubiceos.PhaseVapor)
			check(err)
			check(cubiceos.LnPhiGe(gm, v, 300.0, 1e5, z, work, out))
			fmt.Printf("%.6g %.6g\n", out[0], out[1])
			// docs:end
		},
	}
}
