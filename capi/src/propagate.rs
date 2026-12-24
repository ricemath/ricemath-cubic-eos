//! Uncertainty propagation exports: the `_propagate` form of the plain C functions.
//!
//! Argument order: the exact arguments of the plain function that are not measured numbers come
//! first, in plain order (`family`, `form`, `f1`, `f2`, `f3`, `phase`), then `value` and `std_dev`
//! (all measured inputs in plain order), `corr` (row-major, or null), `out_value` and
//! `out_std_dev` (one element per output), `out_grad` (row-major, outputs x inputs, or null),
//! `out_note` (one element per output) and `detail`. An output without a result has NaN value,
//! NaN standard deviation and the note kind 2. Results are staged in locals, so an error leaves
//! every output unchanged.
use core::ffi::c_char;

pub mod measured;

use ricemath_cubic_eos::alpha::{
    AlphaForm, alpha_derivs_propagate, ln_phi_alpha_propagate, pressure_alpha_propagate,
    pure_a_derivs_propagate, z_alpha_propagate,
};
use ricemath_cubic_eos::eos::{
    alpha_propagate, m_factor_propagate, pure_a_propagate, pure_b_propagate, pure_da_dt_propagate,
};
use ricemath_cubic_eos::fugacity::{
    saturation_pressure_propagate, saturation_temperature_propagate, saturation_z_propagate,
};
use ricemath_cubic_eos::roots::{z_phase_propagate, z_roots_propagate};
use ricemath_cubic_eos::uncertain::{Field, Propagated, Unavailable, UncertainError};
use ricemath_cubic_eos::volume::ln_phi_shift_propagate;
use ricemath_cubic_eos::wilson::{
    wilson_k_propagate, wilson_ln_k_propagate, wilson_pressure_propagate,
};
use ricemath_cubic_eos::{Family, Float, Phase};

use super::{Fault, RmCubiceosErrorDetail, family, fault_of, finish, pack, phase as phase_of};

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

/// One staged output: value, deviation, note and the gradient row.
#[derive(Clone, Copy)]
struct Slot<T, const N: usize> {
    value: T,
    std_dev: T,
    note: i32,
    ok: bool,
    grad: [T; N],
}

fn nan<T: Float>() -> T {
    T::from_f64(f64::NAN)
}

fn missing<T: Float, const N: usize>() -> Slot<T, N> {
    Slot {
        value: nan(),
        std_dev: nan(),
        note: RM_CUBICEOS_NOTE_UNAVAILABLE,
        ok: false,
        grad: [nan(); N],
    }
}

fn slot<T: Float, const N: usize>(p: Propagated<T, N>, names: &[&str; N]) -> Slot<T, N> {
    let note = p.output.warning.map_or(0, |w| {
        let pos = names.iter().position(|n| *n == w.input).unwrap_or(0);
        pack(RM_CUBICEOS_NOTE_NEAR_LIMIT, Some(pos))
    });
    Slot {
        value: p.output.value,
        std_dev: p.output.std_dev,
        note,
        ok: true,
        grad: p.gradient,
    }
}

fn prop<T: Float, const N: usize>(
    r: Result<Propagated<T, N>, Unavailable>,
    names: &[&str; N],
) -> Slot<T, N> {
    r.map_or_else(|_| missing(), |p| slot(p, names))
}

fn field_slot<T: Float, const N: usize>(
    f: Field<T>,
    grad: [T; N],
    names: &[&str; N],
) -> Slot<T, N> {
    match f {
        Ok(u) => {
            let note = u.warning.map_or(0, |w| {
                let pos = names.iter().position(|n| *n == w.input).unwrap_or(0);
                pack(RM_CUBICEOS_NOTE_NEAR_LIMIT, Some(pos))
            });
            Slot {
                value: u.value,
                std_dev: u.std_dev,
                note,
                ok: true,
                grad,
            }
        }
        Err(_) => missing(),
    }
}

/// The exact (not measured) arguments of a call.
struct Extra<T> {
    family: i32,
    form: i32,
    f1: T,
    f2: T,
    f3: T,
    phase: i32,
}

impl<T: Float> Extra<T> {
    fn none() -> Self {
        Self {
            family: 0,
            form: 0,
            f1: T::ZERO,
            f2: T::ZERO,
            f3: T::ZERO,
            phase: 0,
        }
    }

    fn with(mut self, f: impl FnOnce(&mut Self)) -> Self {
        f(&mut self);
        self
    }

    fn fam(&self) -> Result<Family, Fault> {
        family(self.family).ok_or(Fault {
            code: pack(1, at("family")),
            field: "family",
            reason: "the family code is not 0 to 3",
        })
    }

    fn alpha_form(&self) -> Result<AlphaForm<T>, Fault> {
        let (l, m, n) = (self.f1, self.f2, self.f3);
        match self.form {
            0 => Ok(AlphaForm::Rk1949),
            1 => Ok(AlphaForm::Twu { l, m, n }),
            2 => Ok(AlphaForm::MathiasCopeman {
                c1: l,
                c2: m,
                c3: n,
            }),
            _ => Err(Fault {
                code: pack(1, None),
                field: "form",
                reason: "the code is not 0, 1 or 2",
            }),
        }
    }

    fn ph(&self) -> Result<Phase, Fault> {
        phase_of(self.phase).ok_or(Fault {
            code: pack(1, None),
            field: "phase",
            reason: "the code is not 0, 1 or 2",
        })
    }
}

type Core<T, const N: usize, const M: usize> =
    fn(&Extra<T>, [T; N], [T; N], Option<&[[T; N]; N]>) -> Result<[Slot<T, N>; M], Fault>;

struct Args<T> {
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

fn propagate<T: Float, const N: usize, const M: usize>(
    a: &Args<T>,
    e: &Extra<T>,
    core: Core<T, N, M>,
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
    let slots = core(e, x, u, m.as_ref())?;
    if !slots.iter().any(|s| s.ok) {
        return Err(Fault {
            code: RM_CUBICEOS_UNAVAILABLE,
            field: "",
            reason: "no output is available",
        });
    }
    for (k, s) in slots.iter().enumerate() {
        // SAFETY: out_value is non-null and valid for M writes; the call has no error left.
        unsafe { a.out_value.wrapping_add(k).write(s.value) };
        // SAFETY: out_std_dev is non-null and valid for M writes.
        unsafe { a.out_std_dev.wrapping_add(k).write(s.std_dev) };
        // SAFETY: out_note is non-null and valid for M writes.
        unsafe { a.out_note.wrapping_add(k).write(s.note) };
        if !a.out_grad.is_null() {
            for (i, g) in s.grad.iter().enumerate() {
                // SAFETY: a non-null out_grad is valid for M * N writes.
                unsafe { a.out_grad.wrapping_add(k * N + i).write(*g) };
            }
        }
    }
    Ok(())
}

fn guarded<T: Float, const N: usize, const M: usize>(
    a: &Args<T>,
    e: &Extra<T>,
    core: Core<T, N, M>,
    detail: *mut RmCubiceosErrorDetail,
) -> i32 {
    #[cfg(feature = "std")]
    let r = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| propagate(a, e, core)))
        .unwrap_or(Err(Fault {
            code: super::RM_CUBICEOS_PANIC,
            field: "",
            reason: "the library had an internal error",
        }));
    #[cfg(not(feature = "std"))]
    let r = propagate(a, e, core);
    finish(r, detail)
}

/// Defines a core with one output from a Rust `_propagate` function.
macro_rules! core1 {
    ($c:ident, $n:literal, $names:expr, |$e:ident, $x:ident, $u:ident, $m:ident| $call:expr) => {
        fn $c<T: Float>(
            $e: &Extra<T>,
            $x: [T; $n],
            $u: [T; $n],
            $m: Option<&[[T; $n]; $n]>,
        ) -> Result<[Slot<T, $n>; 1], Fault> {
            let p = $call.map_err(fault_from)?;
            Ok([slot(p, &$names)])
        }
    };
}

core1!(c_m_factor, 1, ["omega"], |e, x, u, m| m_factor_propagate(
    e.fam()?,
    x,
    u,
    m
));
core1!(c_alpha, 2, ["omega", "tr"], |e, x, u, m| alpha_propagate(
    e.fam()?,
    x,
    u,
    m
));
core1!(c_pure_a, 4, ["tc", "pc", "omega", "t"], |e, x, u, m| {
    pure_a_propagate(e.fam()?, x, u, m)
});
core1!(c_pure_da_dt, 4, ["tc", "pc", "omega", "t"], |e, x, u, m| {
    pure_da_dt_propagate(e.fam()?, x, u, m)
});
core1!(c_pure_b, 3, ["tc", "pc", "omega"], |e, x, u, m| {
    pure_b_propagate(e.fam()?, x, u, m)
});
core1!(
    c_wilson_k,
    5,
    ["tc", "pc", "omega", "t", "p"],
    |e, x, u, m| {
        let _ = e;
        wilson_k_propagate(x, u, m)
    }
);
core1!(
    c_wilson_ln_k,
    5,
    ["tc", "pc", "omega", "t", "p"],
    |e, x, u, m| {
        let _ = e;
        wilson_ln_k_propagate(x, u, m)
    }
);
core1!(
    c_wilson_pressure,
    4,
    ["tc", "pc", "omega", "t"],
    |e, x, u, m| {
        let _ = e;
        wilson_pressure_propagate(x, u, m)
    }
);
core1!(c_ln_phi_shift, 3, ["c", "t", "p"], |e, x, u, m| {
    let _ = e;
    ln_phi_shift_propagate(x, u, m)
});
core1!(c_z_phase, 2, ["a", "b"], |e, x, u, m| z_phase_propagate(
    e.fam()?,
    x,
    u,
    m,
    e.ph()?
));
core1!(
    c_pressure_alpha,
    5,
    ["tc", "pc", "omega", "t", "v"],
    |e, x, u, m| { pressure_alpha_propagate(e.fam()?, e.alpha_form()?, x, u, m) }
);
core1!(
    c_z_alpha,
    5,
    ["tc", "pc", "omega", "t", "p"],
    |e, x, u, m| { z_alpha_propagate(e.fam()?, e.alpha_form()?, x, u, e.ph()?, m) }
);
core1!(
    c_saturation_pressure,
    4,
    ["tc", "pc", "omega", "t"],
    |e, x, u, m| { saturation_pressure_propagate(e.fam()?, x, u, m) }
);
core1!(
    c_saturation_temperature,
    4,
    ["tc", "pc", "omega", "p"],
    |e, x, u, m| { saturation_temperature_propagate(e.fam()?, x, u, m) }
);

fn c_alpha_derivs<T: Float>(
    e: &Extra<T>,
    x: [T; 2],
    u: [T; 2],
    m: Option<&[[T; 2]; 2]>,
) -> Result<[Slot<T, 2>; 3], Fault> {
    let n = ["tc", "t"];
    let p = alpha_derivs_propagate(e.alpha_form()?, x, u, m).map_err(fault_from)?;
    Ok([prop(p.value, &n), prop(p.d1, &n), prop(p.d2, &n)])
}

fn c_pure_a_derivs<T: Float>(
    e: &Extra<T>,
    x: [T; 4],
    u: [T; 4],
    m: Option<&[[T; 4]; 4]>,
) -> Result<[Slot<T, 4>; 3], Fault> {
    let n = ["tc", "pc", "omega", "t"];
    let p = pure_a_derivs_propagate(e.fam()?, e.alpha_form()?, x, u, m).map_err(fault_from)?;
    Ok([prop(p.value, &n), prop(p.d1, &n), prop(p.d2, &n)])
}

fn c_ln_phi_alpha<T: Float>(
    e: &Extra<T>,
    x: [T; 5],
    u: [T; 5],
    m: Option<&[[T; 5]; 5]>,
) -> Result<[Slot<T, 5>; 2], Fault> {
    let n = ["tc", "pc", "omega", "t", "p"];
    let p =
        ln_phi_alpha_propagate(e.fam()?, e.alpha_form()?, x, u, e.ph()?, m).map_err(fault_from)?;
    Ok([prop(p.ln_phi, &n), prop(p.z, &n)])
}

fn c_z_roots<T: Float>(
    e: &Extra<T>,
    x: [T; 2],
    u: [T; 2],
    m: Option<&[[T; 2]; 2]>,
) -> Result<[Slot<T, 2>; 3], Fault> {
    let n = ["a", "b"];
    let r = z_roots_propagate(e.fam()?, x, u, m).map_err(fault_from)?;
    let mut out = [missing(); 3];
    for (k, ((o, f), g)) in out.iter_mut().zip(r.z).zip(r.gradient).enumerate() {
        if k < r.count {
            *o = field_slot(f, g, &n);
        }
    }
    Ok(out)
}

fn c_saturation_z<T: Float>(
    e: &Extra<T>,
    x: [T; 4],
    u: [T; 4],
    m: Option<&[[T; 4]; 4]>,
) -> Result<[Slot<T, 4>; 2], Fault> {
    let n = ["tc", "pc", "omega", "t"];
    let r = saturation_z_propagate(e.fam()?, x, u, m).map_err(fault_from)?;
    Ok([
        field_slot(r.z[0], r.gradient[0], &n),
        field_slot(r.z[1], r.gradient[1], &n),
    ])
}

macro_rules! kind {
    (i, $t:ty) => {
        i32
    };
    (r, $t:ty) => {
        $t
    };
}

macro_rules! export_propagate {
    ($doc:literal, $n64:ident, $n32:ident, [$($ep:ident : $ek:tt),*], $core:ident) => {
        export_propagate!(@one $doc, $n64, f64, [$($ep : $ek),*], $core);
        export_propagate!(@one $doc, $n32, f32, [$($ep : $ek),*], $core);
    };
    (@one $doc:literal, $name:ident, $t:ty, [$($ep:ident : $ek:tt),*], $core:ident) => {
        #[doc = $doc]
        ///
        /// # Safety
        ///
        /// `value` and `std_dev` are valid for the number of measured inputs; `corr` is null or
        /// valid for the square of that number; `out_value`, `out_std_dev` and `out_note` are
        /// valid for one write per output; `out_grad` is null or valid for one row per output.
        /// `detail` is null or valid for one write and overlaps no other argument.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            $($ep: kind!($ek, $t),)*
            value: *const $t,
            std_dev: *const $t,
            corr: *const $t,
            out_value: *mut $t,
            out_std_dev: *mut $t,
            out_grad: *mut $t,
            out_note: *mut i32,
            detail: *mut RmCubiceosErrorDetail,
        ) -> i32 {
            let e = Extra::<$t>::none().with(|_x| {
                $(_x.$ep = $ep;)*
            });
            let a = Args { value, std_dev, corr, out_value, out_std_dev, out_grad, out_note };
            guarded(&a, &e, $core::<$t>, detail)
        }
    };
}

export_propagate!(
    "Propagates the standard deviation of `omega` into `m_factor`.",
    rm_cubiceos_m_factor_propagate,
    rm_cubiceos_m_factor_propagate_f32,
    [family: i],
    c_m_factor
);
export_propagate!(
    "Propagates the standard deviations of `omega` and `tr` into `alpha`.",
    rm_cubiceos_alpha_propagate,
    rm_cubiceos_alpha_propagate_f32,
    [family: i],
    c_alpha
);
export_propagate!(
    "Propagates the standard deviations of `tc`, `pc`, `omega` and `t` into `pure_a`.",
    rm_cubiceos_pure_a_propagate,
    rm_cubiceos_pure_a_propagate_f32,
    [family: i],
    c_pure_a
);
export_propagate!(
    "Propagates the standard deviations of `tc`, `pc`, `omega` and `t` into `pure_da_dt`.",
    rm_cubiceos_pure_da_dt_propagate,
    rm_cubiceos_pure_da_dt_propagate_f32,
    [family: i],
    c_pure_da_dt
);
export_propagate!(
    "Propagates the standard deviations of `tc`, `pc` and `omega` into `pure_b`.",
    rm_cubiceos_pure_b_propagate,
    rm_cubiceos_pure_b_propagate_f32,
    [family: i],
    c_pure_b
);
export_propagate!(
    "Propagates the standard deviations of `tc`, `pc`, `omega`, `t` and `p` into `wilson_k`.",
    rm_cubiceos_wilson_k_propagate,
    rm_cubiceos_wilson_k_propagate_f32,
    [],
    c_wilson_k
);
export_propagate!(
    "Propagates the standard deviations of `tc`, `pc`, `omega`, `t` and `p` into `wilson_ln_k`.",
    rm_cubiceos_wilson_ln_k_propagate,
    rm_cubiceos_wilson_ln_k_propagate_f32,
    [],
    c_wilson_ln_k
);
export_propagate!(
    "Propagates the standard deviations of `tc`, `pc`, `omega` and `t` into `wilson_pressure`.",
    rm_cubiceos_wilson_pressure_propagate,
    rm_cubiceos_wilson_pressure_propagate_f32,
    [],
    c_wilson_pressure
);
export_propagate!(
    "Propagates the standard deviations of `c`, `t` and `p` into `ln_phi_shift`.",
    rm_cubiceos_ln_phi_shift_propagate,
    rm_cubiceos_ln_phi_shift_propagate_f32,
    [],
    c_ln_phi_shift
);
export_propagate!(
    "Propagates the standard deviations of `a` and `b` into the (up to three) roots of `z_roots`.",
    rm_cubiceos_z_roots_propagate,
    rm_cubiceos_z_roots_propagate_f32,
    [family: i],
    c_z_roots
);
export_propagate!(
    "Propagates the standard deviations of `a` and `b` into `z_phase`.",
    rm_cubiceos_z_phase_propagate,
    rm_cubiceos_z_phase_propagate_f32,
    [family: i, phase: i],
    c_z_phase
);
export_propagate!(
    "Propagates the standard deviations of `tc` and `t` into `alpha`, its first and its second derivative.",
    rm_cubiceos_alpha_derivs_propagate,
    rm_cubiceos_alpha_derivs_propagate_f32,
    [form: i, f1: r, f2: r, f3: r],
    c_alpha_derivs
);
export_propagate!(
    "Propagates the standard deviations of `tc`, `pc`, `omega` and `t` into `a`, `da/dT` and `d2a/dT2`.",
    rm_cubiceos_pure_a_derivs_propagate,
    rm_cubiceos_pure_a_derivs_propagate_f32,
    [family: i, form: i, f1: r, f2: r, f3: r],
    c_pure_a_derivs
);
export_propagate!(
    "Propagates the standard deviations of `tc`, `pc`, `omega`, `t` and `v` into `pressure_alpha`.",
    rm_cubiceos_pressure_alpha_propagate,
    rm_cubiceos_pressure_alpha_propagate_f32,
    [family: i, form: i, f1: r, f2: r, f3: r],
    c_pressure_alpha
);
export_propagate!(
    "Propagates the standard deviations of `tc`, `pc`, `omega`, `t` and `p` into `z_alpha`.",
    rm_cubiceos_z_alpha_propagate,
    rm_cubiceos_z_alpha_propagate_f32,
    [family: i, form: i, f1: r, f2: r, f3: r, phase: i],
    c_z_alpha
);
export_propagate!(
    "Propagates the standard deviations of `tc`, `pc`, `omega`, `t` and `p` into `ln_phi` and `z` of `ln_phi_alpha`.",
    rm_cubiceos_ln_phi_alpha_propagate,
    rm_cubiceos_ln_phi_alpha_propagate_f32,
    [family: i, form: i, f1: r, f2: r, f3: r, phase: i],
    c_ln_phi_alpha
);
export_propagate!(
    "Propagates the standard deviations of `tc`, `pc`, `omega` and `t` into `saturation_pressure`.",
    rm_cubiceos_saturation_pressure_propagate,
    rm_cubiceos_saturation_pressure_propagate_f32,
    [family: i],
    c_saturation_pressure
);
export_propagate!(
    "Propagates the standard deviations of `tc`, `pc`, `omega` and `t` into the liquid and vapor roots of `saturation_z`.",
    rm_cubiceos_saturation_z_propagate,
    rm_cubiceos_saturation_z_propagate_f32,
    [family: i],
    c_saturation_z
);
export_propagate!(
    "Propagates the standard deviations of `tc`, `pc`, `omega` and `p` into `saturation_temperature`.",
    rm_cubiceos_saturation_temperature_propagate,
    rm_cubiceos_saturation_temperature_propagate_f32,
    [family: i],
    c_saturation_temperature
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
