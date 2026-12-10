// Package cubiceos calculates cubic equations of state for pure fluids and
// mixtures. It is a port of the Rust crate ricemath-cubic-eos.
//
// The package is pure Go. It uses the standard library only, needs no cgo and
// has no other module. The families are van der Waals, SRK, Peng-Robinson and
// Peng-Robinson 1978. The functions give mixture parameters, compressibility
// roots, fugacity coefficients, residual properties, saturation points,
// stability tests, Wilson estimates and pressure-temperature flashes.
//
// Units are SI: temperature in K, pressure in Pa, molar volume and b in
// m^3/mol, a in Pa m^6/mol^2, energies in J/mol and entropy in J/(mol K).
// Mole fractions are normalized by their sum.
//
// # Types
//
// [Float] is the set of supported floating-point types: float32 and float64,
// and defined types with those underlying types. [Family] and [Phase] select
// the equation and the root. [Component] holds the constants of one component.
// [Mixture] holds borrowed components and interactions. [Roots], [MixParams]
// and [Flash] hold results.
//
// # Errors
//
// A function that can fail returns an error. The sentinels are
// [ErrInvalidInput], [ErrNoValue] and [ErrNoConvergence]. Use errors.Is to
// check a category. Use errors.As with [InvalidInputError], [NoValueError] or
// [NoConvergenceError] to read the detail. Check the error before the result.
//
// # Examples
//
// See the runnable examples in this package, for example [ExampleOmegaA], and
// the file README.md in the module folder.
package cubiceos
