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
}
#[rustfmt::skip]
macro_rules! is_null {
    (in_real, $a:ident) => { $a.is_null() };
    (out_real, $a:ident) => { $a.is_null() };
    (in_component, $a:ident) => { $a.is_null() };
    ($k:ident, $a:ident) => { false };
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
                unsafe { $ad::<$t>($($a),*) }
            });
            finish(result, detail)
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

#[rustfmt::skip]
mod adapters {
    use super::{Component, Error, Fail, Float, RmCubiceosComponent, component, eos, fam, volume, wilson};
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
}
use adapters::{
    a_alpha, a_ln_phi_shift, a_m_factor, a_omega_a, a_omega_b, a_pure_a, a_pure_b, a_pure_da_dt,
    a_translated_volume, a_wilson_k, a_wilson_ln_k, a_wilson_pressure,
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
}
