package cubiceos_test

import (
	"errors"
	"fmt"
	"math"

	cubiceos "github.com/ricemath/ricemath-cubic-eos-rust/go"
)

func ExampleOmegaA() {
	// docs:start
	a := cubiceos.OmegaA[float64](cubiceos.FamilyVanDerWaals)
	fmt.Printf("omega_a %.10g\n", a)
	// docs:end

	// Output:
	// omega_a 0.421875
}

func ExampleMixtureParams() {
	comps := []cubiceos.Component[float64]{{Tc: 190.56399536132812, Pc: 4599200.0, Omega: 0.011420000344514847}}
	mix, err := cubiceos.NewMixture(cubiceos.FamilyVanDerWaals, comps, nil)
	if err != nil {
		panic(err)
	}
	params, err := cubiceos.MixtureParams(mix, []float64{1.0}, 200.0, make([]float64, 3*mix.Count()))
	if err != nil {
		panic(err)
	}
	fmt.Printf("mixture_params %.10g %.10g %.10g\n", params.A, params.B, params.DaDt)
	// Output:
	// mixture_params 0.2302775308 4.306284832e-05 0
}

func ExampleResidualEnthalpy() {
	comps := []cubiceos.Component[float64]{{Tc: 190.56399536132812, Pc: 4599200.0, Omega: 0.011420000344514847}}
	mix, err := cubiceos.NewMixture(cubiceos.FamilyVanDerWaals, comps, nil)
	if err != nil {
		panic(err)
	}
	h, err := cubiceos.ResidualEnthalpy(mix, []float64{1.0}, 150.0, 1000000.0, 0.05348397149100162, make([]float64, 3*mix.Count()))
	if err != nil {
		panic(err)
	}
	fmt.Printf("residual_enthalpy %.10g J/mol\n", h)
	// Output:
	// residual_enthalpy -4632.717672 J/mol
}

func ExampleWilsonK() {
	comp := cubiceos.Component[float64]{Tc: 190.564, Pc: 4599200.0, Omega: 0.01142}
	k, err := cubiceos.WilsonK(&comp, 114.3384, 1000.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("wilson_k %.10g\n", k)
	// Output:
	// wilson_k 122.8213935
}

func Example_errors() {
	// docs:start
	_, err := cubiceos.MFactor(cubiceos.FamilyVanDerWaals, math.NaN())
	fmt.Printf("invalid input: %t\n", errors.Is(err, cubiceos.ErrInvalidInput))
	var detail *cubiceos.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("argument: %s\nreason: %s\n", detail.Name, detail.Reason)
	}
	fmt.Printf("error: %v\n", err)
	// docs:end

	// Output:
	// invalid input: true
	// argument: omega
	// reason: must be finite and in [-1, 3]
	// error: invalid input omega: must be finite and in [-1, 3]
}
