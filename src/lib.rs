//! Cubic equations of state for `f32` and `f64`.
//!
//! Release 0.1 holds the van der Waals, Soave-Redlich-Kwong (SRK), Peng-Robinson (PR) and
//! Peng-Robinson 1978 (PR78) equations, the van der Waals one-fluid mixing rules with binary
//! interaction parameters, the stable roots of the cubic in `Z` with the choice of the
//! liquid, vapor or stable root, the fugacity coefficients, the residual enthalpy, entropy
//! and Gibbs energy, the pressure from the volume and the volume translation (Peneloux
//! form), the Wilson K values, the Rachford-Rice equation and a PT flash by successive
//! substitution. Every function is generic over the sealed trait [`Float`] and returns a
//! value or an [`Error`].
//!
//! The core functions listed above are available at the crate root and through their
//! modules. The extended functions are available only through their modules:
//! [`fugacity`] (`tangent_plane_distance`, `stability_test`, the saturation and
//! bubble/dew pressure functions) and [`wilson`] (the Wilson bubble, dew and flash
//! estimates). `PLAN.md` in the repository describes the scope and validation routes.
//!
//! ```
//! use ricemath_cubic_eos::fugacity::{stability_test, tangent_plane_distance};
//! use ricemath_cubic_eos::wilson::{wilson_bubble_pressure, wilson_flash};
//! ```
//!
//! Precision rule (owner decision D45): a published coefficient formula (the `m(omega)`
//! polynomials of [`eos`] and the Wilson factor `5.373 (1 + omega)` of [`wilson`]) is
//! computed in `f64` and rounded once to `T`; constants are `f64` values rounded once to
//! `T`. Every other step of every function, including the iterative algorithms, uses the
//! caller precision `T`. Each module doc states the rule for its functions.
//!
//! Crate-root imports cover the phase and flash APIs:
//!
//! ```
//! use ricemath_cubic_eos::{
//!     z_roots, z_phase, Roots, ln_phi, residual_gibbs, pressure, translated_volume,
//!     rachford_rice, phase_compositions, wilson_k, pt_flash, Flash, FlashPhase, FLASH_WORK,
//! };
//! assert_eq!(FLASH_WORK, 6);
//! ```
//!
//! Units: SI. `T` in K, `P` in Pa, molar volume in m^3/mol, `a` in Pa m^6/mol^2, `b` in
//! m^3/mol, energies in J/mol, entropy in J/(mol K); the gas constant is
//! [`GAS_CONSTANT`]. Mole fractions are given as slices; a function uses `x_i / sum(x)`.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing: a function
//! that needs scratch space takes a caller `work` slice. All transcendental math goes through
//! `libm`, so results are the same bits on every platform.
//!
//! ```
//! use ricemath_cubic_eos::{Component, Family, Mixture, mixture_params, MIX_WORK};
//! let comps = [
//!     Component { tc: 190.564_f64, pc: 4.5992e6, omega: 0.011_42 },
//!     Component { tc: 425.125, pc: 3.796e6, omega: 0.201 },
//! ];
//! let mix = Mixture::new(Family::Pr, &comps, &[]).unwrap();
//! let mut work = [0.0; 2 * MIX_WORK];
//! let p = mixture_params(&mix, &[0.4, 0.6], 300.0, &mut work).unwrap();
//! let r = p.reduced(300.0, 5e6); // A and B of the cubic in Z
//! assert!(r.a > 0.0 && r.b > 0.0 && p.da_dt < 0.0);
//! ```
#![forbid(unsafe_code)]
#![cfg_attr(not(feature = "std"), no_std)]

mod error;
mod float;

pub mod eos;
pub mod flash;
pub mod fugacity;
pub mod mixing;
pub mod rachford_rice;
pub mod residual;
pub mod roots;
pub mod volume;
pub mod wilson;

pub use eos::{Component, Family, GAS_CONSTANT, Phase, Reduced};
pub use error::Error;
pub use float::Float;
pub use mixing::{MIX_WORK, MixParams, Mixture};

// Root-level re-exports of the release 0.1 functions and result types.
pub use eos::{alpha, m_factor, omega_a, omega_b, pure_a, pure_b, pure_da_dt};
pub use flash::{FLASH_WORK, Flash, FlashPhase, pt_flash};
pub use fugacity::ln_phi;
pub use mixing::mixture_params;
pub use rachford_rice::{phase_compositions, rachford_rice};
pub use residual::{residual_enthalpy, residual_entropy, residual_gibbs};
pub use roots::{Roots, z_phase, z_roots};
pub use volume::{ln_phi_shift, pressure, translated_volume};
pub use wilson::{wilson_k, wilson_ln_k, wilson_pressure};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}
