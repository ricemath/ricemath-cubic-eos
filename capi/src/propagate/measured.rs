//! Measured-number exports: the `_u` and `_f32_u` forms of the plain C functions.
//!
//! Each real input of the plain call becomes one `rm_measured` (`value`, `std_dev`) in plain order; a
//! component becomes `rm_cubiceos_component_u`. The exact arguments (`family`, `form`, `f1`, `f2`,
//! `f3`, `phase`) keep their plain place and type. Each output is one `rm_measured_out`; the
//! note of an output is 0 (normal), else kind + 256 * (zero-based input position + 1). The
//! inputs are independent. Results are staged first, so an error leaves every output unchanged.
use super::{
    Core, Extra, Fault, Float, RmCubiceosErrorDetail, Slot, c_alpha, c_alpha_derivs,
    c_ln_phi_alpha, c_ln_phi_shift, c_m_factor, c_pressure_alpha, c_pure_a, c_pure_a_derivs,
    c_pure_b, c_pure_da_dt, c_saturation_pressure, c_saturation_temperature, c_saturation_z,
    c_wilson_k, c_wilson_ln_k, c_wilson_pressure, c_z_alpha, c_z_phase, c_z_roots, finish, null,
};

/// A measured number: nominal value and standard deviation (frozen layout, two reals).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct Measured<T> {
    /// Nominal value.
    pub value: T,
    /// Standard deviation (0 for an exact input).
    pub std_dev: T,
}

/// A measured result: value, standard deviation and note (frozen layout, two reals and an `i32`).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct MeasuredOut<T> {
    /// Nominal value (NaN when the output is not available).
    pub value: T,
    /// Standard deviation (NaN when the output is not available).
    pub std_dev: T,
    /// 0 normal, else kind + 256 * (zero-based input position + 1).
    pub note: i32,
}

/// A measured component: `tc`, `pc` and `omega`.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct ComponentU<T> {
    /// Critical temperature.
    pub tc: Measured<T>,
    /// Critical pressure.
    pub pc: Measured<T>,
    /// Acentric factor.
    pub omega: Measured<T>,
}

/// The measured inputs of a call, in plain order.
struct Inputs<T> {
    v: [Measured<T>; 5],
    n: usize,
}

/// One argument kind that contributes measured numbers.
trait Input<T: Float> {
    fn put(&self, i: &mut Inputs<T>, name: &'static str) -> Result<(), Fault>;
}

impl<T: Float> Input<T> for Measured<T> {
    fn put(&self, i: &mut Inputs<T>, _name: &'static str) -> Result<(), Fault> {
        if let Some(d) = i.v.get_mut(i.n) {
            *d = *self;
        }
        i.n += 1;
        Ok(())
    }
}

impl<T: Float> Input<T> for *const ComponentU<T> {
    fn put(&self, i: &mut Inputs<T>, name: &'static str) -> Result<(), Fault> {
        if self.is_null() {
            return Err(null(name));
        }
        // SAFETY: the caller guarantees a non-null component pointer is valid for one read.
        let c = unsafe { self.read() };
        for m in [c.tc, c.pc, c.omega] {
            m.put(i, name)?;
        }
        Ok(())
    }
}

fn run<T: Float, const N: usize, const M: usize>(
    i: &Inputs<T>,
    e: &Extra<T>,
    out: *mut MeasuredOut<T>,
    core: Core<T, N, M>,
) -> Result<(), Fault> {
    if out.is_null() {
        return Err(null("out_value"));
    }
    if i.n != N {
        return Err(Fault {
            code: 6,
            field: "",
            reason: "wrong number of measured inputs",
        });
    }
    let mut x = [T::ZERO; N];
    let mut u = [T::ZERO; N];
    for ((xd, ud), m) in x.iter_mut().zip(u.iter_mut()).zip(i.v.iter()) {
        *xd = m.value;
        *ud = m.std_dev;
    }
    let slots: [Slot<T, N>; M] = core(e, x, u, None)?;
    if !slots.iter().any(|s| s.ok) {
        return Err(Fault {
            code: super::RM_CUBICEOS_UNAVAILABLE,
            field: "",
            reason: "no output is available",
        });
    }
    for (k, s) in slots.iter().enumerate() {
        // SAFETY: out is non-null and valid for M writes; the call has no error left.
        unsafe {
            out.wrapping_add(k).write(MeasuredOut {
                value: s.value,
                std_dev: s.std_dev,
                note: s.note,
            });
        }
    }
    Ok(())
}

fn guarded<T: Float, const N: usize, const M: usize>(
    i: &Inputs<T>,
    e: &Extra<T>,
    out: *mut MeasuredOut<T>,
    core: Core<T, N, M>,
    detail: *mut RmCubiceosErrorDetail,
) -> i32 {
    #[cfg(feature = "std")]
    let r = std::panic::catch_unwind(core::panic::AssertUnwindSafe(|| run(i, e, out, core)))
        .unwrap_or(Err(Fault {
            code: crate::RM_CUBICEOS_PANIC,
            field: "",
            reason: "the library had an internal error",
        }));
    #[cfg(not(feature = "std"))]
    let r = run(i, e, out, core);
    finish(r, detail)
}

macro_rules! kindu {
    (i, $t:ty) => {
        i32
    };
    (r, $t:ty) => {
        $t
    };
    (m, $t:ty) => {
        Measured<$t>
    };
    (c, $t:ty) => {
        *const ComponentU<$t>
    };
}

macro_rules! export_u {
    ($doc:literal, $n64:ident, $n32:ident,
     [$($ep:ident : $ek:tt),*], [$($ip:ident : $ik:tt),*], $core:ident) => {
        export_u!(@one $doc, $n64, f64, [$($ep : $ek),*], [$($ip : $ik),*], $core);
        export_u!(@one $doc, $n32, f32, [$($ep : $ek),*], [$($ip : $ik),*], $core);
    };
    ($doc:literal, $n64:ident, $n32:ident,
     [$($ep:ident : $ek:tt),*], [$($ip:ident : $ik:tt),*], [$($tp:ident : $tk:tt),*], $core:ident) => {
        export_u!(@one $doc, $n64, f64, [$($ep : $ek),*], [$($ip : $ik),*], [$($tp : $tk),*], $core);
        export_u!(@one $doc, $n32, f32, [$($ep : $ek),*], [$($ip : $ik),*], [$($tp : $tk),*], $core);
    };
    (@one $doc:literal, $name:ident, $t:ty,
     [$($ep:ident : $ek:tt),*], [$($ip:ident : $ik:tt),*], $core:ident) => {
        export_u!(@one $doc, $name, $t, [$($ep : $ek),*], [$($ip : $ik),*], [], $core);
    };
    (@one $doc:literal, $name:ident, $t:ty,
     [$($ep:ident : $ek:tt),*], [$($ip:ident : $ik:tt),*], [$($tp:ident : $tk:tt),*], $core:ident) => {
        #[doc = $doc]
        ///
        /// # Safety
        ///
        /// A component pointer is valid for one read; `out` is valid for one write per output;
        /// `detail` is null or valid for one write and overlaps no other argument.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            $($ep: kindu!($ek, $t),)*
            $($ip: kindu!($ik, $t),)*
            $($tp: kindu!($tk, $t),)*
            out: *mut MeasuredOut<$t>,
            detail: *mut RmCubiceosErrorDetail,
        ) -> i32 {
            let e = Extra::<$t>::none().with(|_x| {
                $(_x.$ep = $ep;)*
                $(_x.$tp = $tp;)*
            });
            let mut inp = Inputs {
                v: [Measured { value: <$t>::NAN, std_dev: <$t>::NAN }; 5],
                n: 0,
            };
            let r: Result<(), Fault> = (|| {
                $($ip.put(&mut inp, stringify!($ip))?;)*
                Ok(())
            })();
            if let Err(f) = r {
                return finish(Err(f), detail);
            }
            guarded(&inp, &e, out, $core::<$t>, detail)
        }
    };
}

export_u!("Measured form of `m_factor`.", rm_cubiceos_m_factor_u, rm_cubiceos_m_factor_f32_u,
    [family: i], [omega: m], c_m_factor);
export_u!("Measured form of `alpha`.", rm_cubiceos_alpha_u, rm_cubiceos_alpha_f32_u,
    [family: i], [omega: m, tr: m], c_alpha);
export_u!("Measured form of `pure_a`.", rm_cubiceos_pure_a_u, rm_cubiceos_pure_a_f32_u,
    [family: i], [comp: c, t: m], c_pure_a);
export_u!("Measured form of `pure_da_dt`.", rm_cubiceos_pure_da_dt_u,
    rm_cubiceos_pure_da_dt_f32_u, [family: i], [comp: c, t: m], c_pure_da_dt);
export_u!("Measured form of `pure_b`.", rm_cubiceos_pure_b_u, rm_cubiceos_pure_b_f32_u,
    [family: i], [comp: c], c_pure_b);
export_u!("Measured form of `wilson_k`.", rm_cubiceos_wilson_k_u, rm_cubiceos_wilson_k_f32_u,
    [], [comp: c, t: m, p: m], c_wilson_k);
export_u!("Measured form of `wilson_ln_k`.", rm_cubiceos_wilson_ln_k_u,
    rm_cubiceos_wilson_ln_k_f32_u, [], [comp: c, t: m, p: m], c_wilson_ln_k);
export_u!("Measured form of `wilson_pressure`.", rm_cubiceos_wilson_pressure_u,
    rm_cubiceos_wilson_pressure_f32_u, [], [comp: c, t: m], c_wilson_pressure);
export_u!("Measured form of `ln_phi_shift`.", rm_cubiceos_ln_phi_shift_u,
    rm_cubiceos_ln_phi_shift_f32_u, [], [c: m, t: m, p: m], c_ln_phi_shift);
export_u!("Measured form of `z_roots`; `out` holds three results.", rm_cubiceos_z_roots_u,
    rm_cubiceos_z_roots_f32_u, [family: i], [a: m, b: m], c_z_roots);
export_u!("Measured form of `z_phase`.", rm_cubiceos_z_phase_u, rm_cubiceos_z_phase_f32_u,
    [family: i], [a: m, b: m], [phase: i], c_z_phase);
export_u!("Measured form of `alpha_derivs`; `out` holds alpha, d1 and d2.",
    rm_cubiceos_alpha_derivs_u, rm_cubiceos_alpha_derivs_f32_u,
    [form: i, f1: r, f2: r, f3: r], [tc: m, t: m], c_alpha_derivs);
export_u!("Measured form of `pure_a_derivs`; `out` holds a, da/dT and d2a/dT2.",
    rm_cubiceos_pure_a_derivs_u, rm_cubiceos_pure_a_derivs_f32_u,
    [family: i, form: i, f1: r, f2: r, f3: r], [comp: c, t: m], c_pure_a_derivs);
export_u!("Measured form of `pressure_alpha`.", rm_cubiceos_pressure_alpha_u,
    rm_cubiceos_pressure_alpha_f32_u,
    [family: i, form: i, f1: r, f2: r, f3: r], [comp: c, t: m, v: m], c_pressure_alpha);
export_u!("Measured form of `z_alpha`.", rm_cubiceos_z_alpha_u, rm_cubiceos_z_alpha_f32_u,
    [family: i, form: i, f1: r, f2: r, f3: r], [comp: c, t: m, p: m], [phase: i], c_z_alpha);
export_u!("Measured form of `ln_phi_alpha`; `out` holds `ln_phi` and `z`.",
    rm_cubiceos_ln_phi_alpha_u, rm_cubiceos_ln_phi_alpha_f32_u,
    [family: i, form: i, f1: r, f2: r, f3: r], [comp: c, t: m, p: m], [phase: i], c_ln_phi_alpha);
export_u!("Measured form of `saturation_pressure`.", rm_cubiceos_saturation_pressure_u,
    rm_cubiceos_saturation_pressure_f32_u, [family: i], [comp: c, t: m], c_saturation_pressure);
export_u!("Measured form of `saturation_z`; `out` holds liquid and vapor.",
    rm_cubiceos_saturation_z_u, rm_cubiceos_saturation_z_f32_u,
    [family: i], [comp: c, t: m], c_saturation_z);
export_u!("Measured form of `saturation_temperature`.", rm_cubiceos_saturation_temperature_u,
    rm_cubiceos_saturation_temperature_f32_u, [family: i], [comp: c, p: m],
    c_saturation_temperature);
