//! Stateless C interface of `ricemath-cubic-eos`: no allocation, no stored state.
//!
//! A function that computes returns 0, or `kind + 256 * (position + 1)`, where `position` is
//! the 0-based place of the argument in the C parameter list, or the kind alone when no
//! argument applies. Outputs change only on success.
#![cfg_attr(not(feature = "std"), no_std)]
use core::ffi::c_char;
use ricemath_cubic_eos::{
    Component, Error, Family, Flash, FlashPhase, Float, MixParams, Mixture, Phase, Reduced, Roots,
    eos, mixing, roots, volume, wilson,
};

mod energy_envelope;
#[rustfmt::skip]
mod number_forms;
pub use number_forms::*;
/// Uncertainty propagation exports.
pub mod propagate;

// The core functions return errors and do not panic. A static library is the last Rust artifact of a firmware image, so it must hold the handler. Firmware links one Rust static library only.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
/// No error.
pub const RM_CUBICEOS_OK: i32 = 0;
/// An argument is not valid.
pub const RM_CUBICEOS_INVALID_INPUT: i32 = 1;
/// The arguments are valid, but there is no value.
pub const RM_CUBICEOS_NO_VALUE: i32 = 2;
/// An iteration did not converge.
pub const RM_CUBICEOS_NO_CONVERGENCE: i32 = 3;
/// A pointer argument is null.
pub const RM_CUBICEOS_NULL_POINTER: i32 = 4;
/// The core panicked (only with `std`).
pub const RM_CUBICEOS_PANIC: i32 = 5;
/// An error that this version does not know.
pub const RM_CUBICEOS_UNKNOWN_ERROR: i32 = 6;
/// Family code of van der Waals.
pub const RM_CUBICEOS_FAMILY_VAN_DER_WAALS: i32 = 0;
/// Family code of Soave-Redlich-Kwong.
pub const RM_CUBICEOS_FAMILY_SRK: i32 = 1;
/// Family code of Peng-Robinson.
pub const RM_CUBICEOS_FAMILY_PR: i32 = 2;
/// Family code of Peng-Robinson 1978.
pub const RM_CUBICEOS_FAMILY_PR78: i32 = 3;
/// A pure component: the fields and units of the core `Component`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmCubiceosComponent<T> {
    /// The critical temperature in K.
    pub tc: T,
    /// The critical pressure in Pa.
    pub pc: T,
    /// The acentric factor.
    pub omega: T,
}
/// Liquid phase code.
pub const RM_CUBICEOS_PHASE_LIQUID: i32 = 0;
/// Vapor phase code.
pub const RM_CUBICEOS_PHASE_VAPOR: i32 = 1;
/// Stable phase code.
pub const RM_CUBICEOS_PHASE_STABLE: i32 = 2;
/// Maximum number of components accepted by the C mixture interface.
pub const RM_CUBICEOS_MAX_COMPONENTS: usize = 64;
/// Scratch entries per component for mixture parameters.
pub const RM_CUBICEOS_MIX_WORK: usize = ricemath_cubic_eos::MIX_WORK;
/// Molar gas constant in J/(mol K).
pub const RM_CUBICEOS_GAS_CONSTANT: f64 = ricemath_cubic_eos::GAS_CONSTANT;
/// Borrowed C mixture inputs; components and interactions remain caller-owned.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmCubiceosMixture<T> {
    /// Pointer to the component array (non-null even when empty).
    pub comps: *const RmCubiceosComponent<T>,
    /// Number of components, at most `RM_CUBICEOS_MAX_COMPONENTS`.
    pub comps_len: usize,
    /// Row-major `n * n` interaction entries; null is allowed only when the length is zero.
    pub kij: *const T,
    /// Number of interaction entries (zero means no interactions).
    pub kij_len: usize,
    /// EOS family code, 0 through 3.
    pub family: i32,
}
/// Mixture parameters in SI units, as in the core `MixParams`.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmCubiceosMixParams<T> {
    /// Attraction parameter in Pa m^6/mol^2.
    pub a: T,
    /// Co-volume in m^3/mol.
    pub b: T,
    /// Temperature derivative of attraction in Pa m^6/(mol^2 K).
    pub da_dt: T,
}
/// Dimensionless reduced parameters.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmCubiceosReducedValues<T> {
    /// Reduced attraction `A`.
    pub a: T,
    /// Reduced co-volume `B`.
    pub b: T,
}
/// The real roots greater than `B`, ascending; unused entries are zero.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmCubiceosRoots<T> {
    /// Number of valid roots.
    pub count: usize,
    /// Three root slots.
    pub z: [T; 3],
}
/// Liquid flash result.
pub const RM_CUBICEOS_FLASH_LIQUID: i32 = 0;
/// Vapor flash result.
pub const RM_CUBICEOS_FLASH_VAPOR: i32 = 1;
/// Two-phase flash result.
pub const RM_CUBICEOS_FLASH_TWO_PHASE: i32 = 2;
/// Trivial single-phase flash result.
pub const RM_CUBICEOS_FLASH_SINGLE: i32 = 3;
/// A flash phase unknown to this interface.
pub const RM_CUBICEOS_FLASH_UNKNOWN: i32 = -1;
/// Flash result with dimensionless vapor fraction and compressibility factors.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmCubiceosFlash<T> {
    /// Vapor fraction; NaN for a trivial solution.
    pub v: T,
    /// Liquid root, or stable feed root for a single phase.
    pub z_liquid: T,
    /// Vapor root, or stable feed root for a single phase.
    pub z_vapor: T,
    /// Flash classification code.
    pub phase: i32,
    /// Number of substitution steps.
    pub iterations: u32,
}
/// Converts a core flash classification to its C code.
#[must_use]
#[rustfmt::skip]
pub fn flash_phase_code(p: FlashPhase) -> i32 {
    match p { FlashPhase::Liquid => RM_CUBICEOS_FLASH_LIQUID, FlashPhase::Vapor => RM_CUBICEOS_FLASH_VAPOR, FlashPhase::TwoPhase => RM_CUBICEOS_FLASH_TWO_PHASE, FlashPhase::Single => RM_CUBICEOS_FLASH_SINGLE, _ => RM_CUBICEOS_FLASH_UNKNOWN }
}
/// Copies a core flash result to its C representation.
#[must_use]
#[rustfmt::skip]
pub fn flash_of<T: Float>(f: &Flash<T>) -> RmCubiceosFlash<T> { RmCubiceosFlash { v: f.v, z_liquid: f.z_liquid, z_vapor: f.z_vapor, phase: flash_phase_code(f.phase), iterations: f.iterations } }
/// Bubble branch code of the envelope options.
pub const RM_CUBICEOS_ENVELOPE_BUBBLE: i32 = 0;
/// Dew branch code of the envelope options.
pub const RM_CUBICEOS_ENVELOPE_DEW: i32 = 1;
/// Largest number of envelope points one call stages.
pub const RM_CUBICEOS_ENVELOPE_MAX_POINTS: usize = 1024;
/// Largest number of incipient composition entries one call stages.
pub const RM_CUBICEOS_ENVELOPE_MAX_INCIPIENT: usize = 8192;
/// The expected integer is present in an error detail.
pub const RM_CUBICEOS_DETAIL_EXPECTED: u32 = 1;
/// The found integer is present in an error detail.
pub const RM_CUBICEOS_DETAIL_FOUND: u32 = 2;
/// The index is present in an error detail.
pub const RM_CUBICEOS_DETAIL_INDEX: u32 = 4;
/// The expected real value is present in an error detail.
pub const RM_CUBICEOS_DETAIL_EXPECTED_VALUE: u32 = 8;
/// The found real value is present in an error detail.
pub const RM_CUBICEOS_DETAIL_FOUND_VALUE: u32 = 16;
/// Caller-owned error detail shared by f64 and f32 calls. Numbers are valid only when
/// their corresponding `set` bit is present; otherwise they are zero.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmCubiceosErrorDetail {
    /// The return code of the call, including its C argument position.
    pub code: i32,
    /// The mask of valid numeric fields (currently always zero).
    pub set: u32,
    /// The expected integer, if present.
    pub expected: u64,
    /// The found integer, if present.
    pub found: u64,
    /// The index, if present.
    pub index: u64,
    /// The expected real value, if present.
    pub expected_value: f64,
    /// The found real value, if present.
    pub found_value: f64,
    /// The original core field name, as a null-terminated UTF-8 string.
    pub field: [c_char; 32],
    /// The reason, as a null-terminated UTF-8 string.
    pub reason: [c_char; 128],
}
const EMPTY_DETAIL: RmCubiceosErrorDetail = RmCubiceosErrorDetail {
    code: 0,
    set: 0,
    expected: 0,
    found: 0,
    index: 0,
    expected_value: 0.0,
    found_value: 0.0,
    field: [0; 32],
    reason: [0; 128],
};
/// A small internal description of a failed C call, without allocation.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}
impl Fault {
    /// Makes a fully initialized detail with null-terminated UTF-8 text.
    #[must_use]
    pub fn detail(&self) -> RmCubiceosErrorDetail {
        let mut d = EMPTY_DETAIL;
        d.code = self.code;
        copy_text(&mut d.field, self.field);
        copy_text(&mut d.reason, self.reason);
        d
    }
}
fn copy_text(dst: &mut [c_char], src: &str) {
    let mut end = src.len().min(dst.len().saturating_sub(1));
    while !src.is_char_boundary(end) {
        end -= 1;
    }
    for (d, b) in dst.iter_mut().zip(src.bytes().take(end)) {
        *d = c_char::from_ne_bytes([b]);
    }
}
/// Maps a core error to its C argument code and original core field and reason.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } | Error::NoConvergence { reason } => ("", *reason),
        _ => ("", ""),
    };
    Fault {
        code: error_code(e, inputs),
        field,
        reason,
    }
}
// Only exports call this with a nullable, valid, nonoverlapping caller-owned pointer.
fn finish(result: Result<(), Fault>, detail: *mut RmCubiceosErrorDetail) -> i32 {
    let d = result.map_or_else(|f| f.detail(), |()| EMPTY_DETAIL);
    if !detail.is_null() {
        // SAFETY: the export contract guarantees validity and exclusive access for this write.
        unsafe { detail.write(d) };
    }
    d.code
}
/// The family of a C code (0 to 3), or `None`.
#[must_use]
#[rustfmt::skip]
pub fn family(code: i32) -> Option<Family> {
    match code {
        RM_CUBICEOS_FAMILY_VAN_DER_WAALS => Some(Family::VanDerWaals), RM_CUBICEOS_FAMILY_SRK => Some(Family::Srk),
        RM_CUBICEOS_FAMILY_PR => Some(Family::Pr), RM_CUBICEOS_FAMILY_PR78 => Some(Family::Pr78), _ => None,
    }
}
/// The core component of a C component (the core functions check the fields).
#[must_use]
pub fn component<T: Float>(c: &RmCubiceosComponent<T>) -> Component<T> {
    Component {
        tc: c.tc,
        pc: c.pc,
        omega: c.omega,
    }
}

/// The phase of a C code (0 to 2), or `None`.
#[must_use]
#[rustfmt::skip]
pub fn phase(code: i32) -> Option<Phase> {
    match code { RM_CUBICEOS_PHASE_LIQUID => Some(Phase::Liquid), RM_CUBICEOS_PHASE_VAPOR => Some(Phase::Vapor), RM_CUBICEOS_PHASE_STABLE => Some(Phase::Stable), _ => None }
}
/// Copies core mixture parameters to their C representation.
#[must_use]
#[rustfmt::skip]
pub fn mix_params_of<T: Float>(p: &MixParams<T>) -> RmCubiceosMixParams<T> { RmCubiceosMixParams { a: p.a, b: p.b, da_dt: p.da_dt } }
/// Copies C mixture parameters to their unchecked core representation.
#[must_use]
#[rustfmt::skip]
pub fn mix_params_from<T: Float>(p: &RmCubiceosMixParams<T>) -> MixParams<T> { MixParams { a: p.a, b: p.b, da_dt: p.da_dt } }
/// Copies reduced core parameters to their C representation.
#[must_use]
#[rustfmt::skip]
pub fn reduced_of<T: Float>(p: &Reduced<T>) -> RmCubiceosReducedValues<T> { RmCubiceosReducedValues { a: p.a, b: p.b } }
/// Copies core roots to their C representation.
#[must_use]
#[rustfmt::skip]
pub fn roots_of<T: Float>(r: &Roots<T>) -> RmCubiceosRoots<T> { RmCubiceosRoots { count: r.count, z: r.z } }

fn pack(kind: i32, position: Option<usize>) -> i32 {
    position
        .and_then(|p| i32::try_from(p).ok())
        .map_or(kind, |p| kind + 256 * (p + 1))
}

fn position(inputs: &[&str], name: &str) -> Option<usize> {
    inputs.iter().position(|i| *i == name)
}
/// The code of a core error; `inputs` are the C parameter names.
#[must_use]
pub fn error_code(e: &Error, inputs: &[&str]) -> i32 {
    let (kind, name) = match e {
        Error::InvalidInput { name, .. } => (RM_CUBICEOS_INVALID_INPUT, Some(*name)),
        Error::NoValue { .. } => (RM_CUBICEOS_NO_VALUE, None),
        Error::NoConvergence { .. } => (RM_CUBICEOS_NO_CONVERGENCE, None),
        _ => (RM_CUBICEOS_UNKNOWN_ERROR, None),
    };
    let place = name.and_then(|n| {
        position(inputs, n).or_else(|| {
            let owners: &[&str] = match n {
                "tc" | "pc" | "omega" => &["comp", "mixture"],
                "comps" | "kij" | "family" => &["mixture"],
                _ => &[],
            };
            owners.iter().find_map(|o| position(inputs, o))
        })
    });
    pack(kind, place)
}
/// Why an adapter gave no value: a core error, or a kind at the C parameter of this name.
enum Fail {
    Core(Error),
    At(i32, &'static str, &'static str),
}

impl From<Error> for Fail {
    fn from(e: Error) -> Self {
        Self::Core(e)
    }
}

fn run<F: FnOnce() -> Result<(), Fail>>(names: &[&str], f: F) -> Result<(), Fault> {
    #[cfg(feature = "std")]
    let Ok(done) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)) else {
        return Err(Fault {
            code: RM_CUBICEOS_PANIC,
            field: "",
            reason: "the library had an internal error",
        });
    };
    #[cfg(not(feature = "std"))]
    let done = f();
    match done {
        Ok(()) => Ok(()),
        Err(Fail::Core(e)) => Err(fault_of(&e, names)),
        Err(Fail::At(kind, name, reason)) => {
            let mut f = fault_of(&Error::InvalidInput { name, reason }, names);
            f.code += kind - RM_CUBICEOS_INVALID_INPUT;
            Err(f)
        }
    }
}

fn fam(code: i32) -> Result<Family, Fail> {
    family(code).ok_or(Fail::At(
        RM_CUBICEOS_INVALID_INPUT,
        "family",
        "the code is not 0, 1, 2 or 3",
    ))
}
#[rustfmt::skip]
macro_rules! ty {
    (size, $t:ty) => { usize };
    (code, $t:ty) => { i32 };
    (real, $t:ty) => { $t };
    (in_real, $t:ty) => { *const $t };
    (out_real, $t:ty) => { *mut $t };
    (in_component, $t:ty) => { *const RmCubiceosComponent<$t> };
    (in_mixture, $t:ty) => { *const RmCubiceosMixture<$t> };
    (in_mix_params, $t:ty) => { *const RmCubiceosMixParams<$t> };
    (out_mix_params, $t:ty) => { *mut RmCubiceosMixParams<$t> };
    (out_reduced, $t:ty) => { *mut RmCubiceosReducedValues<$t> };
    (out_flash, $t:ty) => { *mut RmCubiceosFlash<$t> };
    (out_roots, $t:ty) => { *mut RmCubiceosRoots<$t> };
    (in_components, $t:ty) => { *const RmCubiceosComponent<$t> };
    (out_pair, $t:ty) => { *mut $t };
    (out_size, $t:ty) => { *mut usize };
}
#[rustfmt::skip]
macro_rules! is_null {
    (in_real, $a:ident) => { $a.is_null() };
    (out_real, $a:ident) => { $a.is_null() };
    (in_component, $a:ident) => { $a.is_null() };
    (in_mixture, $a:ident) => { $a.is_null() };
    (in_mix_params, $a:ident) => { $a.is_null() };
    (out_mix_params, $a:ident) => { $a.is_null() };
    (out_reduced, $a:ident) => { $a.is_null() };
    (out_flash, $a:ident) => { $a.is_null() };
    (out_roots, $a:ident) => { $a.is_null() };
    (in_components, $a:ident) => { $a.is_null() };
    (out_pair, $a:ident) => { $a.is_null() };
    (out_size, $a:ident) => { $a.is_null() };
    ($k:ident, $a:ident) => { false };
}

macro_rules! export {
    (@call a_pt_flash, $t:ty, $m:expr, $z:expr, $nz:expr, $temp:expr, $p:expr, $x:expr, $y:expr, $n:expr, $out:expr) => {
        a_pt_flash::<$t>($m, ($z, $nz), $temp, $p, ($x, $y, $n), $out)
    };
    (@call a_pt_flash_stable, $t:ty, $m:expr, $z:expr, $nz:expr, $temp:expr, $p:expr, $x:expr, $y:expr, $n:expr, $out:expr) => {
        a_pt_flash_stable::<$t>($m, ($z, $nz), $temp, $p, ($x, $y, $n), $out)
    };
    (@call a_wilson_vapor_fraction, $t:ty, $c:expr, $nc:expr, $z:expr, $nz:expr, $temp:expr, $p:expr, $k:expr, $nk:expr, $out:expr) => {
        a_wilson_vapor_fraction::<$t>(($c, $nc), ($z, $nz), $temp, $p, ($k, $nk), $out)
    };
    (@call a_wilson_flash, $t:ty, $c:expr, $nc:expr, $z:expr, $nz:expr, $temp:expr, $p:expr, $k:expr, $x:expr, $y:expr, $n:expr, $out:expr) => {
        a_wilson_flash::<$t>(($c, $nc), ($z, $nz), $temp, $p, ($k, $x, $y, $n), $out)
    };
    (@call a_alpha_derivs, $t:ty, $fo:expr, $f1:expr, $f2:expr, $f3:expr, $tc:expr, $temp:expr, $out:expr) => {
        a_alpha_derivs::<$t>(($fo, $f1, $f2, $f3), $tc, $temp, $out)
    };
    (@call a_pure_a_derivs, $t:ty, $fa:expr, $fo:expr, $f1:expr, $f2:expr, $f3:expr, $c:expr, $temp:expr, $out:expr) => {
        a_pure_a_derivs::<$t>($fa, ($fo, $f1, $f2, $f3), $c, $temp, $out)
    };
    (@call a_pressure_alpha, $t:ty, $fa:expr, $fo:expr, $f1:expr, $f2:expr, $f3:expr, $c:expr, $temp:expr, $v:expr, $out:expr) => {
        a_pressure_alpha::<$t>($fa, ($fo, $f1, $f2, $f3), $c, ($temp, $v), $out)
    };
    (@call a_z_alpha, $t:ty, $fa:expr, $fo:expr, $f1:expr, $f2:expr, $f3:expr, $c:expr, $temp:expr, $p:expr, $ph:expr, $out:expr) => {
        a_z_alpha::<$t>($fa, ($fo, $f1, $f2, $f3), $c, ($temp, $p, $ph), $out)
    };
    (@call a_ln_phi_alpha, $t:ty, $fa:expr, $fo:expr, $f1:expr, $f2:expr, $f3:expr, $c:expr, $temp:expr, $p:expr, $ph:expr, $out:expr) => {
        a_ln_phi_alpha::<$t>($fa, ($fo, $f1, $f2, $f3), $c, ($temp, $p, $ph), $out)
    };
    (@call a_mixture_z_alpha, $t:ty, $m:expr, $fs:expr, $nf:expr, $x:expr, $nx:expr, $temp:expr, $p:expr, $ph:expr, $out:expr) => {
        a_mixture_z_alpha::<$t>($m, ($fs, $nf), ($x, $nx), ($temp, $p, $ph), $out)
    };
    (@call a_mixture_ln_phi_alpha, $t:ty, $m:expr, $fs:expr, $nf:expr, $x:expr, $nx:expr, $temp:expr, $p:expr, $ph:expr, $out:expr, $no:expr) => {
        a_mixture_ln_phi_alpha::<$t>($m, ($fs, $nf), ($x, $nx), ($temp, $p, $ph), ($out, $no))
    };
    (@call a_ge_params, $t:ty, $me:expr, $fa:expr, $c:expr, $nc:expr, $ka:expr, $kb:expr, $kc:expr, $nk:expr, $x:expr, $nx:expr, $temp:expr, $ge:expr, $lg:expr, $nlg:expr, $out:expr) => {
        a_ge_params::<$t>(($me, $fa), ($c, $nc), ($ka, $kb, $kc, $nk), ($x, $nx), $temp, ($ge, $lg, $nlg), $out)
    };
    (@call a_ge_ln_phi, $t:ty, $me:expr, $fa:expr, $c:expr, $nc:expr, $ka:expr, $kb:expr, $kc:expr, $nk:expr, $x:expr, $nx:expr, $temp:expr, $p:expr, $ph:expr, $ge:expr, $lg:expr, $nlg:expr, $out:expr, $no:expr) => {
        a_ge_ln_phi::<$t>(($me, $fa), ($c, $nc), ($ka, $kb, $kc, $nk), ($x, $nx), ($temp, $p, $ph), ($ge, $lg, $nlg), ($out, $no))
    };
    (@call a_kij_value, $t:ty, $n:expr, $ka:expr, $kb:expr, $kc:expr, $nk:expr, $i:expr, $j:expr, $temp:expr, $out:expr) => {
        a_kij_value::<$t>($n, ($ka, $kb, $kc, $nk), ($i, $j), $temp, $out)
    };
    (@call a_ph_flash, $t:ty, $m:expr, $z:expr, $nz:expr, $c:expr, $nc:expr, $r:expr, $nr:expr, $p:expr, $g:expr, $lo:expr, $hi:expr, $x:expr, $y:expr, $n:expr, $to:expr, $out:expr) => {
        a_ph_flash::<$t>($m, ($z, $nz), (($c, $nc), ($r, $nr)), ($p, $g, $lo, $hi), ($x, $y, $n), ($to, $out))
    };
    (@call a_ps_flash, $t:ty, $m:expr, $z:expr, $nz:expr, $c:expr, $nc:expr, $r:expr, $nr:expr, $p:expr, $g:expr, $lo:expr, $hi:expr, $x:expr, $y:expr, $n:expr, $to:expr, $out:expr) => {
        a_ps_flash::<$t>($m, ($z, $nz), (($c, $nc), ($r, $nr)), ($p, $g, $lo, $hi), ($x, $y, $n), ($to, $out))
    };
    (@call a_critical_point, $t:ty, $m:expr, $z:expr, $nz:expr, $out:expr) => {
        a_critical_point::<$t>($m, ($z, $nz), $out)
    };
    (@call a_critical_point_from, $t:ty, $m:expr, $z:expr, $nz:expr, $tg:expr, $vg:expr, $out:expr) => {
        a_critical_point_from::<$t>($m, ($z, $nz), ($tg, $vg), $out)
    };
    (@call a_phase_envelope, $t:ty, $m:expr, $z:expr, $nz:expr, $temp:expr, $pt:expr, $npt:expr, $inc:expr, $ninc:expr, $sz:expr) => {
        a_phase_envelope::<$t>($m, ($z, $nz), $temp, ($pt, $npt), ($inc, $ninc), $sz)
    };
    (@call a_phase_envelope_with_options, $t:ty, $m:expr, $z:expr, $nz:expr, $temp:expr, $br:expr, $st:expr, $np:expr, $pt:expr, $npt:expr, $inc:expr, $ninc:expr, $sz:expr) => {
        a_phase_envelope_with_options::<$t>($m, ($z, $nz), $temp, ($br, $st, $np), ($pt, $npt), ($inc, $ninc), $sz)
    };
    (@call a_full_phase_envelope, $t:ty, $m:expr, $z:expr, $nz:expr, $temp:expr, $st:expr, $np:expr, $pt:expr, $npt:expr, $inc:expr, $ninc:expr, $sz:expr, $re:expr) => {
        a_full_phase_envelope::<$t>($m, ($z, $nz), $temp, ($st, $np), ($pt, $npt), ($inc, $ninc), ($sz, $re))
    };
    (@call $ad:ident, $t:ty, $($a:expr),*) => { $ad::<$t>($($a),*) };
    ($doc:literal, $n64:ident, $n32:ident, $ad:ident, ($($a:ident: $k:ident),*)) => {
        export!(@one $doc, $n64, $ad, f64, ($($a: $k),*));
        export!(@one $doc, $n32, $ad, f32, ($($a: $k),*));
    };
    (@one $doc:literal, $name:ident, $ad:ident, $t:ty, ($($a:ident: $k:ident),*)) => {
        #[doc = $doc]
        ///
        /// # Safety
        ///
        /// Each pointer is null or valid for the read or write of its type; a slice pointer is
        /// valid for the length that follows it. A null pointer gives `null_pointer`.
        /// Mixture descriptors contain arrays valid for their stated lengths when read;
        /// only an empty `kij` array may have a null pointer.
        /// `detail` is null, or aligned and valid for a write of one struct, and does not
        /// overlap another argument (not checked); each call in progress uses its own struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($a: ty!($k, $t),)* detail: *mut RmCubiceosErrorDetail) -> i32 {
            let names: &[&str] = &[$(stringify!($a)),*];
            let result = run(names, || {
                $(
                    if is_null!($k, $a) {
                        return Err(Fail::At(RM_CUBICEOS_NULL_POINTER, stringify!($a), "the pointer is null"));
                    }
                )*
                // SAFETY: each pointer is non-null here; the caller guarantees its validity.
                unsafe { export!(@call $ad, $t, $($a),*) }
            });
            finish(result, detail)
        }
    };
}

// C group: fugacity, stability, residual properties and flash
export!("Writes the core `ln_phi` result on success.", rm_cubiceos_ln_phi, rm_cubiceos_ln_phi_f32, a_ln_phi, (mixture: in_mixture, x: in_real, x_len: size, t: real, p: real, z: real, out: out_real, out_len: size));
export!("Writes the core `residual_enthalpy` result on success.", rm_cubiceos_residual_enthalpy, rm_cubiceos_residual_enthalpy_f32, a_residual_enthalpy, (mixture: in_mixture, x: in_real, x_len: size, t: real, p: real, z: real, out: out_real));
export!("Writes the core `residual_entropy` result on success.", rm_cubiceos_residual_entropy, rm_cubiceos_residual_entropy_f32, a_residual_entropy, (mixture: in_mixture, x: in_real, x_len: size, t: real, p: real, z: real, out: out_real));
export!("Writes the core `residual_gibbs` result on success.", rm_cubiceos_residual_gibbs, rm_cubiceos_residual_gibbs_f32, a_residual_gibbs, (mixture: in_mixture, x: in_real, x_len: size, t: real, p: real, z: real, out: out_real));
export!("Writes the core `pressure` result on success.", rm_cubiceos_pressure, rm_cubiceos_pressure_f32, a_pressure, (mixture: in_mixture, x: in_real, x_len: size, t: real, v: real, out: out_real));
export!("Writes the core `phase_compositions` result on success.", rm_cubiceos_phase_compositions, rm_cubiceos_phase_compositions_f32, a_phase_compositions, (z: in_real, z_len: size, k: in_real, k_len: size, v: real, x: out_real, y: out_real, xy_len: size));
export!("Writes the core `tangent_plane_distance` result on success.", rm_cubiceos_tangent_plane_distance, rm_cubiceos_tangent_plane_distance_f32, a_tangent_plane_distance, (mixture: in_mixture, z: in_real, z_len: size, w: in_real, w_len: size, t: real, p: real, out: out_real));
export!("Writes the core `stability_test` result on success.", rm_cubiceos_stability_test, rm_cubiceos_stability_test_f32, a_stability_test, (mixture: in_mixture, z: in_real, z_len: size, t: real, p: real, out: out_real, out_len: size, tm: out_real));
export!("Writes the core `pt_flash` result on success.", rm_cubiceos_pt_flash, rm_cubiceos_pt_flash_f32, a_pt_flash, (mixture: in_mixture, z: in_real, z_len: size, t: real, p: real, x: out_real, y: out_real, xy_len: size, out: out_flash));
export!("Writes the core `pt_flash_stable` result on success.", rm_cubiceos_pt_flash_stable, rm_cubiceos_pt_flash_stable_f32, a_pt_flash_stable, (mixture: in_mixture, z: in_real, z_len: size, t: real, p: real, x: out_real, y: out_real, xy_len: size, out: out_flash));

// C group: alpha functions (Redlich-Kwong 1949, Twu, Mathias-Copeman) and excess-Gibbs mixing rules
// form: 0 Redlich-Kwong 1949 (f1 to f3 unused), 1 Twu (L, M, N), 2 Mathias-Copeman (c1, c2, c3).
// forms arrays hold 4 reals per component: form code, f1, f2, f3. method: 0 van der Waals asymmetric, 1 Huron-Vidal, 2 Wong-Sandler.
export!("Writes alpha, d alpha/dT and d2 alpha/dT2 (three values) of a form.", rm_cubiceos_alpha_derivs, rm_cubiceos_alpha_derivs_f32, a_alpha_derivs, (form: code, f1: real, f2: real, f3: real, tc: real, t: real, out: out_real));
export!("Writes a(T), da/dT and d2a/dT2 (three values) of a component with the chosen alpha form.", rm_cubiceos_pure_a_derivs, rm_cubiceos_pure_a_derivs_f32, a_pure_a_derivs, (family: code, form: code, f1: real, f2: real, f3: real, comp: in_component, t: real, out: out_real));
export!("Writes the pressure of a component with the chosen alpha form.", rm_cubiceos_pressure_alpha, rm_cubiceos_pressure_alpha_f32, a_pressure_alpha, (family: code, form: code, f1: real, f2: real, f3: real, comp: in_component, t: real, v: real, out: out_real));
export!("Writes the compressibility factor of a component with the chosen alpha form.", rm_cubiceos_z_alpha, rm_cubiceos_z_alpha_f32, a_z_alpha, (family: code, form: code, f1: real, f2: real, f3: real, comp: in_component, t: real, p: real, phase: code, out: out_real));
export!("Writes the ln fugacity coefficient and the compressibility factor (two values) of a component with the chosen alpha form.", rm_cubiceos_ln_phi_alpha, rm_cubiceos_ln_phi_alpha_f32, a_ln_phi_alpha, (family: code, form: code, f1: real, f2: real, f3: real, comp: in_component, t: real, p: real, phase: code, out: out_real));
export!("Writes the mixture pressure with one alpha form per component (`forms_len` is 4 per component).", rm_cubiceos_mixture_pressure_alpha, rm_cubiceos_mixture_pressure_alpha_f32, a_mixture_pressure_alpha, (mixture: in_mixture, forms: in_real, forms_len: size, x: in_real, x_len: size, t: real, v: real, out: out_real));
export!("Writes the mixture compressibility factor with one alpha form per component.", rm_cubiceos_mixture_z_alpha, rm_cubiceos_mixture_z_alpha_f32, a_mixture_z_alpha, (mixture: in_mixture, forms: in_real, forms_len: size, x: in_real, x_len: size, t: real, p: real, phase: code, out: out_real));
export!("Writes the ln fugacity coefficients (one per component) and then Z (`out_len` at least n + 1) with one alpha form per component.", rm_cubiceos_mixture_ln_phi_alpha, rm_cubiceos_mixture_ln_phi_alpha_f32, a_mixture_ln_phi_alpha, (mixture: in_mixture, forms: in_real, forms_len: size, x: in_real, x_len: size, t: real, p: real, phase: code, out: out_real, out_len: size));
export!("Writes a and b (two values) of an excess-Gibbs mixing rule; ka, kb and kc are n*n arrays of kij = A + B t + C / t.", rm_cubiceos_ge_params, rm_cubiceos_ge_params_f32, a_ge_params, (method: code, family: code, comps: in_components, comps_len: size, ka: in_real, kb: in_real, kc: in_real, k_len: size, x: in_real, x_len: size, t: real, ge: real, ln_gamma: in_real, ln_gamma_len: size, out: out_real));
export!("Writes the ln fugacity coefficients (one per component) of an excess-Gibbs mixing rule.", rm_cubiceos_ge_ln_phi, rm_cubiceos_ge_ln_phi_f32, a_ge_ln_phi, (method: code, family: code, comps: in_components, comps_len: size, ka: in_real, kb: in_real, kc: in_real, k_len: size, x: in_real, x_len: size, t: real, p: real, phase: code, ge: real, ln_gamma: in_real, ln_gamma_len: size, out: out_real, out_len: size));
export!("Writes the kij of the pair (i, j) at t for the model kij = A + B t + C / t.", rm_cubiceos_kij_value, rm_cubiceos_kij_value_f32, a_kij_value, (n: size, ka: in_real, kb: in_real, kc: in_real, k_len: size, i: size, j: size, t: real, out: out_real));

// C group: mixture parameters, roots and vapor fraction
export!("Checks the mixture inputs.", rm_cubiceos_mixture_check, rm_cubiceos_mixture_check_f32, a_mixture_check, (mixture: in_mixture));
export!("Writes mixture parameters and scratch entries on success.", rm_cubiceos_mixture_params, rm_cubiceos_mixture_params_f32, a_mixture_params, (mixture: in_mixture, x: in_real, x_len: size, t: real, work: out_real, work_len: size, out: out_mix_params));
export!("Writes reduced parameters without core validation.", rm_cubiceos_reduced, rm_cubiceos_reduced_f32, a_reduced, (params: in_mix_params, t: real, p: real, out: out_reduced));
export!("Writes the real roots greater than B.", rm_cubiceos_z_roots, rm_cubiceos_z_roots_f32, a_z_roots, (family: code, a: real, b: real, out: out_roots));
export!("Writes the root of the selected phase.", rm_cubiceos_z_phase, rm_cubiceos_z_phase_f32, a_z_phase, (family: code, a: real, b: real, phase: code, out: out_real));
export!("Writes the unconstrained Rachford-Rice vapor fraction.", rm_cubiceos_rachford_rice, rm_cubiceos_rachford_rice_f32, a_rachford_rice, (z: in_real, z_len: size, k: in_real, k_len: size, out: out_real));
// C group: pure-component parameters
export!("Writes `omega_a` of a family.", rm_cubiceos_omega_a, rm_cubiceos_omega_a_f32, a_omega_a, (family: code, out: out_real));
export!("Writes `omega_b` of a family.", rm_cubiceos_omega_b, rm_cubiceos_omega_b_f32, a_omega_b, (family: code, out: out_real));
export!("Writes the `m` factor of a family.", rm_cubiceos_m_factor, rm_cubiceos_m_factor_f32, a_m_factor, (family: code, omega: real, out: out_real));
export!("Writes `alpha` of a family.", rm_cubiceos_alpha, rm_cubiceos_alpha_f32, a_alpha, (family: code, omega: real, tr: real, out: out_real));
export!("Writes the energy parameter `a(T)` of a component.", rm_cubiceos_pure_a, rm_cubiceos_pure_a_f32, a_pure_a, (family: code, comp: in_component, t: real, out: out_real));
export!("Writes `da/dT` of a component.", rm_cubiceos_pure_da_dt, rm_cubiceos_pure_da_dt_f32, a_pure_da_dt, (family: code, comp: in_component, t: real, out: out_real));
export!("Writes the co-volume `b` of a component.", rm_cubiceos_pure_b, rm_cubiceos_pure_b_f32, a_pure_b, (family: code, comp: in_component, out: out_real));
// C group: Wilson K values
export!("Writes the Wilson K value.", rm_cubiceos_wilson_k, rm_cubiceos_wilson_k_f32, a_wilson_k, (comp: in_component, t: real, p: real, out: out_real));
export!("Writes the logarithm of the Wilson K value.", rm_cubiceos_wilson_ln_k, rm_cubiceos_wilson_ln_k_f32, a_wilson_ln_k, (comp: in_component, t: real, p: real, out: out_real));
export!("Writes the pressure at which the Wilson K value is 1.", rm_cubiceos_wilson_pressure, rm_cubiceos_wilson_pressure_f32, a_wilson_pressure, (comp: in_component, t: real, out: out_real));
// C group: volume shift
export!("Writes the translated volume.", rm_cubiceos_translated_volume, rm_cubiceos_translated_volume_f32, a_translated_volume, (x: in_real, x_len: size, c: in_real, c_len: size, v: real, out: out_real));
export!("Writes the shift of the logarithm of the fugacity coefficient.", rm_cubiceos_ln_phi_shift, rm_cubiceos_ln_phi_shift_f32, a_ln_phi_shift, (c: real, t: real, p: real, out: out_real));
export!("Writes the second temperature derivative of the mixture energy parameter on success.", rm_cubiceos_mixture_d2a_dt2, rm_cubiceos_mixture_d2a_dt2_f32, a_mixture_d2a_dt2, (mixture: in_mixture, x: in_real, x_len: size, t: real, work: out_real, work_len: size, out: out_real));
export!("Writes the Wilson bubble pressure.", rm_cubiceos_wilson_bubble_pressure, rm_cubiceos_wilson_bubble_pressure_f32, a_wilson_bubble_pressure, (comps: in_components, comps_len: size, x: in_real, x_len: size, t: real, out: out_real));
export!("Writes the Wilson dew pressure.", rm_cubiceos_wilson_dew_pressure, rm_cubiceos_wilson_dew_pressure_f32, a_wilson_dew_pressure, (comps: in_components, comps_len: size, y: in_real, y_len: size, t: real, out: out_real));
export!("Writes the Wilson bubble temperature.", rm_cubiceos_wilson_bubble_temperature, rm_cubiceos_wilson_bubble_temperature_f32, a_wilson_bubble_temperature, (comps: in_components, comps_len: size, x: in_real, x_len: size, p: real, out: out_real));
export!("Writes the Wilson dew temperature.", rm_cubiceos_wilson_dew_temperature, rm_cubiceos_wilson_dew_temperature_f32, a_wilson_dew_temperature, (comps: in_components, comps_len: size, y: in_real, y_len: size, p: real, out: out_real));
export!("Writes the Wilson vapor fraction and the K values.", rm_cubiceos_wilson_vapor_fraction, rm_cubiceos_wilson_vapor_fraction_f32, a_wilson_vapor_fraction, (comps: in_components, comps_len: size, z: in_real, z_len: size, t: real, p: real, k: out_real, k_len: size, out: out_real));
export!("Writes the Wilson flash vapor fraction, the K values and both compositions; k, x and y share the length `xyk_len`.", rm_cubiceos_wilson_flash, rm_cubiceos_wilson_flash_f32, a_wilson_flash, (comps: in_components, comps_len: size, z: in_real, z_len: size, t: real, p: real, k: out_real, x: out_real, y: out_real, xyk_len: size, out: out_real));
export!("Writes the saturation pressure of a component.", rm_cubiceos_saturation_pressure, rm_cubiceos_saturation_pressure_f32, a_saturation_pressure, (family: code, comp: in_component, t: real, out: out_real));
export!("Writes the liquid and vapor roots at saturation: `out_pair` holds two values.", rm_cubiceos_saturation_z, rm_cubiceos_saturation_z_f32, a_saturation_z, (family: code, comp: in_component, t: real, out: out_pair));
export!("Writes the saturation temperature of a component.", rm_cubiceos_saturation_temperature, rm_cubiceos_saturation_temperature_f32, a_saturation_temperature, (family: code, comp: in_component, p: real, out: out_real));
export!("Writes the bubble pressure and the incipient vapor composition.", rm_cubiceos_bubble_pressure, rm_cubiceos_bubble_pressure_f32, a_bubble_pressure, (mixture: in_mixture, x: in_real, x_len: size, t: real, y: out_real, y_len: size, out: out_real));
export!("Writes the dew pressure and the incipient liquid composition.", rm_cubiceos_dew_pressure, rm_cubiceos_dew_pressure_f32, a_dew_pressure, (mixture: in_mixture, y: in_real, y_len: size, t: real, x: out_real, x_len: size, out: out_real));

// C group: PH and PS flash, critical point and phase envelope
export!("Writes the PH flash temperature, both compositions and the flash result; `coefficients` holds n rows of equal length, `reference` holds `t_ref`, `p_ref`, `h_ref` and `s_ref` per component.", rm_cubiceos_ph_flash, rm_cubiceos_ph_flash_f32, a_ph_flash, (mixture: in_mixture, z: in_real, z_len: size, coefficients: in_real, coefficients_len: size, reference: in_real, reference_len: size, p: real, target: real, t_min: real, t_max: real, x: out_real, y: out_real, xy_len: size, t_out: out_real, out: out_flash));
export!("Writes the PS flash temperature, both compositions and the flash result; the arrays are as in the PH flash.", rm_cubiceos_ps_flash, rm_cubiceos_ps_flash_f32, a_ps_flash, (mixture: in_mixture, z: in_real, z_len: size, coefficients: in_real, coefficients_len: size, reference: in_real, reference_len: size, p: real, target: real, t_min: real, t_max: real, x: out_real, y: out_real, xy_len: size, t_out: out_real, out: out_flash));
export!("Writes the critical temperature, pressure and volume: `out` holds three values.", rm_cubiceos_critical_point, rm_cubiceos_critical_point_f32, a_critical_point, (mixture: in_mixture, z: in_real, z_len: size, out: out_real));
export!("Writes the critical temperature, pressure and volume from a guess: `out` holds three values.", rm_cubiceos_critical_point_from, rm_cubiceos_critical_point_from_f32, a_critical_point_from, (mixture: in_mixture, z: in_real, z_len: size, t_guess: real, v_guess: real, out: out_real));
export!("Traces a bubble envelope; `points` holds `t`, `p`, `z_liquid` and `z_vapor` per point and `sizes` holds `written`, `max_temperature` and `max_pressure`.", rm_cubiceos_phase_envelope, rm_cubiceos_phase_envelope_f32, a_phase_envelope, (mixture: in_mixture, z: in_real, z_len: size, t: real, points: out_real, points_len: size, incipient: out_real, incipient_len: size, sizes: out_size));
export!("Traces a bubble (branch 0) or dew (branch 1) envelope; the buffers are as in the plain envelope.", rm_cubiceos_phase_envelope_with_options, rm_cubiceos_phase_envelope_with_options_f32, a_phase_envelope_with_options, (mixture: in_mixture, z: in_real, z_len: size, t: real, branch: code, step: real, npoints: size, points: out_real, points_len: size, incipient: out_real, incipient_len: size, sizes: out_size));
export!("Traces the full envelope; `sizes` holds `written` and `critical_index`; `values` holds the critical `t`, `p` and `v`, then `t`, `p`, `z_liquid` and `z_vapor` of the maximum temperature and of the maximum pressure.", rm_cubiceos_full_phase_envelope, rm_cubiceos_full_phase_envelope_f32, a_full_phase_envelope, (mixture: in_mixture, z: in_real, z_len: size, t: real, step: real, npoints: size, points: out_real, points_len: size, incipient: out_real, incipient_len: size, sizes: out_size, values: out_real));

#[rustfmt::skip]
mod adapters {
    use super::{Component, Error, Fail, Float, Mixture, RmCubiceosComponent, RmCubiceosMixture, RmCubiceosMixParams, RmCubiceosReducedValues, RmCubiceosRoots, RM_CUBICEOS_MAX_COMPONENTS, RM_CUBICEOS_MIX_WORK, component, eos, fam, phase, mix_params_of, mix_params_from, reduced_of, roots_of, mixing, roots, volume, wilson};
    use super::{RmCubiceosFlash, flash_of};
    use ricemath_cubic_eos::{fugacity, residual, flash, alpha as am, mixing_ge};
    use ricemath_cubic_eos::alpha::AlphaForm;
    use super::Phase;
    use ricemath_cubic_eos::mixing_ge::{GeParams, KijModel, MixtureGe};
    type Comp<T> = *const RmCubiceosComponent<T>;
    /// Writes a core result through `out`, which is valid for a write.
    unsafe fn put<T>(out: *mut T, r: Result<T, Error>) -> Result<(), Fail> {
        // SAFETY: the caller guarantees that `out` is valid for a write.
        unsafe { out.write(r?) };
        Ok(())
    }
    /// Reads `comp`, calls the core on it and writes `out`; both are non-null and valid.
    unsafe fn with_comp<T: Float>(comp: Comp<T>, out: *mut T, f: impl FnOnce(&Component<T>) -> Result<T, Error>) -> Result<(), Fail> {
        // SAFETY: the caller guarantees that `comp` is valid for a read.
        let c = component(unsafe { &*comp });
        // SAFETY: the caller guarantees that `out` is valid for a write.
        unsafe { put(out, f(&c)) }
    }
    macro_rules! sf {
        ($e:expr) => {
            // SAFETY: the pointers are non-null and valid by the contract of the export.
            unsafe { $e }
        };
    }
    // Reads the descriptor once; copied components live until the callback returns.
    pub(super) unsafe fn with_mixture<T: Float>(ptr: *const RmCubiceosMixture<T>, f: impl FnOnce(&Mixture<'_, T>) -> Result<(), Fail>) -> Result<(), Fail> {
        let m = sf!(ptr.read());
        if m.comps.is_null() { return Err(Fail::At(4, "comps", "the pointer is null")); }
        if m.kij.is_null() && m.kij_len > 0 { return Err(Fail::At(4, "kij", "the pointer is null")); }
        let family = fam(m.family)?;
        if m.comps_len > RM_CUBICEOS_MAX_COMPONENTS { return Err(Fail::At(1, "comps", "has more than 64 components")); }
        let mut storage = [Component { tc: T::ZERO, pc: T::ZERO, omega: T::ZERO }; RM_CUBICEOS_MAX_COMPONENTS];
        let (comps, _) = storage.split_at_mut(m.comps_len);
        for (dst, src) in comps.iter_mut().zip(sf!(core::slice::from_raw_parts(m.comps, m.comps_len))) { *dst = component(src); }
        let kij = if m.kij_len == 0 { &[] } else { sf!(core::slice::from_raw_parts(m.kij, m.kij_len)) };
        f(&Mixture::new(family, comps, kij)?)
    }
    // Temporary output slices preserve caller outputs even if a core iteration fails.
    fn output<T: Float>(storage: &mut [T; 64], len: usize) -> &mut [T] { storage.split_at_mut(len.min(64)).0 }
    pub(super) unsafe fn a_ln_phi<T: Float>(mixture: *const RmCubiceosMixture<T>, x: *const T, x_len: usize, t: T, p: T, z: T, out: *mut T, out_len: usize) -> Result<(), Fail> {
        sf!(with_mixture(mixture, |m| {
            let mut work = [T::ZERO; RM_CUBICEOS_MIX_WORK * 64]; let mut storage = [T::ZERO; 64];
            fugacity::ln_phi(m, core::slice::from_raw_parts(x, x_len), t, p, z, &mut work, output(&mut storage, out_len))?;
            core::ptr::copy_nonoverlapping(storage.as_ptr(), out, m.count()); Ok(())
        }))
    }
    pub(super) unsafe fn a_residual_enthalpy<T: Float>(mixture: *const RmCubiceosMixture<T>, x: *const T, x_len: usize, t: T, p: T, z: T, out: *mut T) -> Result<(), Fail> {
        sf!(with_mixture(mixture, |m| put(out, residual::residual_enthalpy(m, core::slice::from_raw_parts(x, x_len), t, p, z, &mut [T::ZERO; RM_CUBICEOS_MIX_WORK * 64]))))
    }
    pub(super) unsafe fn a_residual_entropy<T: Float>(mixture: *const RmCubiceosMixture<T>, x: *const T, x_len: usize, t: T, p: T, z: T, out: *mut T) -> Result<(), Fail> {
        sf!(with_mixture(mixture, |m| put(out, residual::residual_entropy(m, core::slice::from_raw_parts(x, x_len), t, p, z, &mut [T::ZERO; RM_CUBICEOS_MIX_WORK * 64]))))
    }
    pub(super) unsafe fn a_residual_gibbs<T: Float>(mixture: *const RmCubiceosMixture<T>, x: *const T, x_len: usize, t: T, p: T, z: T, out: *mut T) -> Result<(), Fail> {
        sf!(with_mixture(mixture, |m| put(out, residual::residual_gibbs(m, core::slice::from_raw_parts(x, x_len), t, p, z, &mut [T::ZERO; RM_CUBICEOS_MIX_WORK * 64]))))
    }
    pub(super) unsafe fn a_pressure<T: Float>(mixture: *const RmCubiceosMixture<T>, x: *const T, x_len: usize, t: T, v: T, out: *mut T) -> Result<(), Fail> {
        sf!(with_mixture(mixture, |m| put(out, volume::pressure(m, core::slice::from_raw_parts(x, x_len), t, v, &mut [T::ZERO; RM_CUBICEOS_MIX_WORK * 64]))))
    }
    pub(super) unsafe fn a_phase_compositions<T: Float>(z: *const T, z_len: usize, k: *const T, k_len: usize, v: T, x: *mut T, y: *mut T, xy_len: usize) -> Result<(), Fail> {
        if z_len > 64 { return Err(Fail::At(1, "z", "has more than 64 entries")); }
        let (mut xs, mut ys) = ([T::ZERO; 64], [T::ZERO; 64]);
        sf!(ricemath_cubic_eos::rachford_rice::phase_compositions(core::slice::from_raw_parts(z, z_len), core::slice::from_raw_parts(k, k_len), v, output(&mut xs, xy_len), output(&mut ys, xy_len)))?;
        sf!(core::ptr::copy_nonoverlapping(xs.as_ptr(), x, z_len)); sf!(core::ptr::copy_nonoverlapping(ys.as_ptr(), y, z_len)); Ok(())
    }
    pub(super) unsafe fn a_tangent_plane_distance<T: Float>(mixture: *const RmCubiceosMixture<T>, z: *const T, z_len: usize, w: *const T, w_len: usize, t: T, p: T, out: *mut T) -> Result<(), Fail> {
        sf!(with_mixture(mixture, |m| put(out, fugacity::tangent_plane_distance(m, core::slice::from_raw_parts(z, z_len), core::slice::from_raw_parts(w, w_len), t, p, &mut [T::ZERO; 6 * 64]))))
    }
    pub(super) unsafe fn a_stability_test<T: Float>(mixture: *const RmCubiceosMixture<T>, z: *const T, z_len: usize, t: T, p: T, out: *mut T, out_len: usize, tm: *mut T) -> Result<(), Fail> {
        sf!(with_mixture(mixture, |m| {
            let mut storage = [T::ZERO; 64];
            let distance = fugacity::stability_test(m, core::slice::from_raw_parts(z, z_len), t, p, &mut [T::ZERO; 6 * 64], output(&mut storage, out_len))?;
            core::ptr::copy_nonoverlapping(storage.as_ptr(), out, m.count()); tm.write(distance); Ok(())
        }))
    }
    pub(super) unsafe fn a_pt_flash<T: Float>(mixture: *const RmCubiceosMixture<T>, (z, z_len): (*const T, usize), t: T, p: T, (x, y, xy_len): (*mut T, *mut T, usize), out: *mut RmCubiceosFlash<T>) -> Result<(), Fail> {
        sf!(with_mixture(mixture, |m| {
            let (mut xs, mut ys) = ([T::ZERO; 64], [T::ZERO; 64]);
            let f = flash::pt_flash(m, core::slice::from_raw_parts(z, z_len), t, p, &mut [T::ZERO; ricemath_cubic_eos::FLASH_WORK * 64], output(&mut xs, xy_len), output(&mut ys, xy_len))?;
            core::ptr::copy_nonoverlapping(xs.as_ptr(), x, m.count()); core::ptr::copy_nonoverlapping(ys.as_ptr(), y, m.count()); out.write(flash_of(&f)); Ok(())
        }))
    }
    pub(super) unsafe fn a_pt_flash_stable<T: Float>(mixture: *const RmCubiceosMixture<T>, (z, z_len): (*const T, usize), t: T, p: T, (x, y, xy_len): (*mut T, *mut T, usize), out: *mut RmCubiceosFlash<T>) -> Result<(), Fail> {
        sf!(with_mixture(mixture, |m| {
            let (mut xs, mut ys) = ([T::ZERO; 64], [T::ZERO; 64]);
            let f = ricemath_cubic_eos::flash_stable::pt_flash_stable(m, core::slice::from_raw_parts(z, z_len), t, p, &mut [T::ZERO; 64 * 64 + 12 * 64], output(&mut xs, xy_len), output(&mut ys, xy_len))?;
            core::ptr::copy_nonoverlapping(xs.as_ptr(), x, m.count()); core::ptr::copy_nonoverlapping(ys.as_ptr(), y, m.count()); out.write(flash_of(&f)); Ok(())
        }))
    }
    pub(super) unsafe fn a_mixture_check<T: Float>(mixture: *const RmCubiceosMixture<T>) -> Result<(), Fail> {
        sf!(with_mixture(mixture, |_| Ok(())))
    }
    pub(super) unsafe fn a_mixture_params<T: Float>(mixture: *const RmCubiceosMixture<T>, x: *const T, x_len: usize, t: T, work: *mut T, work_len: usize, out: *mut RmCubiceosMixParams<T>) -> Result<(), Fail> {
        sf!(with_mixture(mixture, |m| {
            let mut storage = [T::ZERO; RM_CUBICEOS_MAX_COMPONENTS * RM_CUBICEOS_MIX_WORK];
            let len = work_len.min(storage.len());
            let (scratch, _) = storage.split_at_mut(len);
            let params = mixing::mixture_params(m, core::slice::from_raw_parts(x, x_len), t, scratch)?;
            core::ptr::copy_nonoverlapping(scratch.as_ptr(), work, RM_CUBICEOS_MIX_WORK * m.count());
            out.write(mix_params_of(&params));
            Ok(())
        }))
    }
    pub(super) unsafe fn a_mixture_d2a_dt2<T: Float>(mixture: *const RmCubiceosMixture<T>, x: *const T, x_len: usize, t: T, work: *mut T, work_len: usize, out: *mut T) -> Result<(), Fail> {
        sf!(with_mixture(mixture, |m| {
            let mut storage = [T::ZERO; RM_CUBICEOS_MAX_COMPONENTS * RM_CUBICEOS_MIX_WORK];
            let len = work_len.min(storage.len());
            let (scratch, _) = storage.split_at_mut(len);
            let d2a = mixing::mixture_d2a_dt2(m, core::slice::from_raw_parts(x, x_len), t, scratch)?;
            core::ptr::copy_nonoverlapping(scratch.as_ptr(), work, RM_CUBICEOS_MIX_WORK * m.count());
            out.write(d2a);
            Ok(())
        }))
    }
    pub(super) unsafe fn a_reduced<T: Float>(params: *const RmCubiceosMixParams<T>, t: T, p: T, out: *mut RmCubiceosReducedValues<T>) -> Result<(), Fail> {
        sf!(put(out, Ok(reduced_of(&mix_params_from(&params.read()).reduced(t, p)))))
    }
    pub(super) unsafe fn a_z_roots<T: Float>(family: i32, a: T, b: T, out: *mut RmCubiceosRoots<T>) -> Result<(), Fail> {
        sf!(out.write(roots_of(&roots::z_roots(fam(family)?, a, b)?))); Ok(())
    }
    pub(super) unsafe fn a_z_phase<T: Float>(family: i32, a: T, b: T, code: i32, out: *mut T) -> Result<(), Fail> {
        let family = fam(family)?;
        let phase = phase(code).ok_or(Fail::At(1, "phase", "the code is not 0, 1 or 2"))?;
        sf!(put(out, roots::z_phase(family, a, b, phase)))
    }
    pub(super) unsafe fn a_rachford_rice<T: Float>(z: *const T, z_len: usize, k: *const T, k_len: usize, out: *mut T) -> Result<(), Fail> {
        let z = sf!(core::slice::from_raw_parts(z, z_len));
        let k = sf!(core::slice::from_raw_parts(k, k_len));
        sf!(put(out, ricemath_cubic_eos::rachford_rice(z, k)))
    }
    pub(super) unsafe fn a_omega_a<T: Float>(family: i32, out: *mut T) -> Result<(), Fail> { sf!(put(out, Ok(eos::omega_a::<T>(fam(family)?)))) }
    pub(super) unsafe fn a_omega_b<T: Float>(family: i32, out: *mut T) -> Result<(), Fail> { sf!(put(out, Ok(eos::omega_b::<T>(fam(family)?)))) }
    pub(super) unsafe fn a_m_factor<T: Float>(family: i32, omega: T, out: *mut T) -> Result<(), Fail> { sf!(put(out, eos::m_factor(fam(family)?, omega))) }
    pub(super) unsafe fn a_alpha<T: Float>(family: i32, omega: T, tr: T, out: *mut T) -> Result<(), Fail> { sf!(put(out, eos::alpha(fam(family)?, omega, tr))) }
    pub(super) unsafe fn a_pure_a<T: Float>(family: i32, comp: Comp<T>, t: T, out: *mut T) -> Result<(), Fail> { let f = fam(family)?; sf!(with_comp(comp, out, |c| eos::pure_a(f, c, t))) }
    pub(super) unsafe fn a_pure_da_dt<T: Float>(family: i32, comp: Comp<T>, t: T, out: *mut T) -> Result<(), Fail> { let f = fam(family)?; sf!(with_comp(comp, out, |c| eos::pure_da_dt(f, c, t))) }
    pub(super) unsafe fn a_pure_b<T: Float>(family: i32, comp: Comp<T>, out: *mut T) -> Result<(), Fail> { let f = fam(family)?; sf!(with_comp(comp, out, |c| eos::pure_b(f, c))) }
    pub(super) unsafe fn a_wilson_k<T: Float>(comp: Comp<T>, t: T, p: T, out: *mut T) -> Result<(), Fail> { sf!(with_comp(comp, out, |c| wilson::wilson_k(c, t, p))) }
    pub(super) unsafe fn a_wilson_ln_k<T: Float>(comp: Comp<T>, t: T, p: T, out: *mut T) -> Result<(), Fail> { sf!(with_comp(comp, out, |c| wilson::wilson_ln_k(c, t, p))) }
    pub(super) unsafe fn a_wilson_pressure<T: Float>(comp: Comp<T>, t: T, out: *mut T) -> Result<(), Fail> { sf!(with_comp(comp, out, |c| wilson::wilson_pressure(c, t))) }
    /// Copies the component array into a bounded local table and calls `f` on it.
    unsafe fn with_comps<T: Float, R>(comps: Comp<T>, len: usize, f: impl FnOnce(&[Component<T>]) -> Result<R, Error>) -> Result<R, Fail> {
        if len > RM_CUBICEOS_MAX_COMPONENTS { return Err(Fail::At(1, "comps", "has more than 64 components")); }
        let mut storage = [Component { tc: T::ZERO, pc: T::ZERO, omega: T::ZERO }; RM_CUBICEOS_MAX_COMPONENTS];
        let (table, _) = storage.split_at_mut(len);
        for (dst, src) in table.iter_mut().zip(sf!(core::slice::from_raw_parts(comps, len))) { *dst = component(src); }
        Ok(f(table)?)
    }
    /// Copies `n` entries of a local result table to the caller (`n` is at most 64).
    unsafe fn copy_out<T: Float>(from: &[T; 64], to: *mut T, n: usize) { sf!(core::ptr::copy_nonoverlapping(from.as_ptr(), to, n.min(64))); }
    pub(super) unsafe fn a_wilson_bubble_pressure<T: Float>(comps: Comp<T>, comps_len: usize, x: *const T, x_len: usize, t: T, out: *mut T) -> Result<(), Fail> {
        let r = sf!(with_comps(comps, comps_len, |c| wilson::wilson_bubble_pressure(c, core::slice::from_raw_parts(x, x_len), t)))?; sf!(out.write(r)); Ok(())
    }
    pub(super) unsafe fn a_wilson_dew_pressure<T: Float>(comps: Comp<T>, comps_len: usize, y: *const T, y_len: usize, t: T, out: *mut T) -> Result<(), Fail> {
        let r = sf!(with_comps(comps, comps_len, |c| wilson::wilson_dew_pressure(c, core::slice::from_raw_parts(y, y_len), t)))?; sf!(out.write(r)); Ok(())
    }
    pub(super) unsafe fn a_wilson_bubble_temperature<T: Float>(comps: Comp<T>, comps_len: usize, x: *const T, x_len: usize, p: T, out: *mut T) -> Result<(), Fail> {
        let r = sf!(with_comps(comps, comps_len, |c| wilson::wilson_bubble_temperature(c, core::slice::from_raw_parts(x, x_len), p)))?; sf!(out.write(r)); Ok(())
    }
    pub(super) unsafe fn a_wilson_dew_temperature<T: Float>(comps: Comp<T>, comps_len: usize, y: *const T, y_len: usize, p: T, out: *mut T) -> Result<(), Fail> {
        let r = sf!(with_comps(comps, comps_len, |c| wilson::wilson_dew_temperature(c, core::slice::from_raw_parts(y, y_len), p)))?; sf!(out.write(r)); Ok(())
    }
    pub(super) unsafe fn a_wilson_vapor_fraction<T: Float>((comps, comps_len): (Comp<T>, usize), (z, z_len): (*const T, usize), t: T, p: T, (k, k_len): (*mut T, usize), out: *mut T) -> Result<(), Fail> {
        let mut ks = [T::ZERO; 64];
        let r = sf!(with_comps(comps, comps_len, |c| wilson::wilson_vapor_fraction(c, core::slice::from_raw_parts(z, z_len), t, p, ks.split_at_mut(k_len.min(64)).0)))?;
        sf!(copy_out(&ks, k, comps_len)); sf!(out.write(r)); Ok(())
    }
    pub(super) unsafe fn a_wilson_flash<T: Float>((comps, comps_len): (Comp<T>, usize), (z, z_len): (*const T, usize), t: T, p: T, (k, x, y, xyk_len): (*mut T, *mut T, *mut T, usize), out: *mut T) -> Result<(), Fail> {
        let (mut ks, mut xs, mut ys) = ([T::ZERO; 64], [T::ZERO; 64], [T::ZERO; 64]);
        let n = xyk_len.min(64);
        let r = sf!(with_comps(comps, comps_len, |c| wilson::wilson_flash(c, core::slice::from_raw_parts(z, z_len), t, p, ks.split_at_mut(n).0, xs.split_at_mut(n).0, ys.split_at_mut(n).0)))?;
        sf!(copy_out(&ks, k, comps_len)); sf!(copy_out(&xs, x, comps_len)); sf!(copy_out(&ys, y, comps_len)); sf!(out.write(r)); Ok(())
    }
    pub(super) unsafe fn a_saturation_pressure<T: Float>(family: i32, comp: Comp<T>, t: T, out: *mut T) -> Result<(), Fail> { let f = fam(family)?; sf!(with_comp(comp, out, |c| fugacity::saturation_pressure(f, c, t))) }
    pub(super) unsafe fn a_saturation_temperature<T: Float>(family: i32, comp: Comp<T>, p: T, out: *mut T) -> Result<(), Fail> { let f = fam(family)?; sf!(with_comp(comp, out, |c| fugacity::saturation_temperature(f, c, p))) }
    pub(super) unsafe fn a_saturation_z<T: Float>(family: i32, comp: Comp<T>, t: T, out: *mut T) -> Result<(), Fail> {
        let f = fam(family)?; let c = component(sf!(&*comp));
        let [liquid, vapor] = fugacity::saturation_z(f, &c, t)?;
        sf!(out.write(liquid)); sf!(out.add(1).write(vapor)); Ok(())
    }
    pub(super) unsafe fn a_bubble_pressure<T: Float>(mixture: *const RmCubiceosMixture<T>, x: *const T, x_len: usize, t: T, y: *mut T, y_len: usize, out: *mut T) -> Result<(), Fail> {
        sf!(with_mixture(mixture, |m| {
            let mut ys = [T::ZERO; 64];
            let p = fugacity::bubble_pressure(m, core::slice::from_raw_parts(x, x_len), t, &mut [T::ZERO; fugacity::SATURATION_WORK * 64], output(&mut ys, y_len))?;
            copy_out(&ys, y, m.count()); out.write(p); Ok(())
        }))
    }
    pub(super) unsafe fn a_dew_pressure<T: Float>(mixture: *const RmCubiceosMixture<T>, y: *const T, y_len: usize, t: T, x: *mut T, x_len: usize, out: *mut T) -> Result<(), Fail> {
        sf!(with_mixture(mixture, |m| {
            let mut xs = [T::ZERO; 64];
            let p = fugacity::dew_pressure(m, core::slice::from_raw_parts(y, y_len), t, &mut [T::ZERO; fugacity::SATURATION_WORK * 64], output(&mut xs, x_len))?;
            copy_out(&xs, x, m.count()); out.write(p); Ok(())
        }))
    }
    pub(super) unsafe fn a_translated_volume<T: Float>(x: *const T, x_len: usize, c: *const T, c_len: usize, v: T, out: *mut T) -> Result<(), Fail> {
        // SAFETY: `x` is valid for `x_len` reads by the contract of the export.
        let xs = unsafe { core::slice::from_raw_parts(x, x_len) };
        // SAFETY: `c` is valid for `c_len` reads by the contract of the export.
        let cs = unsafe { core::slice::from_raw_parts(c, c_len) };
        // SAFETY: see above.
        unsafe { put(out, volume::translated_volume(xs, cs, v)) }
    }
    pub(super) unsafe fn a_ln_phi_shift<T: Float>(c: T, t: T, p: T, out: *mut T) -> Result<(), Fail> {
        // SAFETY: see above.
        unsafe { put(out, volume::ln_phi_shift(c, t, p)) }
    }
    fn form_of<T: Float>((code, f1, f2, f3): (i32, T, T, T)) -> Result<AlphaForm<T>, Fail> {
        match code {
            0 => Ok(AlphaForm::Rk1949),
            1 => Ok(AlphaForm::Twu { l: f1, m: f2, n: f3 }),
            2 => Ok(AlphaForm::MathiasCopeman { c1: f1, c2: f2, c3: f3 }),
            _ => Err(Fail::At(1, "form", "the code is not 0, 1 or 2")),
        }
    }
    unsafe fn put_all<T: Float>(out: *mut T, values: &[T]) { for (k, v) in values.iter().enumerate() { sf!(out.add(k).write(*v)); } }
    fn ph(code: i32) -> Result<Phase, Fail> { phase(code).ok_or(Fail::At(1, "phase", "the code is not 0, 1 or 2")) }
    pub(super) unsafe fn a_alpha_derivs<T: Float>(f: (i32, T, T, T), tc: T, t: T, out: *mut T) -> Result<(), Fail> {
        let d = am::alpha_derivs(form_of(f)?, tc, t)?; sf!(put_all(out, &[d.value, d.d1, d.d2])); Ok(())
    }
    pub(super) unsafe fn a_pure_a_derivs<T: Float>(family: i32, f: (i32, T, T, T), comp: Comp<T>, t: T, out: *mut T) -> Result<(), Fail> {
        let (fm, fo) = (fam(family)?, form_of(f)?); let c = component(sf!(&*comp));
        let d = am::pure_a_derivs(fm, fo, &c, t)?; sf!(put_all(out, &[d.value, d.d1, d.d2])); Ok(())
    }
    pub(super) unsafe fn a_pressure_alpha<T: Float>(family: i32, f: (i32, T, T, T), comp: Comp<T>, (t, v): (T, T), out: *mut T) -> Result<(), Fail> {
        let (fm, fo) = (fam(family)?, form_of(f)?); let c = component(sf!(&*comp));
        sf!(put(out, am::pressure_alpha(fm, fo, &c, t, v)))
    }
    pub(super) unsafe fn a_z_alpha<T: Float>(family: i32, f: (i32, T, T, T), comp: Comp<T>, (t, p, phase): (T, T, i32), out: *mut T) -> Result<(), Fail> {
        let (fm, fo, pc) = (fam(family)?, form_of(f)?, ph(phase)?); let c = component(sf!(&*comp));
        sf!(put(out, am::z_alpha(fm, fo, &c, t, p, pc)))
    }
    pub(super) unsafe fn a_ln_phi_alpha<T: Float>(family: i32, f: (i32, T, T, T), comp: Comp<T>, (t, p, phase): (T, T, i32), out: *mut T) -> Result<(), Fail> {
        let (fm, fo, pc) = (fam(family)?, form_of(f)?, ph(phase)?); let c = component(sf!(&*comp));
        let (a, b) = am::ln_phi_alpha(fm, fo, &c, t, p, pc)?; sf!(put_all(out, &[a, b])); Ok(())
    }
    /// Decodes four reals per component into forms.
    unsafe fn forms_of<T: Float>(fs: *const T, n: usize, count: usize, buf: &mut [AlphaForm<T>; 64]) -> Result<(), Fail> {
        if n != 4 * count || count > 64 { return Err(Fail::At(1, "forms", "needs 4 values per component")); }
        let s = sf!(core::slice::from_raw_parts(fs, n));
        for (dst, q) in buf.iter_mut().zip(s.chunks_exact(4)) {
            let &[c0, f1, f2, f3] = q else { return Err(Fail::At(1, "forms", "needs 4 values per component")); };
            let code = c0.to_f64();
            let c = if (-0.5..0.5).contains(&code) { 0 } else if (0.5..1.5).contains(&code) { 1 } else if (1.5..2.5).contains(&code) { 2 } else { -1 };
            *dst = form_of((c, f1, f2, f3))?;
        }
        Ok(())
    }
    pub(super) unsafe fn a_mixture_pressure_alpha<T: Float>(mixture: *const RmCubiceosMixture<T>, fs: *const T, nf: usize, x: *const T, nx: usize, t: T, v: T, out: *mut T) -> Result<(), Fail> {
        sf!(with_mixture(mixture, |m| {
            let mut buf = [AlphaForm::Rk1949; 64]; forms_of(fs, nf, m.count(), &mut buf)?;
            let mut work = [T::ZERO; am::ALPHA_WORK * 64];
            put(out, am::mixture_pressure_alpha(m, buf.get(..m.count()).ok_or(Fail::At(1, "forms", "too many components"))?, core::slice::from_raw_parts(x, nx), t, v, &mut work))
        }))
    }
    pub(super) unsafe fn a_mixture_z_alpha<T: Float>(mixture: *const RmCubiceosMixture<T>, (fs, nf): (*const T, usize), (x, nx): (*const T, usize), (t, p, phase): (T, T, i32), out: *mut T) -> Result<(), Fail> {
        let pc = ph(phase)?;
        sf!(with_mixture(mixture, |m| {
            let mut buf = [AlphaForm::Rk1949; 64]; forms_of(fs, nf, m.count(), &mut buf)?;
            let mut work = [T::ZERO; am::ALPHA_WORK * 64];
            put(out, am::mixture_z_alpha(m, buf.get(..m.count()).ok_or(Fail::At(1, "forms", "too many components"))?, core::slice::from_raw_parts(x, nx), &am::Conditions { t, p, phase: pc }, &mut work))
        }))
    }
    pub(super) unsafe fn a_mixture_ln_phi_alpha<T: Float>(mixture: *const RmCubiceosMixture<T>, (fs, nf): (*const T, usize), (x, nx): (*const T, usize), (t, p, phase): (T, T, i32), (out, no): (*mut T, usize)) -> Result<(), Fail> {
        let pc = ph(phase)?;
        sf!(with_mixture(mixture, |m| {
            let n = m.count();
            if no < n + 1 { return Err(Fail::At(1, "out_len", "must be at least the component count plus 1")); }
            let mut buf = [AlphaForm::Rk1949; 64]; forms_of(fs, nf, n, &mut buf)?;
            let mut work = [T::ZERO; am::ALPHA_WORK * 64]; let mut storage = [T::ZERO; 64];
            let z = am::mixture_ln_phi_alpha(m, buf.get(..n).ok_or(Fail::At(1, "forms", "too many components"))?, core::slice::from_raw_parts(x, nx), &am::Conditions { t, p, phase: pc }, &mut work, output(&mut storage, n))?;
            core::ptr::copy_nonoverlapping(storage.as_ptr(), out, n); out.add(n).write(z); Ok(())
        }))
    }
    /// Builds the model and the mixture, then calls `f`; the caller guarantees all pointers.
    unsafe fn with_ge<T: Float, R>(family: i32, (c, nc): (Comp<T>, usize), (ka, kb, kc, nk): (*const T, *const T, *const T, usize), f: impl FnOnce(&MixtureGe<'_, T>) -> Result<R, Error>) -> Result<R, Fail> {
        let fm = fam(family)?;
        sf!(with_comps(c, nc, |table| {
            let k = KijModel::new(nc, core::slice::from_raw_parts(ka, nk), core::slice::from_raw_parts(kb, nk), core::slice::from_raw_parts(kc, nk))?;
            f(&MixtureGe::new(fm, table, k)?)
        }))
    }
    fn ge_method<T: Float>(method: i32, mix: &MixtureGe<'_, T>, x: &[T], t: T, (ge, lg): (T, &[T]), work: &mut [T]) -> Result<GeParams<T>, Error> {
        match method {
            0 => mixing_ge::vdw_asym_params(mix, x, t, work),
            1 => mixing_ge::huron_vidal_params(mix, x, t, ge, lg, work),
            2 => mixing_ge::wong_sandler_params(mix, x, t, ge, lg, work),
            _ => Err(Error::InvalidInput { name: "method", reason: "the code is not 0, 1 or 2" }),
        }
    }
    pub(super) unsafe fn a_ge_params<T: Float>((method, family): (i32, i32), cs: (Comp<T>, usize), ks: (*const T, *const T, *const T, usize), (x, nx): (*const T, usize), t: T, (ge, lg, nlg): (T, *const T, usize), out: *mut T) -> Result<(), Fail> {
        let (xs, ls) = (sf!(core::slice::from_raw_parts(x, nx)), sf!(core::slice::from_raw_parts(lg, nlg)));
        let p = sf!(with_ge(family, cs, ks, |m| { let mut work = [T::ZERO; mixing_ge::GE_WORK * 64]; ge_method(method, m, xs, t, (ge, ls), &mut work) }))?;
        sf!(put_all(out, &[p.a, p.b])); Ok(())
    }
    pub(super) unsafe fn a_ge_ln_phi<T: Float>((method, family): (i32, i32), cs: (Comp<T>, usize), ks: (*const T, *const T, *const T, usize), (x, nx): (*const T, usize), (t, pr, phase): (T, T, i32), (ge, lg, nlg): (T, *const T, usize), (out, no): (*mut T, usize)) -> Result<(), Fail> {
        let pc = ph(phase)?;
        let (xs, ls) = (sf!(core::slice::from_raw_parts(x, nx)), sf!(core::slice::from_raw_parts(lg, nlg)));
        let mut storage = [T::ZERO; 64];
        let n = sf!(with_ge(family, cs, ks, |m| {
            let mut work = [T::ZERO; mixing_ge::GE_WORK * 64];
            let p = ge_method(method, m, xs, t, (ge, ls), &mut work)?;
            let r = p.reduced(t, pr);
            let z = ricemath_cubic_eos::z_phase(m.family(), r.a, r.b, pc)?;
            mixing_ge::ln_phi_ge(m, &p, t, pr, z, &work, output(&mut storage, no))?;
            Ok(m.count())
        }))?;
        sf!(core::ptr::copy_nonoverlapping(storage.as_ptr(), out, n)); Ok(())
    }
    pub(super) unsafe fn a_kij_value<T: Float>(n: usize, (ka, kb, kc, nk): (*const T, *const T, *const T, usize), (i, j): (usize, usize), t: T, out: *mut T) -> Result<(), Fail> {
        let k = KijModel::new(n, sf!(core::slice::from_raw_parts(ka, nk)), sf!(core::slice::from_raw_parts(kb, nk)), sf!(core::slice::from_raw_parts(kc, nk)))?;
        if i >= n || j >= n { return Err(Fail::At(1, "i", "the index is not below n")); }
        sf!(out.write(k.value(i, j, t))); Ok(())
    }
}
use adapters::{
    a_alpha, a_alpha_derivs, a_bubble_pressure, a_dew_pressure, a_ge_ln_phi, a_ge_params,
    a_kij_value, a_ln_phi, a_ln_phi_alpha, a_ln_phi_shift, a_m_factor, a_mixture_check,
    a_mixture_d2a_dt2, a_mixture_ln_phi_alpha, a_mixture_params, a_mixture_pressure_alpha,
    a_mixture_z_alpha, a_omega_a, a_omega_b, a_phase_compositions, a_pressure, a_pressure_alpha,
    a_pt_flash, a_pt_flash_stable, a_pure_a, a_pure_a_derivs, a_pure_b, a_pure_da_dt,
    a_rachford_rice, a_reduced, a_residual_enthalpy, a_residual_entropy, a_residual_gibbs,
    a_saturation_pressure, a_saturation_temperature, a_saturation_z, a_stability_test,
    a_tangent_plane_distance, a_translated_volume, a_wilson_bubble_pressure,
    a_wilson_bubble_temperature, a_wilson_dew_pressure, a_wilson_dew_temperature, a_wilson_flash,
    a_wilson_k, a_wilson_ln_k, a_wilson_pressure, a_wilson_vapor_fraction, a_z_alpha, a_z_phase,
    a_z_roots,
};
use energy_envelope::{
    a_critical_point, a_critical_point_from, a_full_phase_envelope, a_ph_flash, a_phase_envelope,
    a_phase_envelope_with_options, a_ps_flash,
};

/// The kind of a code.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_cubiceos_error_kind(code: i32) -> i32 { code & 255 }

/// The name of the kind of a code, as a static C string.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub extern "C" fn rm_cubiceos_error_kind_name(code: i32) -> *const c_char {
    match code & 255 {
        RM_CUBICEOS_OK => c"ok", RM_CUBICEOS_INVALID_INPUT => c"invalid_input", RM_CUBICEOS_NO_VALUE => c"no_value",
        RM_CUBICEOS_NO_CONVERGENCE => c"no_convergence", RM_CUBICEOS_NULL_POINTER => c"null_pointer",
        RM_CUBICEOS_PANIC => c"panic", RM_CUBICEOS_UNKNOWN_ERROR => c"unknown_error", _ => c"unknown",
    }
    .as_ptr()
}
#[rustfmt::skip]
static VERSION_C: [u8; ricemath_cubic_eos::VERSION.len() + 1] = const {
    let mut a = [0_u8; ricemath_cubic_eos::VERSION.len() + 1];
    let mut dst: &mut [u8] = &mut a;
    let mut src = ricemath_cubic_eos::VERSION.as_bytes();
    while let (Some((d, dt)), Some((b, st))) = (dst.split_first_mut(), src.split_first()) { *d = *b; dst = dt; src = st; }
    a
};

/// The version of the library, as a static C string.
#[unsafe(no_mangle)]
pub extern "C" fn rm_cubiceos_version() -> *const c_char {
    VERSION_C.as_ptr().cast::<c_char>()
}
/// Writes the buffer lengths in reals of an envelope of `points` points of `n` components: `out` holds `points_len` and `incipient_len`. For `rm_cubiceos_full_phase_envelope`, pass the capacity `2 * npoints + 1` as `points`.
///
/// # Safety
///
/// `out` is null or valid for two writes; `detail` is null or valid for one write.
#[unsafe(no_mangle)]
#[rustfmt::skip]
pub unsafe extern "C" fn rm_cubiceos_phase_envelope_size(n: usize, points: usize, out: *mut usize, detail: *mut RmCubiceosErrorDetail) -> i32 {
    let names: &[&str] = &["n", "points", "out"];
    let result = run(names, || {
        if out.is_null() { return Err(Fail::At(RM_CUBICEOS_NULL_POINTER, "out", "the pointer is null")); }
        let lengths = energy_envelope::envelope_lengths(n, points)?;
        // SAFETY: `out` is non-null and the caller guarantees two writes.
        unsafe { core::ptr::copy_nonoverlapping(lengths.as_ptr(), out, 2) };
        Ok(())
    });
    finish(result, detail)
}
#[cfg(test)]
#[rustfmt::skip]
mod tests {
    use super::*;
    use core::mem::{offset_of, size_of};
    use ricemath_cubic_eos as core_eos;
    macro_rules! s {
        ($e:expr) => {
            // SAFETY: every pointer of a test call is made from a live local with `&raw`.
            unsafe { $e }
        };
    }
    macro_rules! chk {
        ($f:ident($($a:expr),*), $want:expr) => {{
            let want = $want;
            let mut o = want + 1.0;
            assert_eq!(s!($f($($a,)* &raw mut o, core::ptr::null_mut())), 0);
            assert_eq!(o.to_bits(), want.to_bits());
        }};
    }
    macro_rules! code {
        ($code:expr, $f:ident($($a:expr),*)) => {{
            let mut o = 7.0;
            assert_eq!(s!($f($($a,)* &raw mut o, core::ptr::null_mut())), $code);
            assert_eq!(o, 7.0);
        }};
    }
    fn dirty() -> RmCubiceosErrorDetail {
        RmCubiceosErrorDetail { code: 99, set: 31, expected: 1, found: 2, index: 3,
            expected_value: 4.0, found_value: 5.0, field: [65; 32], reason: [66; 128] }
    }
    fn text<const N: usize>(got: &[c_char; N], want: &str) {
        let bytes = got.map(|b| b.to_ne_bytes()[0]);
        assert!(core::str::from_utf8(&bytes).is_ok());
        assert!(bytes.iter().copied().eq(want.bytes().chain(core::iter::repeat(0)).take(N)));
    }
    fn detail_is(d: &RmCubiceosErrorDetail, code: i32, field: &str, reason: &str) {
        assert_eq!(d.code, code);
        assert_eq!((d.set, d.expected, d.found, d.index), (0, 0, 0, 0));
        assert_eq!((d.expected_value.to_bits(), d.found_value.to_bits()), (0, 0));
        text(&d.field, field); text(&d.reason, reason);
    }
    macro_rules! detail_case {
        ($code:expr, $field:expr, $reason:expr, $f:ident($($a:expr),*)) => {{
            let mut d = dirty(); let mut o = 7.0;
            assert_eq!(s!($f($($a,)* &raw mut o, &raw mut d)), $code);
            detail_is(&d, $code, $field, $reason);
            assert_eq!(o, 7.0);
            assert_eq!(s!($f($($a,)* &raw mut o, core::ptr::null_mut())), $code);
            assert_eq!(o, 7.0);
        }};
    }
    macro_rules! suite {
        ($m:ident, $T:ty, $big:expr, $small:expr, [$oa:ident, $ob:ident, $mf:ident, $al:ident, $pa:ident, $pd:ident, $pb:ident, $wk:ident, $wl:ident, $wp:ident, $tv:ident, $lp:ident]) => {
            mod $m {
                use super::*;
                use crate::{$al, $lp, $mf, $oa, $ob, $pa, $pb, $pd, $tv, $wk, $wl, $wp};
                type T = $T;
                fn comp(tc: T, pc: T, omega: T) -> RmCubiceosComponent<T> { RmCubiceosComponent { tc, pc, omega } }
                #[test]
                fn error_details_and_clearing() {
                    let c = comp(190.564, 4.5992e6, 0.011_42);
                    let bad = comp(0.0, c.pc, c.omega);
                    let big = comp($big, $small, 0.0);
                    let positive = "must be finite and greater than 0";
                    detail_case!(769, "t", positive, $pa(2, &raw const c, -1.0));
                    detail_case!(513, "tc", positive, $pa(2, &raw const bad, 300.0));
                    detail_case!(513, "omega", "must be finite and in [-1, 3]", $mf(2, 4.0));
                    detail_case!(257, "family", "the code is not 0, 1, 2 or 3", $oa(4));
                    detail_case!(2, "", "the result is not a finite value of the type", $pa(0, &raw const big, $big));
                    let mut d = dirty();
                    assert_eq!(s!($pa(2, &raw const c, 300.0, core::ptr::null_mut(), &raw mut d)), 1028);
                    detail_is(&d, 1028, "out", "the pointer is null");
                    assert_eq!(s!($oa(0, core::ptr::null_mut(), &raw mut d)), 516);
                    detail_is(&d, 516, "out", "the pointer is null");
                    let mut o: T = 7.0;
                    assert_eq!(s!($pa(2, &raw const c, 300.0, &raw mut o, &raw mut d)), 0);
                    detail_is(&d, 0, "", "");
                }
                #[cfg(feature = "std")]
                #[test]
                fn independent_threads() {
                    let jobs = [0, 1, 2, 3].map(|which| std::thread::spawn(move || {
                        let c = comp(190.564, 4.5992e6, 0.011_42);
                        let mut d = dirty(); let mut o: T = 7.0;
                        let code = match which {
                            0 => s!($pa(2, &raw const c, -1.0, &raw mut o, &raw mut d)),
                            1 => s!($mf(2, 4.0, &raw mut o, &raw mut d)),
                            2 => s!($wk(&raw const c, 300.0, 0.0, &raw mut o, &raw mut d)),
                            _ => s!($lp(1e-6, 0.0, 5e6, &raw mut o, &raw mut d)),
                        };
                        assert_eq!(o, 7.0);
                        (code, d)
                    }));
                    for (job, (code, field)) in jobs.into_iter().zip([(769, "t"), (513, "omega"), (769, "p"), (513, "t")]) {
                        let (got, d) = job.join().unwrap();
                        assert_eq!(got, code); assert_eq!(d.code, code); text(&d.field, field);
                    }
                }
                #[test]
                fn bits_of_the_core() {
                    let c = comp(190.564, 4.5992e6, 0.011_42);
                    let cc = component(&c);
                    for (code, fam) in (0..).zip([Family::VanDerWaals, Family::Srk, Family::Pr, Family::Pr78]) {
                        chk!($oa(code), core_eos::omega_a::<T>(fam));
                        chk!($ob(code), core_eos::omega_b::<T>(fam));
                        chk!($pb(code, &raw const c), eos::pure_b(fam, &cc).unwrap());
                        for w in [0.2, 0.6] { chk!($mf(code, w), eos::m_factor(fam, w).unwrap()); }
                        for tr in [0.5, 1.5] { chk!($al(code, 0.2, tr), eos::alpha(fam, 0.2, tr).unwrap()); }
                        for t in [150.0, 300.0] {
                            chk!($pa(code, &raw const c, t), eos::pure_a(fam, &cc, t).unwrap());
                            chk!($pd(code, &raw const c, t), eos::pure_da_dt(fam, &cc, t).unwrap());
                        }
                    }
                    for (t, p) in [(150.0, 1e5), (300.0, 5e6)] {
                        chk!($wk(&raw const c, t, p), wilson::wilson_k(&cc, t, p).unwrap());
                        chk!($wl(&raw const c, t, p), wilson::wilson_ln_k(&cc, t, p).unwrap());
                        chk!($wp(&raw const c, t), wilson::wilson_pressure(&cc, t).unwrap());
                    }
                    let (x, sh): ([T; 2], [T; 2]) = ([0.4, 0.6], [-5e-6, 1e-6]);
                    chk!($tv(x.as_ptr(), 2, sh.as_ptr(), 2, 1e-4), volume::translated_volume(&x, &sh, 1e-4).unwrap());
                    chk!($lp(1e-6, 300.0, 5e6), volume::ln_phi_shift::<T>(1e-6, 300.0, 5e6).unwrap());
                }
                #[test]
                fn exact_values() {
                    let c = comp(190.564, 4.5992e6, 0.011_42);
                    chk!($oa(0), 0.421_875); chk!($ob(0), 0.125);
                    chk!($mf(2, 0.0), 0.37464); chk!($al(2, 0.2, 1.0), 1.0);
                    chk!($wk(&raw const c, 190.564, 4.5992e6), 1.0); chk!($wp(&raw const c, 190.564), 4.5992e6);
                }
                #[test]
                fn error_codes() {
                    let c = comp(190.564, 4.5992e6, 0.011_42);
                    code!(513, $mf(2, 4.0));
                    code!(769, $al(2, 0.2, 0.0));
                    code!(769, $pa(2, &raw const c, -1.0));
                    for bad in [comp(0.0, 4.5e6, 0.1), comp(190.0, T::NAN, 0.1), comp(190.0, 4.5e6, 4.0)] { code!(513, $pa(2, &raw const bad, 300.0)); }
                    let zp = comp(190.0, 0.0, 0.1);
                    code!(257, $wk(&raw const zp, 300.0, 1e5));
                    code!(769, $wk(&raw const c, 300.0, 0.0));
                    code!(257, $oa(4));
                    code!(257, $mf(-1, 0.2));
                    let x: [T; 1] = [1.0];
                    code!(257, $tv(x.as_ptr(), 0, x.as_ptr(), 1, 1e-4));
                    code!(769, $tv(x.as_ptr(), 1, x.as_ptr(), 2, 1e-4));
                    code!(1281, $tv(x.as_ptr(), 1, x.as_ptr(), 1, T::NAN));
                    code!(257, $lp(T::NAN, 300.0, 5e6));
                    code!(513, $lp(1e-6, 0.0, 5e6));
                    let big = comp($big, $small, 0.0);
                    code!(2, $pa(0, &raw const big, $big));
                }
                #[test]
                fn null_pointers() {
                    let c = comp(190.564, 4.5992e6, 0.011_42);
                    let mut o: T = 7.0;
                    assert_eq!(s!($pa(9, core::ptr::null(), 300.0, core::ptr::null_mut(), core::ptr::null_mut())), 516);
                    assert_eq!(s!($pa(2, &raw const c, 300.0, core::ptr::null_mut(), core::ptr::null_mut())), 1028);
                    assert_eq!(s!($oa(0, core::ptr::null_mut(), core::ptr::null_mut())), 516);
                    assert_eq!(s!($pa(2, core::ptr::null(), 300.0, &raw mut o, core::ptr::null_mut())), 516);
                    assert_eq!(o, 7.0);
                }
            }
        };
    }
    suite!(f64_tests, f64, 1e300, 1e-300, [rm_cubiceos_omega_a, rm_cubiceos_omega_b, rm_cubiceos_m_factor, rm_cubiceos_alpha, rm_cubiceos_pure_a, rm_cubiceos_pure_da_dt, rm_cubiceos_pure_b, rm_cubiceos_wilson_k, rm_cubiceos_wilson_ln_k, rm_cubiceos_wilson_pressure, rm_cubiceos_translated_volume, rm_cubiceos_ln_phi_shift]);
    suite!(f32_tests, f32, 1e30, 1e-30, [rm_cubiceos_omega_a_f32, rm_cubiceos_omega_b_f32, rm_cubiceos_m_factor_f32, rm_cubiceos_alpha_f32, rm_cubiceos_pure_a_f32, rm_cubiceos_pure_da_dt_f32, rm_cubiceos_pure_b_f32, rm_cubiceos_wilson_k_f32, rm_cubiceos_wilson_ln_k_f32, rm_cubiceos_wilson_pressure_f32, rm_cubiceos_translated_volume_f32, rm_cubiceos_ln_phi_shift_f32]);
    macro_rules! call {
        ($f:ident($($a:expr),*)) => { s!($f($($a,)* core::ptr::null_mut())) };
    }
    macro_rules! mixture_suite {
        ($m:ident, $T:ty, [$mc:ident, $mp:ident, $rd:ident, $zr:ident, $zp:ident, $rr:ident]) => {
            mod $m {
                use super::*;
                type T = $T;
                fn comps() -> [RmCubiceosComponent<T>; 2] {
                    [RmCubiceosComponent { tc: 190.564, pc: 4.5992e6, omega: 0.011_42 },
                     RmCubiceosComponent { tc: 425.125, pc: 3.796e6, omega: 0.201 }]
                }
                fn mixture(c: &[RmCubiceosComponent<T>]) -> RmCubiceosMixture<T> {
                    RmCubiceosMixture { comps: c.as_ptr(), comps_len: c.len(), kij: core::ptr::null(), kij_len: 0, family: 2 }
                }
                fn marker() -> RmCubiceosMixParams<T> { RmCubiceosMixParams { a: 7.0, b: 8.0, da_dt: 9.0 } }
                #[test]
                fn mixture_bits_of_the_core() {
                    let c = comps(); let m = mixture(&c); let cc = c.map(|v| component(&v));
                    let cm = core_eos::Mixture::new(Family::Pr, &cc, &[]).unwrap();
                    let x = [0.4, 0.6];
                    assert_eq!(call!($mc(&raw const m)), 0);
                    for t in [250.0, 300.0] {
                        let mut o = marker(); let mut w = [7.0; 8]; let mut cw = [0.0; 6];
                        let want = core_eos::mixture_params(&cm, &x, t, &mut cw).unwrap();
                        assert_eq!(call!($mp(&raw const m, x.as_ptr(), 2, t, w.as_mut_ptr(), 8, &raw mut o)), 0);
                        assert_eq!([o.a, o.b, o.da_dt].map(T::to_bits), [want.a, want.b, want.da_dt].map(T::to_bits));
                        for (got, want) in w.iter().zip(cw) { assert_eq!(got.to_bits(), want.to_bits()); }
                        assert_eq!(&w[6..], &[7.0; 2]);
                        let mut r = RmCubiceosReducedValues { a: 7.0, b: 8.0 };
                        assert_eq!(call!($rd(&raw const o, 300.0, 5e6, &raw mut r)), 0);
                        let cr = want.reduced(300.0, 5e6);
                        assert_eq!([r.a, r.b].map(T::to_bits), [cr.a, cr.b].map(T::to_bits));
                        for f in 0..4 {
                            for (a, b) in [(0.0, 0.01), (r.a, r.b)] {
                                let mut roots = RmCubiceosRoots { count: 99, z: [7.0; 3] };
                                let expected = core_eos::z_roots(family(f).unwrap(), a, b).unwrap();
                                assert_eq!(call!($zr(f, a, b, &raw mut roots)), 0);
                                assert_eq!(roots.count, expected.count);
                                assert_eq!(roots.z.map(T::to_bits), expected.z.map(T::to_bits));
                                for ph in 0..3 { chk!($zp(f, a, b, ph), core_eos::z_phase(family(f).unwrap(), a, b, phase(ph).unwrap()).unwrap()); }
                            }
                        }
                    }
                    let z = [0.75, 0.25]; let k = [2.0, 0.5];
                    chk!($rr(z.as_ptr(), 2, k.as_ptr(), 2), core_eos::rachford_rice(&z, &k).unwrap());
                    let z = [1.0; 65]; let k = core::array::from_fn::<_, 65, _>(|i| if i == 0 { 0.5 } else { 2.0 });
                    chk!($rr(z.as_ptr(), 65, k.as_ptr(), 65), core_eos::rachford_rice(&z, &k).unwrap());
                }
                #[test]
                fn mixture_fields_and_details() {
                    let c = comps(); let mut m = mixture(&c); let kij = [0.0, 0.02, 0.03, 0.0];
                    for (code, field, reason, bad) in [
                        (257, "kij", "needs n * n finite entries < 1, symmetric, 0 on the diagonal (or none)", RmCubiceosMixture { kij: kij.as_ptr(), kij_len: 4, ..m }),
                        (260, "comps", "the pointer is null", RmCubiceosMixture { comps: core::ptr::null(), ..m }),
                    ] {
                        let mut d = dirty();
                        assert_eq!(s!($mc(&raw const bad, &raw mut d)), code);
                        detail_is(&d, code, field, reason);
                        assert_eq!(call!($mc(&raw const bad)), code);
                    }
                    for (len, code) in [(0, 257), (65, 257)] {
                        m.comps_len = len; assert_eq!(call!($mc(&raw const m)), code);
                    }
                    m = mixture(&c); m.family = 7; assert_eq!(call!($mc(&raw const m)), 257);
                    let mut bad = c; bad[0].tc = 0.0; m = mixture(&bad);
                    assert_eq!(call!($mc(&raw const m)), 257);
                    assert_eq!(call!($mc(core::ptr::null())), 260);
                    for len in [0, 2] {
                        m = mixture(&c); m.comps = core::ptr::null(); m.comps_len = len;
                        assert_eq!(call!($mc(&raw const m)), 260);
                    }
                    m = mixture(&c); m.kij_len = 4; assert_eq!(call!($mc(&raw const m)), 260);
                    detail_case!(513, "a", "must be finite and at least 0", $zp(2, -1.0, 0.01, 0));
                    let mut roots = RmCubiceosRoots { count: 99, z: [7.0; 3] }; let mut d = dirty();
                    assert_eq!(s!($zr(2, -1.0, 0.01, &raw mut roots, &raw mut d)), 513);
                    detail_is(&d, 513, "a", "must be finite and at least 0");
                    assert_eq!(call!($zr(2, -1.0, 0.01, &raw mut roots)), 513);
                    assert_eq!(roots, RmCubiceosRoots { count: 99, z: [7.0; 3] });
                }
                #[test]
                fn mixture_errors_preserve_outputs() {
                    let c = comps(); let m = mixture(&c); let x = [0.4, 0.6];
                    let mut w = [7.0; 6]; let mut o = marker();
                    for (len, t, wl, code) in [(1, 300.0, 6, 513), (2, 0.0, 6, 1025), (2, 300.0, 5, 1281), (2, 1e6, 6, 1025)] {
                        assert_eq!(call!($mp(&raw const m, x.as_ptr(), len, t, w.as_mut_ptr(), wl, &raw mut o)), code);
                        assert_eq!(o, marker()); assert_eq!(w, [7.0; 6]);
                    }
                    assert_eq!(call!($mp(&raw const m, core::ptr::null(), 2, 300.0, w.as_mut_ptr(), 6, &raw mut o)), 516);
                    for len in [0, 6] { assert_eq!(call!($mp(&raw const m, x.as_ptr(), 2, 300.0, core::ptr::null_mut(), len, &raw mut o)), 1284); }
                    assert_eq!(call!($mp(&raw const m, x.as_ptr(), 2, 300.0, w.as_mut_ptr(), 6, core::ptr::null_mut())), 1796);
                    assert_eq!(o, marker()); assert_eq!(w, [7.0; 6]);
                    for (a, b, code) in [(-1.0, 0.01, 513), (0.0, 0.0, 769)] {
                        let mut r = RmCubiceosRoots { count: 99, z: [7.0; 3] };
                        assert_eq!(call!($zr(2, a, b, &raw mut r)), code);
                        assert_eq!(r, RmCubiceosRoots { count: 99, z: [7.0; 3] });
                    }
                    code!(1025, $zp(2, -1.0, 0.0, 3));
                    assert_eq!(call!($zp(2, 0.0, 0.01, 0, core::ptr::null_mut())), 1284);
                    let k = [2.0, 3.0]; code!(769, $rr(x.as_ptr(), 2, k.as_ptr(), 2));
                    code!(257, $rr(x.as_ptr(), 0, k.as_ptr(), 0));
                    let mut r = RmCubiceosReducedValues { a: 7.0, b: 8.0 };
                    assert_eq!(call!($rd(core::ptr::null(), 300.0, 5e6, &raw mut r)), 260);
                    assert_eq!(r, RmCubiceosReducedValues { a: 7.0, b: 8.0 });
                    assert_eq!(call!($rd(&raw const o, 300.0, 5e6, core::ptr::null_mut())), 1028);
                }
                #[test]
                fn maximum_mixture_and_large_work() {
                    let c = [comps()[0]; 64]; let m = mixture(&c); let cc = c.map(|v| component(&v));
                    let cm = core_eos::Mixture::new(Family::Pr, &cc, &[]).unwrap();
                    let x = [1.0; 64]; let mut w = [7.0; 195]; let mut cw = [0.0; 192]; let mut o = marker();
                    let want = core_eos::mixture_params(&cm, &x, 300.0, &mut cw).unwrap();
                    assert_eq!(call!($mc(&raw const m)), 0);
                    assert_eq!(call!($mp(&raw const m, x.as_ptr(), 64, 300.0, w.as_mut_ptr(), 195, &raw mut o)), 0);
                    assert_eq!([o.a, o.b, o.da_dt].map(T::to_bits), [want.a, want.b, want.da_dt].map(T::to_bits));
                    for (got, want) in w.iter().zip(cw) { assert_eq!(got.to_bits(), want.to_bits()); }
                    assert_eq!(&w[192..], &[7.0; 3]);
                }
                #[test]
                fn mixture_layout() {
                    type M = RmCubiceosMixParams<T>; type R = RmCubiceosReducedValues<T>;
                    assert_eq!((size_of::<M>(), offset_of!(M, a), offset_of!(M, b), offset_of!(M, da_dt)), (3 * size_of::<T>(), 0, size_of::<T>(), 2 * size_of::<T>()));
                    assert_eq!((size_of::<R>(), offset_of!(R, a), offset_of!(R, b)), (2 * size_of::<T>(), 0, size_of::<T>()));
                    #[cfg(target_pointer_width = "64")]
                    {
                        type Mix = RmCubiceosMixture<T>; type Roots = RmCubiceosRoots<T>;
                        assert_eq!((size_of::<Mix>(), offset_of!(Mix, comps), offset_of!(Mix, comps_len), offset_of!(Mix, kij), offset_of!(Mix, kij_len), offset_of!(Mix, family)), (40, 0, 8, 16, 24, 32));
                        assert_eq!((size_of::<Roots>(), offset_of!(Roots, count), offset_of!(Roots, z)), (if size_of::<T>() == 8 { 32 } else { 24 }, 0, 8));
                    }
                }
            }
        };
    }
    mixture_suite!(mixture_f64, f64, [rm_cubiceos_mixture_check, rm_cubiceos_mixture_params, rm_cubiceos_reduced, rm_cubiceos_z_roots, rm_cubiceos_z_phase, rm_cubiceos_rachford_rice]);
    mixture_suite!(mixture_f32, f32, [rm_cubiceos_mixture_check_f32, rm_cubiceos_mixture_params_f32, rm_cubiceos_reduced_f32, rm_cubiceos_z_roots_f32, rm_cubiceos_z_phase_f32, rm_cubiceos_rachford_rice_f32]);
    #[test]
    fn detail_layout() {
        type D = RmCubiceosErrorDetail;
        assert_eq!(size_of::<D>(), 208);
        assert_eq!([offset_of!(D, code), offset_of!(D, set), offset_of!(D, expected),
            offset_of!(D, found), offset_of!(D, index), offset_of!(D, expected_value),
            offset_of!(D, found_value), offset_of!(D, field), offset_of!(D, reason)],
            [0, 4, 8, 16, 24, 32, 40, 48, 80]);
        assert_eq!([RM_CUBICEOS_DETAIL_EXPECTED, RM_CUBICEOS_DETAIL_FOUND, RM_CUBICEOS_DETAIL_INDEX,
            RM_CUBICEOS_DETAIL_EXPECTED_VALUE, RM_CUBICEOS_DETAIL_FOUND_VALUE], [1, 2, 4, 8, 16]);
    }
    #[test]
    fn fault_mapping_and_text() {
        for (inputs, code) in [(&["family", "comp", "t", "out"][..], 513), (&["mixture", "x"][..], 257), (&["x", "out"][..], 1)] {
            detail_is(&fault_of(&Error::InvalidInput { name: "pc", reason: "r" }, inputs).detail(), code, "pc", "r");
        }
        for (e, code) in [(Error::NoValue { reason: "nv" }, 2), (Error::NoConvergence { reason: "nc" }, 3)] {
            let reason = match e { Error::NoValue { reason } | Error::NoConvergence { reason } => reason, _ => "" };
            detail_is(&fault_of(&e, &[]).detail(), code, "", reason);
        }
        let a31 = "1234567890123456789012345678901";
        let a32 = "12345678901234567890123456789012";
        let a40 = "1234567890123456789012345678901234567890";
        let unicode = "123456789012345678901234567890é";
        for (src, want) in [(a31, a31), (a32, a31), (a40, a31), (unicode, "123456789012345678901234567890")] {
            let d = Fault { code: 1, field: src, reason: src }.detail();
            detail_is(&d, 1, want, src);
        }
        #[cfg(feature = "std")]
        for (src, length) in [("a".repeat(127), 127), ("a".repeat(128), 127), (format!("{}é", "a".repeat(126)), 126)] {
            let mut buf = [0; 128]; copy_text(&mut buf, &src); text(&buf, &src[..length]);
        }
        let mapped = run(&["family", "comp"], || Err(Fail::At(4, "tc", "r")));
        detail_is(&mapped.unwrap_err().detail(), 516, "tc", "r");
    }
    #[cfg(feature = "std")]
    #[test]
    fn panic_details() {
        let result = run(&[], || std::panic::resume_unwind(Box::new(())));
        let mut d = dirty();
        assert_eq!(finish(result, &raw mut d), 5);
        detail_is(&d, 5, "", "the library had an internal error");
    }
    #[test]
    fn error_code_rules() {
        let inv = |name| Error::InvalidInput { name, reason: "r" };
        assert_eq!(error_code(&Error::NoConvergence { reason: "r" }, &["x"]), 3);
        assert_eq!(error_code(&inv("pc"), &["family", "comp", "t", "out"]), 513);
        assert_eq!(error_code(&inv("pc"), &["mixture", "x"]), 257);
        assert_eq!(error_code(&inv("pc"), &["x", "out"]), 1);
        assert_eq!(error_code(&inv("omega"), &["family", "omega", "out"]), 513);
    }
    #[test]
    fn kinds_and_version() {
        assert_eq!([0, 2, 769].map(|c| rm_cubiceos_error_kind(c)), [0, 2, 1]);
        let names = ["ok", "invalid_input", "no_value", "no_convergence", "null_pointer", "panic", "unknown_error"];
        for (code, name) in (0..).zip(names).chain([(769, "invalid_input"), (99, "unknown")]) {
            // SAFETY: the function returns a pointer to a static C string.
            let got = unsafe { core::ffi::CStr::from_ptr(rm_cubiceos_error_kind_name(code)) };
            assert_eq!(got.to_str().unwrap(), name);
        }
        // SAFETY: the function returns a pointer to a static C string.
        let v = unsafe { core::ffi::CStr::from_ptr(rm_cubiceos_version()) };
        assert_eq!(v.to_str().unwrap(), core_eos::VERSION);
    }
    #[test]
    fn layout() {
        type C8 = RmCubiceosComponent<f64>;
        type C4 = RmCubiceosComponent<f32>;
        assert_eq!((size_of::<C8>(), offset_of!(C8, pc), offset_of!(C8, omega)), (24, 8, 16));
        assert_eq!((size_of::<C4>(), offset_of!(C4, pc), offset_of!(C4, omega)), (12, 4, 8));
    }
    macro_rules! thermo_suite {
        ($m:ident, $T:ty, [$lp:ident, $rh:ident, $rs:ident, $rg:ident, $pr:ident, $pc:ident, $tp:ident, $st:ident, $fl:ident]) => {
            mod $m {
                use super::*;
                type T = $T;
                fn comps() -> [RmCubiceosComponent<T>; 2] {
                    [(190.564_f32, 4.5992e6_f32, 0.011_42_f32), (425.125_f32, 3.796e6_f32, 0.201_f32)]
                        .map(|(tc, pc, omega)| RmCubiceosComponent { tc: T::from(tc), pc: T::from(pc), omega: T::from(omega) })
                }
                fn mixture(c: &[RmCubiceosComponent<T>]) -> RmCubiceosMixture<T> {
                    RmCubiceosMixture { comps: c.as_ptr(), comps_len: c.len(), kij: core::ptr::null(), kij_len: 0, family: 2 }
                }
                fn marker() -> RmCubiceosFlash<T> { RmCubiceosFlash { v: 7.0, z_liquid: 8.0, z_vapor: 9.0, phase: -9, iterations: 99 } }
                #[test]
                fn coefficients_residuals_and_pressure_match_core_bits() {
                    let c = comps(); let m = mixture(&c); let cc = c.map(|v| component(&v));
                    let cm = Mixture::new(Family::Pr, &cc, &[]).unwrap(); let x = [0.4, 0.6]; let mut w = [0.0; 6];
                    let r = mixing::mixture_params(&cm, &x, 300.0, &mut w).unwrap().reduced(300.0, 5e6);
                    let z = roots::z_phase(Family::Pr, r.a, r.b, Phase::Vapor).unwrap();
                    let mut o = [7.0; 3]; let mut want = [0.0; 2];
                    core_eos::ln_phi(&cm, &x, 300.0, 5e6, z, &mut w, &mut want).unwrap();
                    assert_eq!(call!($lp(&raw const m, x.as_ptr(), 2, 300.0, 5e6, z, o.as_mut_ptr(), 3)), 0);
                    assert_eq!(o.map(T::to_bits), [want[0], want[1], 7.0].map(T::to_bits));
                    chk!($rh(&raw const m, x.as_ptr(), 2, 300.0, 5e6, z), core_eos::residual_enthalpy(&cm, &x, 300.0, 5e6, z, &mut w).unwrap());
                    chk!($rs(&raw const m, x.as_ptr(), 2, 300.0, 5e6, z), core_eos::residual_entropy(&cm, &x, 300.0, 5e6, z, &mut w).unwrap());
                    chk!($rg(&raw const m, x.as_ptr(), 2, 300.0, 5e6, z), core_eos::residual_gibbs(&cm, &x, 300.0, 5e6, z, &mut w).unwrap());
                    chk!($pr(&raw const m, x.as_ptr(), 2, 300.0, 1e-3), core_eos::pressure(&cm, &x, 300.0, 1e-3, &mut w).unwrap());
                }
                #[test]
                fn phase_compositions_match_core_and_endpoint() {
                    let z = [0.75, 0.25]; let k = [2.0, 0.5];
                    for v in [0.0, 0.5] {
                        let (mut x, mut y, mut cx, mut cy) = ([7.0; 3], [8.0; 3], [0.0; 2], [0.0; 2]);
                        core_eos::phase_compositions(&z, &k, v, &mut cx, &mut cy).unwrap();
                        assert_eq!(call!($pc(z.as_ptr(), 2, k.as_ptr(), 2, v, x.as_mut_ptr(), y.as_mut_ptr(), 3)), 0);
                        assert_eq!(x.map(T::to_bits), [cx[0], cx[1], 7.0].map(T::to_bits));
                        assert_eq!(y.map(T::to_bits), [cy[0], cy[1], 8.0].map(T::to_bits));
                        if v == 0.0 { assert_eq!(cx, [0.75, 0.25]); assert_eq!(cy, [1.5, 0.125]); }
                    }
                }
                #[test]
                fn stability_and_flash_match_core_bits() {
                    let c = comps(); let m = mixture(&c); let cc = c.map(|v| component(&v));
                    let cm = Mixture::new(Family::Pr, &cc, &[]).unwrap(); let z = [0.4, 0.6]; let trial = [0.6, 0.4];
                    for (t, p) in [(250.0, 3e6), (300.0, 1e6)] {
                        let mut work = [0.0; 12]; let mut o: T = 7.0; let mut out = [8.0; 3]; let mut want = [0.0; 2];
                        let expected = core_eos::fugacity::tangent_plane_distance(&cm, &z, &trial, t, p, &mut work);
                        let code = call!($tp(&raw const m, z.as_ptr(), 2, trial.as_ptr(), 2, t, p, &raw mut o));
                        match expected { Ok(v) => { assert_eq!(code, 0); assert_eq!(o.to_bits(), v.to_bits()); }, Err(e) => { assert_eq!(code, error_code(&e, &["mixture", "z", "z_len", "w", "w_len", "t", "p", "out"])); assert_eq!(o, 7.0); } }
                        let expected = core_eos::fugacity::stability_test(&cm, &z, t, p, &mut work, &mut want); o = 7.0;
                        let code = call!($st(&raw const m, z.as_ptr(), 2, t, p, out.as_mut_ptr(), 3, &raw mut o));
                        match expected { Ok(v) => { assert_eq!(code, 0); assert_eq!(o.to_bits(), v.to_bits()); assert_eq!(out.map(T::to_bits), [want[0], want[1], 8.0].map(T::to_bits)); }, Err(e) => { assert_eq!(code, error_code(&e, &["mixture", "z", "z_len", "t", "p", "out", "out_len", "tm"])); assert_eq!(out, [8.0; 3]); assert_eq!(o, 7.0); } }
                    }
                    for (t, p, two_phase) in [(250.0, 3e6, true), (300.0, 5e6, false)] {
                        let (mut x, mut y, mut cx, mut cy) = ([7.0; 3], [8.0; 3], [0.0; 2], [0.0; 2]); let mut work = [0.0; 12]; let mut o = marker();
                        let want = core_eos::pt_flash(&cm, &z, t, p, &mut work, &mut cx, &mut cy).unwrap();
                        assert_eq!(call!($fl(&raw const m, z.as_ptr(), 2, t, p, x.as_mut_ptr(), y.as_mut_ptr(), 3, &raw mut o)), 0);
                        assert_eq!([o.v, o.z_liquid, o.z_vapor].map(T::to_bits), [want.v, want.z_liquid, want.z_vapor].map(T::to_bits));
                        assert_eq!((o.phase, o.iterations), (flash_phase_code(want.phase), want.iterations));
                        assert_eq!(x.map(T::to_bits), [cx[0], cx[1], 7.0].map(T::to_bits)); assert_eq!(y.map(T::to_bits), [cy[0], cy[1], 8.0].map(T::to_bits));
                        if two_phase { assert_eq!(o.phase, RM_CUBICEOS_FLASH_TWO_PHASE); }
                    }
                    let mut tm = 7.0; let mut out = [8.0; 2]; let pure = [2.0, 0.0];
                    chk!($tp(&raw const m, z.as_ptr(), 2, z.as_ptr(), 2, 300.0, 1e6), 0.0);
                    assert_eq!(call!($st(&raw const m, pure.as_ptr(), 2, 300.0, 1e6, out.as_mut_ptr(), 2, &raw mut tm)), 0);
                    assert_eq!(tm, 0.0); assert_eq!(out, [1.0, 0.0]);
                }
                #[test]
                fn errors_preserve_every_output() {
                    let c = comps(); let m = mixture(&c); let z = [0.4, 0.6]; let zero = [0.0; 2]; let k = [2.0, 0.5];
                    let mut out = [7.0; 2]; let mut y = [8.0; 2]; let mut tm = 9.0; let mut f = marker();
                    for (root, len, code) in [(1e-12, 2, 1537), (1.0, 1, 1793)] { assert_eq!(call!($lp(&raw const m, z.as_ptr(), 2, 300.0, 5e6, root, out.as_mut_ptr(), len)), code); assert_eq!(out, [7.0; 2]); }
                    code!(1281, $rg(&raw const m, z.as_ptr(), 2, 300.0, 0.0, 1.0));
                    code!(1281, $pr(&raw const m, z.as_ptr(), 2, 300.0, 1e-6));
                    for (feed, trial, t, p, code) in [(&zero, &z, 300.0, 1e6, 513), (&z, &zero, 300.0, 1e6, 1025), (&z, &z, 0.0, 1e6, 1537), (&z, &z, 300.0, 0.0, 1793), (&[1.0, 0.0], &[1.0, 1.0], 300.0, 1e6, 2)] {
                        assert_eq!(call!($tp(&raw const m, feed.as_ptr(), 2, trial.as_ptr(), 2, t, p, &raw mut tm)), code); assert_eq!(tm, 9.0);
                    }
                    for (zl, t, p, len, code) in [(1, 300.0, 1e6, 2, 513), (2, 0.0, 1e6, 2, 1025), (2, 300.0, 0.0, 2, 1281), (2, 300.0, 1e6, 1, 1537)] {
                        assert_eq!(call!($st(&raw const m, z.as_ptr(), zl, t, p, out.as_mut_ptr(), len, &raw mut tm)), code); assert_eq!(out, [7.0; 2]); assert_eq!(tm, 9.0);
                    }
                    let large = [1.0; 65];
                    for (feed, v, len, code) in [(&z[..], 2.0, 2, 1281), (&z[..], 0.0, 1, 1537), (&large[..], 0.0, 2, 257)] {
                        assert_eq!(call!($pc(feed.as_ptr(), feed.len(), k.as_ptr(), 2, v, out.as_mut_ptr(), y.as_mut_ptr(), len)), code); assert_eq!(out, [7.0; 2]); assert_eq!(y, [8.0; 2]);
                    }
                    for (zl, p, len, code) in [(2, 0.0, 2, 1281), (1, 5e6, 2, 513), (2, 5e6, 1, 1537)] {
                        assert_eq!(call!($fl(&raw const m, z.as_ptr(), zl, 300.0, p, out.as_mut_ptr(), y.as_mut_ptr(), len, &raw mut f)), code); assert_eq!(out, [7.0; 2]); assert_eq!(y, [8.0; 2]); assert_eq!(f, marker());
                    }
                    let kij = [0.0, 0.02, 0.03, 0.0]; let bad = RmCubiceosMixture { kij: kij.as_ptr(), kij_len: 4, ..m };
                    assert_eq!(call!($fl(&raw const bad, z.as_ptr(), 2, 300.0, 5e6, out.as_mut_ptr(), y.as_mut_ptr(), 2, &raw mut f)), 257);
                    assert_eq!(out, [7.0; 2]); assert_eq!(y, [8.0; 2]); assert_eq!(f, marker());
                }
                #[test]
                fn nulls_and_error_detail() {
                    let c = comps(); let m = mixture(&c); let z = [0.4, 0.6]; let k = [2.0, 0.5]; let mut out = [7.0; 2]; let mut y = [8.0; 2];
                    for len in [0, 2] { assert_eq!(call!($lp(&raw const m, z.as_ptr(), 2, 300.0, 5e6, 1.0, core::ptr::null_mut(), len)), 1796); }
                    assert_eq!(call!($rh(&raw const m, z.as_ptr(), 2, 300.0, 5e6, 1.0, core::ptr::null_mut())), 1796);
                    assert_eq!(call!($pc(z.as_ptr(), 2, k.as_ptr(), 2, 0.0, out.as_mut_ptr(), core::ptr::null_mut(), 2)), 1796);
                    assert_eq!(call!($fl(&raw const m, z.as_ptr(), 2, 300.0, 5e6, out.as_mut_ptr(), y.as_mut_ptr(), 2, core::ptr::null_mut())), 2308);
                    let mut tm = 9.0;
                    assert_eq!(call!($tp(&raw const m, z.as_ptr(), 2, core::ptr::null(), 2, 300.0, 1e6, &raw mut tm)), 1028);
                    assert_eq!(call!($st(&raw const m, z.as_ptr(), 2, 300.0, 1e6, out.as_mut_ptr(), 2, core::ptr::null_mut())), 2052);
                    let mut d = dirty();
                    assert_eq!(s!($lp(&raw const m, z.as_ptr(), 2, 300.0, 5e6, 1e-12, out.as_mut_ptr(), 2, &raw mut d)), 1537);
                    detail_is(&d, 1537, "z", "must be greater than B");
                    assert_eq!(call!($lp(&raw const m, z.as_ptr(), 2, 300.0, 5e6, 1e-12, out.as_mut_ptr(), 2)), 1537);
                    assert_eq!(out, [7.0; 2]); assert_eq!(y, [8.0; 2]); assert_eq!(tm, 9.0);
                }
                #[test]
                fn flash_layout_and_phase_codes() {
                    type F = RmCubiceosFlash<T>;
                    let n = size_of::<T>();
                    assert_eq!((size_of::<F>(), offset_of!(F, v), offset_of!(F, z_liquid), offset_of!(F, z_vapor), offset_of!(F, phase), offset_of!(F, iterations)), (3 * n + 8, 0, n, 2 * n, 3 * n, 3 * n + 4));
                    assert_eq!([FlashPhase::Liquid, FlashPhase::Vapor, FlashPhase::TwoPhase, FlashPhase::Single].map(flash_phase_code), [RM_CUBICEOS_FLASH_LIQUID, RM_CUBICEOS_FLASH_VAPOR, RM_CUBICEOS_FLASH_TWO_PHASE, RM_CUBICEOS_FLASH_SINGLE]);
                    assert_eq!(RM_CUBICEOS_FLASH_UNKNOWN, -1);
                }
            }
        };
    }
    thermo_suite!(thermo_f64, f64, [rm_cubiceos_ln_phi, rm_cubiceos_residual_enthalpy, rm_cubiceos_residual_entropy, rm_cubiceos_residual_gibbs, rm_cubiceos_pressure, rm_cubiceos_phase_compositions, rm_cubiceos_tangent_plane_distance, rm_cubiceos_stability_test, rm_cubiceos_pt_flash]);
    thermo_suite!(thermo_f32, f32, [rm_cubiceos_ln_phi_f32, rm_cubiceos_residual_enthalpy_f32, rm_cubiceos_residual_entropy_f32, rm_cubiceos_residual_gibbs_f32, rm_cubiceos_pressure_f32, rm_cubiceos_phase_compositions_f32, rm_cubiceos_tangent_plane_distance_f32, rm_cubiceos_stability_test_f32, rm_cubiceos_pt_flash_f32]);

}
