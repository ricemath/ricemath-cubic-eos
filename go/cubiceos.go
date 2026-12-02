// Package cubiceos provides cubic equations of state, porting the Rust crate
// ricemath-cubic-eos in this repository. Units are SI: temperature in K, pressure
// in Pa, molar volume and b in m^3/mol, a in Pa m^6/mol^2, energies in J/mol,
// and entropy in J/(mol K). Mole fractions are normalized by their sum.
package cubiceos

// Version is the version of the Rust crate ported by this package.
const Version = "0.1.0"

// Float is a supported floating-point type, including user-defined types.
type Float interface{ ~float32 | ~float64 }
