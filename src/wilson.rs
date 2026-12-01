//! The Wilson estimate of K values, the start of the flash.
//!
//! Status: planned. Row `WILSON-K-VALUES` writes this module and its test file
//! `tests/wilson.rs`, and sets `status: implemented` in the spec file named below. Nothing
//! else is in this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes). `t` in K, `p` in Pa.
//!
//! ```text
//! pub fn wilson_k<T: Float>(comp: &Component<T>, t: T, p: T) -> Result<T, Error>
//! pub fn wilson_ln_k<T: Float>(comp: &Component<T>, t: T, p: T) -> Result<T, Error>
//! pub fn wilson_pressure<T: Float>(comp: &Component<T>, t: T) -> Result<T, Error>
//! ```
//!
//! | Spec | Functions | Fixture (arguments; output) |
//! |---|---|---|
//! | `spec/wilson.yaml` | `wilson_k`, `wilson_ln_k`, `wilson_pressure` | `wilson_k (tc, pc, omega, t, p)`, `wilson_ln_k (tc, pc, omega, t, p)`, `wilson_pressure (tc, pc, omega, t)` |
//!
//! Input rules (checked first, in the order of the signature): the component by
//! `crate::eos::check_component` (names `tc`, `pc`, `omega`); `t`, `p` finite and `> 0`.
//! A result that is not finite is `Error::NoValue` (`crate::error::value`).
//!
//! Method (keep it and its order of operations: the tolerance factors of the fixture rows were
//! measured for it with a float mirror, `tools/oracle/mirror.py`). Constants are
//! `T::from_f64` of the decimal literals:
//!
//! ```text
//! e = (5.373 (1 + omega)) (1 - tc / t)
//! wilson_k = (pc / p) exp(e);  wilson_ln_k = ln(pc / p) + e;  wilson_pressure = pc exp(e)
//! ```
//!
//! `wilson_pressure` is the pressure at which the Wilson K is 1 (an estimate of the vapor
//! pressure).
