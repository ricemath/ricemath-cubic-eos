//! Stateless C interface of `ricemath-cubic-eos`: no allocation, no stored state.
//!
//! A function that computes returns 0, or `kind + 256 * (position + 1)`, where `position` is
//! the 0-based place of the argument in the C parameter list, or the kind alone when no
//! argument applies. Outputs change only on success.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_cubic_eos::{Component, Error, Family, Float, eos, volume, wilson};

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

/// The family of a C code (0 to 3), or `None`.
#[must_use]
pub fn family(code: i32) -> Option<Family> {
    match code {
        RM_CUBICEOS_FAMILY_VAN_DER_WAALS => Some(Family::VanDerWaals),
        RM_CUBICEOS_FAMILY_SRK => Some(Family::Srk),
        RM_CUBICEOS_FAMILY_PR => Some(Family::Pr),
        RM_CUBICEOS_FAMILY_PR78 => Some(Family::Pr78),
        _ => None,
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

fn pack(kind: i32, position: Option<usize>) -> i32 {
    match position.and_then(|p| i32::try_from(p).ok()) {
        Some(p) => kind + 256 * (p + 1),
        None => kind,
    }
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

/// Why an adapter gave no value.
enum Fail {
    /// An error of the core.
    Core(Error),
    /// A kind at the C parameter of this name.
    At(i32, &'static str),
}

impl From<Error> for Fail {
    fn from(e: Error) -> Self {
        Self::Core(e)
    }
}

fn run<F: FnOnce() -> Result<(), Fail>>(names: &[&str], f: F) -> i32 {
    #[cfg(feature = "std")]
    let done = match std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)) {
        Ok(done) => done,
        Err(_) => return RM_CUBICEOS_PANIC,
    };
    #[cfg(not(feature = "std"))]
    let done = f();
    match done {
        Ok(()) => RM_CUBICEOS_OK,
        Err(Fail::Core(e)) => error_code(&e, names),
        Err(Fail::At(kind, name)) => pack(kind, position(names, name)),
    }
}

fn fam(code: i32) -> Result<Family, Fail> {
    family(code).ok_or(Fail::At(RM_CUBICEOS_INVALID_INPUT, "family"))
}

/// Reads through a caller pointer.
///
/// # Safety
/// `p` is valid for a read.
unsafe fn get<'a, T>(p: *const T) -> &'a T {
    // SAFETY: the caller guarantees that `p` is valid for a read.
    unsafe { &*p }
}

/// Writes through a caller pointer.
///
/// # Safety
/// `p` is valid for a write.
unsafe fn put<T>(p: *mut T, v: T) {
    // SAFETY: the caller guarantees that `p` is valid for a write.
    unsafe { p.write(v) }
}

/// Makes a slice from a caller pointer.
///
/// # Safety
/// `p` is non-null, aligned and valid for `n` reads.
unsafe fn slice<'a, T>(p: *const T, n: usize) -> &'a [T] {
    // SAFETY: the caller guarantees that `p` is valid for `n` reads.
    unsafe { core::slice::from_raw_parts(p, n) }
}

macro_rules! ty {
    (size, $t:ty) => { usize };
    (code, $t:ty) => { i32 };
    (real, $t:ty) => { $t };
    (in_real, $t:ty) => { *const $t };
    (out_real, $t:ty) => { *mut $t };
    (in_component, $t:ty) => { *const RmCubiceosComponent<$t> };
}

macro_rules! is_null {
    (size, $a:ident) => { false };
    (code, $a:ident) => { false };
    (real, $a:ident) => { false };
    (in_real, $a:ident) => { $a.is_null() };
    (out_real, $a:ident) => { $a.is_null() };
    (in_component, $a:ident) => { $a.is_null() };
}

macro_rules! export {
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
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name($($a: ty!($k, $t)),*) -> i32 {
            let names: &[&str] = &[$(stringify!($a)),*];
            $(
                if is_null!($k, $a) {
                    return pack(RM_CUBICEOS_NULL_POINTER, position(names, stringify!($a)));
                }
            )*
            // SAFETY: each pointer is non-null here; the caller guarantees its validity.
            run(names, || unsafe { $ad::<$t>($($a),*) })
        }
    };
}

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

unsafe fn a_omega_a<T: Float>(family: i32, out: *mut T) -> Result<(), Fail> {
    let v = eos::omega_a::<T>(fam(family)?);
    // SAFETY: `out` is non-null and valid by the contract of the export.
    unsafe { put(out, v) };
    Ok(())
}

unsafe fn a_omega_b<T: Float>(family: i32, out: *mut T) -> Result<(), Fail> {
    let v = eos::omega_b::<T>(fam(family)?);
    // SAFETY: `out` is non-null and valid by the contract of the export.
    unsafe { put(out, v) };
    Ok(())
}

unsafe fn a_m_factor<T: Float>(family: i32, omega: T, out: *mut T) -> Result<(), Fail> {
    let v = eos::m_factor(fam(family)?, omega)?;
    // SAFETY: `out` is non-null and valid by the contract of the export.
    unsafe { put(out, v) };
    Ok(())
}

unsafe fn a_alpha<T: Float>(family: i32, omega: T, tr: T, out: *mut T) -> Result<(), Fail> {
    let v = eos::alpha(fam(family)?, omega, tr)?;
    // SAFETY: `out` is non-null and valid by the contract of the export.
    unsafe { put(out, v) };
    Ok(())
}

unsafe fn a_pure_a<T: Float>(family: i32, comp: *const RmCubiceosComponent<T>, t: T, out: *mut T) -> Result<(), Fail> {
    let f = fam(family)?;
    // SAFETY: `comp` is non-null and valid by the contract of the export.
    let c = component(unsafe { get(comp) });
    let v = eos::pure_a(f, &c, t)?;
    // SAFETY: `out` is non-null and valid by the contract of the export.
    unsafe { put(out, v) };
    Ok(())
}

unsafe fn a_pure_da_dt<T: Float>(family: i32, comp: *const RmCubiceosComponent<T>, t: T, out: *mut T) -> Result<(), Fail> {
    let f = fam(family)?;
    // SAFETY: `comp` is non-null and valid by the contract of the export.
    let c = component(unsafe { get(comp) });
    let v = eos::pure_da_dt(f, &c, t)?;
    // SAFETY: `out` is non-null and valid by the contract of the export.
    unsafe { put(out, v) };
    Ok(())
}

unsafe fn a_pure_b<T: Float>(family: i32, comp: *const RmCubiceosComponent<T>, out: *mut T) -> Result<(), Fail> {
    let f = fam(family)?;
    // SAFETY: `comp` is non-null and valid by the contract of the export.
    let c = component(unsafe { get(comp) });
    let v = eos::pure_b(f, &c)?;
    // SAFETY: `out` is non-null and valid by the contract of the export.
    unsafe { put(out, v) };
    Ok(())
}

unsafe fn a_wilson_k<T: Float>(comp: *const RmCubiceosComponent<T>, t: T, p: T, out: *mut T) -> Result<(), Fail> {
    // SAFETY: `comp` is non-null and valid by the contract of the export.
    let c = component(unsafe { get(comp) });
    let v = wilson::wilson_k(&c, t, p)?;
    // SAFETY: `out` is non-null and valid by the contract of the export.
    unsafe { put(out, v) };
    Ok(())
}

unsafe fn a_wilson_ln_k<T: Float>(comp: *const RmCubiceosComponent<T>, t: T, p: T, out: *mut T) -> Result<(), Fail> {
    // SAFETY: `comp` is non-null and valid by the contract of the export.
    let c = component(unsafe { get(comp) });
    let v = wilson::wilson_ln_k(&c, t, p)?;
    // SAFETY: `out` is non-null and valid by the contract of the export.
    unsafe { put(out, v) };
    Ok(())
}

unsafe fn a_wilson_pressure<T: Float>(comp: *const RmCubiceosComponent<T>, t: T, out: *mut T) -> Result<(), Fail> {
    // SAFETY: `comp` is non-null and valid by the contract of the export.
    let c = component(unsafe { get(comp) });
    let v = wilson::wilson_pressure(&c, t)?;
    // SAFETY: `out` is non-null and valid by the contract of the export.
    unsafe { put(out, v) };
    Ok(())
}

unsafe fn a_translated_volume<T: Float>(x: *const T, x_len: usize, c: *const T, c_len: usize, v: T, out: *mut T) -> Result<(), Fail> {
    // SAFETY: `x` is non-null and valid for `x_len` reads by the contract of the export.
    let xs = unsafe { slice(x, x_len) };
    // SAFETY: `c` is non-null and valid for `c_len` reads by the contract of the export.
    let cs = unsafe { slice(c, c_len) };
    let r = volume::translated_volume(xs, cs, v)?;
    // SAFETY: `out` is non-null and valid by the contract of the export.
    unsafe { put(out, r) };
    Ok(())
}

unsafe fn a_ln_phi_shift<T: Float>(c: T, t: T, p: T, out: *mut T) -> Result<(), Fail> {
    let v = volume::ln_phi_shift(c, t, p)?;
    // SAFETY: `out` is non-null and valid by the contract of the export.
    unsafe { put(out, v) };
    Ok(())
}

/// The kind of a code.
#[unsafe(no_mangle)] pub extern "C" fn rm_cubiceos_error_kind(code: i32) -> i32 { code & 255 }

/// The name of the kind of a code, as a static C string.
#[unsafe(no_mangle)] pub extern "C" fn rm_cubiceos_error_kind_name(code: i32) -> *const c_char {
    match code & 255 {
        RM_CUBICEOS_OK => c"ok",
        RM_CUBICEOS_INVALID_INPUT => c"invalid_input",
        RM_CUBICEOS_NO_VALUE => c"no_value",
        RM_CUBICEOS_NO_CONVERGENCE => c"no_convergence",
        RM_CUBICEOS_NULL_POINTER => c"null_pointer",
        RM_CUBICEOS_PANIC => c"panic",
        RM_CUBICEOS_UNKNOWN_ERROR => c"unknown_error",
        _ => c"unknown",
    }
    .as_ptr()
}

static VERSION_C: [u8; ricemath_cubic_eos::VERSION.len() + 1] = const {
    let mut a = [0_u8; ricemath_cubic_eos::VERSION.len() + 1];
    let (head, _) = a.split_at_mut(ricemath_cubic_eos::VERSION.len());
    head.copy_from_slice(ricemath_cubic_eos::VERSION.as_bytes());
    a
};

/// The version of the library, as a static C string.
#[unsafe(no_mangle)] pub extern "C" fn rm_cubiceos_version() -> *const c_char { VERSION_C.as_ptr().cast::<c_char>() }
