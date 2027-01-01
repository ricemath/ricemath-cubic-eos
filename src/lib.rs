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
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! The core functions listed above are available at the crate root and through their
//! modules. `PLAN.md` in the repository describes the scope and validation routes.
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
//! The extension functions are module-only: they are not re-exported at the crate root.
//! Import them through their modules:
//!
//! - module [`fugacity`]: `tangent_plane_distance`, `stability_test` (Michelsen tangent
//!   plane distance), `saturation_pressure`, `saturation_z`, `saturation_temperature`
//!   (pure component), `bubble_pressure`, `dew_pressure` and `SATURATION_WORK` (mixture);
//! - module [`wilson`]: `wilson_bubble_pressure`, `wilson_dew_pressure`,
//!   `wilson_bubble_temperature`, `wilson_dew_temperature`, `wilson_vapor_fraction` and
//!   `wilson_flash` (Wilson K-value estimates);
//! - module [`flash_stable`]: `pt_flash_stable` (stability-screened, accelerated PT flash);
//! - module [`mixing`]: `mixture_d2a_dt2`;
//! - module [`mixing_ge`]: `KijModel`, `MixtureGe`, `vdw_asym_params`, `huron_vidal_params`,
//!   `wong_sandler_params`, `ln_phi_ge` (asymmetric and temperature-dependent `kij`, excess-Gibbs rules).
//!
//! ```
//! use ricemath_cubic_eos::fugacity::{
//!     SATURATION_WORK, bubble_pressure, dew_pressure, saturation_pressure, saturation_temperature,
//!     saturation_z, stability_test, tangent_plane_distance,
//! };
//! use ricemath_cubic_eos::mixing::mixture_d2a_dt2;
//! use ricemath_cubic_eos::wilson::{
//!     wilson_bubble_pressure, wilson_bubble_temperature, wilson_dew_pressure,
//!     wilson_dew_temperature, wilson_flash, wilson_vapor_fraction,
//! };
//! use ricemath_cubic_eos::{Component, Family};
//! let c = Component { tc: 190.6_f64, pc: 4.6e6, omega: 0.011 };
//! let p = saturation_pressure(Family::Pr, &c, 150.0).unwrap();
//! assert!(p > 0.0 && p < c.pc);
//! assert!(SATURATION_WORK > 0);
//! ```
//!
//! Units: SI. `T` in K, `P` in Pa, molar volume in m^3/mol, `a` in Pa m^6/mol^2, `b` in
//! m^3/mol, energies in J/mol, entropy in J/(mol K); the gas constant is
//! [`GAS_CONSTANT`]. Mole fractions are given as slices; a function uses `x_i / sum(x)`.
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing: a function
//! that needs scratch space takes a caller `work` slice. All transcendental math goes through
//! `libm`, so results are the same bits on every platform. The crate has two dependencies:
//! `libm` for the elementary functions, and `ricemath-core` for the measured-value and
//! fraction types used by the uncertain API.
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
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]
#![cfg_attr(not(feature = "std"), no_std)]

mod dual;
mod error;
mod float;

pub mod alpha;
pub mod batch;
pub mod envelope;
pub mod eos;
pub mod flash;
pub mod flash_energy;
pub mod flash_stable;
pub mod fugacity;
pub mod mixing;
pub mod mixing_ge;
mod number;
mod numeric_slope;
pub mod rachford_rice;
pub mod residual;
pub mod roots;
#[cfg(feature = "simd")]
#[cfg_attr(
    target_arch = "aarch64",
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;
pub mod uncertain;
pub mod volume;
pub mod wilson;

pub use eos::{Component, Family, GAS_CONSTANT, Phase, Reduced};
pub use error::Error;
pub use float::Float;
pub use mixing::{MIX_WORK, MixParams, Mixture};
pub use number::{ExactNumber, Fraction};

// Root-level re-exports of the release 0.1 core functions and result types. The extension
// functions (stability, saturation, Wilson bubble, dew and flash, `mixture_d2a_dt2`) stay
// module-only; see the crate docs.
pub use eos::{alpha, m_factor, omega_a, omega_b, pure_a, pure_b, pure_da_dt};
pub use flash::{FLASH_WORK, Flash, FlashPhase, pt_flash};
pub use fugacity::ln_phi;
pub use mixing::mixture_params;
pub use rachford_rice::{phase_compositions, rachford_rice};
pub use residual::{residual_enthalpy, residual_entropy, residual_gibbs};
pub use roots::{Roots, z_phase, z_roots};
pub use volume::{ln_phi_shift, pressure, translated_volume};
pub use wilson::{wilson_k, wilson_ln_k, wilson_pressure};

// Exact-number forms of the core functions that support generated adapters.
pub use eos::{alpha_ratio, m_factor_ratio, pure_a_ratio, pure_da_dt_ratio};
pub use rachford_rice::rachford_rice_ratio;
pub use roots::z_roots_ratio;
pub use volume::{ln_phi_shift_ratio, translated_volume_ratio};
pub use wilson::{wilson_k_ratio, wilson_ln_k_ratio, wilson_pressure_ratio};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_ne!(super::VERSION, "");
    }
}
