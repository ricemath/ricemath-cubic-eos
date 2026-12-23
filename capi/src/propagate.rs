//! Uncertainty propagation exports: the `_propagate` form of the plain C functions.
//!
//! All real inputs are read from `value` and `std_dev` in the order of the plain function.
//! The optional `corr` is an N x N row-major matrix. Results are staged in locals, so an error
//! leaves every output unchanged.
use core::ffi::c_char;

use ricemath_cubic_eos::eos::{
    alpha_propagate, m_factor_propagate, pure_a_propagate, pure_da_dt_propagate,
};
use ricemath_cubic_eos::uncertain::{Propagated, UncertainError};
use ricemath_cubic_eos::{Family, Float};

use super::{Fault, RmCubiceosErrorDetail, family, fault_of, finish, pack};

/// Error kind: a standard deviation is negative, infinite or NaN.
pub const RM_CUBICEOS_BAD_STD_DEV: i32 = 7;
/// Error kind: the correlation matrix is not valid.
pub const RM_CUBICEOS_BAD_CORRELATION: i32 = 8;
/// Error kind: no output is available (a formula jump lies inside the uncertainty).
pub const RM_CUBICEOS_UNAVAILABLE: i32 = 9;
/// Note kind: an input is near a limit or corner.
pub const RM_CUBICEOS_NOTE_NEAR_LIMIT: i32 = 1;
/// Note kind: the output is not available.
pub const RM_CUBICEOS_NOTE_UNAVAILABLE: i32 = 2;

const NAMES: [&str; 8] = [
    "family",
    "value",
    "std_dev",
    "corr",
    "out_value",
    "out_std_dev",
    "out_grad",
    "out_note",
];

fn at(name: &str) -> Option<usize> {
    NAMES.iter().position(|n| *n == name)
}

fn null(name: &'static str) -> Fault {
    Fault {
        code: pack(4, at(name)),
        field: name,
        reason: "the pointer is null",
    }
}

fn fault_from(e: UncertainError) -> Fault {
    match e {
        UncertainError::BadStdDev { .. } => Fault {
            code: pack(RM_CUBICEOS_BAD_STD_DEV, at("std_dev")),
            field: "std_dev",
            reason: "std_dev is negative, infinite or NaN",
        },
        UncertainError::BadCorrelation { reason } => Fault {
            code: pack(RM_CUBICEOS_BAD_CORRELATION, at("corr")),
            field: "corr",
            reason,
        },
        UncertainError::Unavailable(u) => Fault {
            code: RM_CUBICEOS_UNAVAILABLE,
            field: "",
            reason: u.reason,
        },
        UncertainError::Plain(p) => {
            let mut f = fault_of(&p, &NAMES);
            if f.code == 1 {
                f.code = pack(1, at("value"));
            }
            f
        }
        _ => Fault {
            code: 6,
            field: "",
            reason: "unknown uncertainty error",
        },
    }
}

type Core<T, const N: usize> =
    fn(Family, [T; N], [T; N], Option<&[[T; N]; N]>) -> Result<Propagated<T, N>, UncertainError>;

struct Args<T> {
    family: i32,
    value: *const T,
    std_dev: *const T,
    corr: *const T,
    out_value: *mut T,
    out_std_dev: *mut T,
    out_grad: *mut T,
    out_note: *mut i32,
}

fn read<T: Float, const N: usize>(p: *const T) -> [T; N] {
    let mut a = [T::ZERO; N];
    for (i, d) in a.iter_mut().enumerate() {
        // SAFETY: the caller guarantees N readable elements behind a non-null pointer.
        *d = unsafe { p.wrapping_add(i).read() };
    }
    a
}

fn propagate<T: Float, const N: usize>(
    a: &Args<T>,
    names: [&'static str; N],
    core: Core<T, N>,
) -> Result<(), Fault> {
    for (p, n) in [
        (a.value.is_null(), "value"),
        (a.std_dev.is_null(), "std_dev"),
        (a.out_value.is_null(), "out_value"),
        (a.out_std_dev.is_null(), "out_std_dev"),
        (a.out_note.is_null(), "out_note"),
    ] {
        if p {
            return Err(null(n));
        }
    }
    let fam = family(a.family).ok_or(Fault {
        code: pack(1, at("family")),
        field: "family",
        reason: "the family code is not 0 to 3",
    })?;
    let x: [T; N] = read(a.value);
    let u: [T; N] = read(a.std_dev);
    let m = if a.corr.is_null() {
        None
    } else {
        let mut m = [[T::ZERO; N]; N];
        for (i, row) in m.iter_mut().enumerate() {
            for (j, d) in row.iter_mut().enumerate() {
                // SAFETY: the caller guarantees N * N readable elements behind a non-null corr.
                *d = unsafe { a.corr.wrapping_add(i * N + j).read() };
            }
        }
        Some(m)
    };
    let r = core(fam, x, u, m.as_ref()).map_err(fault_from)?;
    let note = r.output.warning.map_or(0, |w| {
        let pos = names.iter().position(|n| *n == w.input).unwrap_or(0);
        pack(RM_CUBICEOS_NOTE_NEAR_LIMIT, Some(pos))
    });
    // SAFETY: out_value is non-null and valid for one write; the call has no error left.
    unsafe { a.out_value.write(r.output.value) };
    // SAFETY: out_std_dev is non-null and valid for one write.
    unsafe { a.out_std_dev.write(r.output.std_dev) };
    // SAFETY: out_note is non-null and valid for one write.
    unsafe { a.out_note.write(note) };
    if !a.out_grad.is_null() {
        for (i, g) in r.gradient.iter().enumerate() {
            // SAFETY: a non-null out_grad is valid for N writes (one output row).
            unsafe { a.out_grad.wrapping_add(i).write(*g) };
        }
    }
    Ok(())
}

fn guarded<T: Float, const N: usize>(
    a: &Args<T>,
    names: [&'static str; N],
    core: Core<T, N>,
    detail: *mut RmCubiceosErrorDetail,
) -> i32 {
    #[cfg(feature = "std")]
    let r = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| propagate(a, names, core)))
        .unwrap_or(Err(Fault {
            code: super::RM_CUBICEOS_PANIC,
            field: "",
            reason: "the library had an internal error",
        }));
    #[cfg(not(feature = "std"))]
    let r = propagate(a, names, core);
    finish(r, detail)
}

macro_rules! export_propagate {
    ($doc:literal, $n64:ident, $n32:ident, $names:expr, $core:ident) => {
        export_propagate!(@one $doc, $n64, f64, $names, $core);
        export_propagate!(@one $doc, $n32, f32, $names, $core);
    };
    (@one $doc:literal, $name:ident, $t:ty, $names:expr, $core:ident) => {
        #[doc = $doc]
        ///
        /// # Safety
        ///
        /// `value` and `std_dev` are valid for the number of plain real inputs; `corr` is null or
        /// valid for the square of that number; `out_value`, `out_std_dev` and `out_note` are
        /// valid for one write; `out_grad` is null or valid for one row of that number.
        /// `detail` is null or valid for one write and overlaps no other argument.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            family: i32,
            value: *const $t,
            std_dev: *const $t,
            corr: *const $t,
            out_value: *mut $t,
            out_std_dev: *mut $t,
            out_grad: *mut $t,
            out_note: *mut i32,
            detail: *mut RmCubiceosErrorDetail,
        ) -> i32 {
            let a = Args { family, value, std_dev, corr, out_value, out_std_dev, out_grad, out_note };
            guarded(&a, $names, $core::<$t>, detail)
        }
    };
}

export_propagate!(
    "Propagates the standard deviation of `omega` into `m_factor`.",
    rm_cubiceos_m_factor_propagate,
    rm_cubiceos_m_factor_propagate_f32,
    ["omega"],
    m_factor_propagate
);
export_propagate!(
    "Propagates the standard deviations of `omega` and `tr` into `alpha`.",
    rm_cubiceos_alpha_propagate,
    rm_cubiceos_alpha_propagate_f32,
    ["omega", "tr"],
    alpha_propagate
);
export_propagate!(
    "Propagates the standard deviations of `tc`, `pc`, `omega` and `t` into `pure_a`.",
    rm_cubiceos_pure_a_propagate,
    rm_cubiceos_pure_a_propagate_f32,
    ["tc", "pc", "omega", "t"],
    pure_a_propagate
);
export_propagate!(
    "Propagates the standard deviations of `tc`, `pc`, `omega` and `t` into `pure_da_dt`.",
    rm_cubiceos_pure_da_dt_propagate,
    rm_cubiceos_pure_da_dt_propagate_f32,
    ["tc", "pc", "omega", "t"],
    pure_da_dt_propagate
);

/// The static text of a propagation note (0 normal, kind + 256 * (position + 1) otherwise).
#[unsafe(no_mangle)]
pub extern "C" fn rm_cubiceos_note_text(note: i32) -> *const c_char {
    let s: &'static [u8] = if note == 0 {
        b"normal: no warning\0"
    } else {
        match note & 255 {
            RM_CUBICEOS_NOTE_NEAR_LIMIT => {
                b"near_limit: an input is near a limit or a corner of the formula\0"
            }
            RM_CUBICEOS_NOTE_UNAVAILABLE => {
                b"unavailable: the output has a jump inside the uncertainty\0"
            }
            _ => b"unknown note\0",
        }
    };
    s.as_ptr().cast()
}
