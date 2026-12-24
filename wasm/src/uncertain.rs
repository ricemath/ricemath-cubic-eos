//! Measured-number calls of the `WebAssembly` module: the in-scope functions of
//! `docs/uncertainty-scope.md` through the `_propagate` exports of the C library. The argument list is
//! the plain argument list of the function followed by one standard deviation per measured input; the
//! result list holds, for each output, `value`, `std_dev`, `note` and one gradient entry per measured
//! input. The inputs are independent; a plain number is exact (standard deviation 0).
use core::ffi::CStr;
use ricemath_cubic_eos::Float;
use ricemath_cubic_eos_capi::RmCubiceosErrorDetail;
use ricemath_cubic_eos_capi::propagate as p;

/// Name, argument layout (F family, O alpha form, P phase, M measured number), inputs, outputs.
#[rustfmt::skip]
pub const UNCERTAIN: [(&CStr, &str, usize, usize); 19] = [
    (c"m_factor", "FM", 1, 1),
    (c"alpha", "FMM", 2, 1),
    (c"pure_a", "FMMMM", 4, 1),
    (c"pure_da_dt", "FMMMM", 4, 1),
    (c"pure_b", "FMMM", 3, 1),
    (c"ln_phi_shift", "MMM", 3, 1),
    (c"wilson_k", "MMMMM", 5, 1),
    (c"wilson_ln_k", "MMMMM", 5, 1),
    (c"wilson_pressure", "MMMM", 4, 1),
    (c"z_roots", "FMM", 2, 3),
    (c"z_phase", "FMMP", 2, 1),
    (c"saturation_pressure", "FMMMM", 4, 1),
    (c"saturation_z", "FMMMM", 4, 2),
    (c"saturation_temperature", "FMMMM", 4, 1),
    (c"alpha_derivs", "OMM", 2, 3),
    (c"pure_a_derivs", "FOMMMM", 4, 3),
    (c"pressure_alpha", "FOMMMMM", 5, 1),
    (c"z_alpha", "FOMMMMMP", 5, 1),
    (c"ln_phi_alpha", "FOMMMMMP", 5, 2),
];

/// The most measured inputs of a function.
pub const MAX_N: usize = 5;
/// The most outputs of a function.
pub const MAX_M: usize = 3;

/// A float type that has the `_propagate` exports.
pub trait Propagate: Float {
    /// Calls function `f` with the exact arguments `e` (family, form, phase) and `r` (form reals).
    ///
    /// # Safety
    ///
    /// `x` and `u` hold N values, `ov`, `os` and `on` hold M values and `og` holds M * N values.
    unsafe fn run(
        f: usize,
        e: [i32; 3],
        r: [Self; 3],
        x: &[Self],
        u: &[Self],
        out: Out<'_, Self>,
        d: &mut RmCubiceosErrorDetail,
    ) -> i32;
}

/// The output buffers of one call.
#[derive(Debug)]
pub struct Out<'a, T> {
    /// Values.
    pub value: &'a mut [T],
    /// Standard deviations.
    pub std_dev: &'a mut [T],
    /// Gradient rows, output by output.
    pub grad: &'a mut [T],
    /// Notes.
    pub note: &'a mut [i32],
}

impl Propagate for f64 {
    #[rustfmt::skip]
    unsafe fn run(f: usize, e: [i32; 3], r: [Self; 3], x: &[Self], u: &[Self], out: Out<'_, Self>,
        d: &mut RmCubiceosErrorDetail) -> i32 {
        let (x, u) = (x.as_ptr(), u.as_ptr());
        let (ov, os, og, on) = (out.value.as_mut_ptr(), out.std_dev.as_mut_ptr(), out.grad.as_mut_ptr(), out.note.as_mut_ptr());
        let (fam, form, ph) = (e[0], e[1], e[2]);
        let (f1, f2, f3) = (r[0], r[1], r[2]);
        let nul = core::ptr::null();
        match f {
            0 => {
                // SAFETY: the caller of `run` guarantees the buffer sizes; `corr` is null (independent inputs).
                unsafe { p::rm_cubiceos_m_factor_propagate(fam, x, u, nul, ov, os, og, on, d) }
            }
            1 => {
                // SAFETY: the caller of `run` guarantees the buffer sizes; `corr` is null (independent inputs).
                unsafe { p::rm_cubiceos_alpha_propagate(fam, x, u, nul, ov, os, og, on, d) }
            }
            2 => {
                // SAFETY: the caller of `run` guarantees the buffer sizes; `corr` is null (independent inputs).
                unsafe { p::rm_cubiceos_pure_a_propagate(fam, x, u, nul, ov, os, og, on, d) }
            }
            3 => {
                // SAFETY: the caller of `run` guarantees the buffer sizes; `corr` is null (independent inputs).
                unsafe { p::rm_cubiceos_pure_da_dt_propagate(fam, x, u, nul, ov, os, og, on, d) }
            }
            4 => {
                // SAFETY: the caller of `run` guarantees the buffer sizes; `corr` is null (independent inputs).
                unsafe { p::rm_cubiceos_pure_b_propagate(fam, x, u, nul, ov, os, og, on, d) }
            }
            5 => {
                // SAFETY: the caller of `run` guarantees the buffer sizes; `corr` is null (independent inputs).
                unsafe { p::rm_cubiceos_ln_phi_shift_propagate(x, u, nul, ov, os, og, on, d) }
            }
            6 => {
                // SAFETY: the caller of `run` guarantees the buffer sizes; `corr` is null (independent inputs).
                unsafe { p::rm_cubiceos_wilson_k_propagate(x, u, nul, ov, os, og, on, d) }
            }
            7 => {
                // SAFETY: the caller of `run` guarantees the buffer sizes; `corr` is null (independent inputs).
                unsafe { p::rm_cubiceos_wilson_ln_k_propagate(x, u, nul, ov, os, og, on, d) }
            }
            8 => {
                // SAFETY: the caller of `run` guarantees the buffer sizes; `corr` is null (independent inputs).
                unsafe { p::rm_cubiceos_wilson_pressure_propagate(x, u, nul, ov, os, og, on, d) }
            }
            9 => {
                // SAFETY: the caller of `run` guarantees the buffer sizes; `corr` is null (independent inputs).
                unsafe { p::rm_cubiceos_z_roots_propagate(fam, x, u, nul, ov, os, og, on, d) }
            }
            10 => {
                // SAFETY: the caller of `run` guarantees the buffer sizes; `corr` is null (independent inputs).
                unsafe { p::rm_cubiceos_z_phase_propagate(fam, ph, x, u, nul, ov, os, og, on, d) }
            }
            11 => {
                // SAFETY: the caller of `run` guarantees the buffer sizes; `corr` is null (independent inputs).
                unsafe { p::rm_cubiceos_saturation_pressure_propagate(fam, x, u, nul, ov, os, og, on, d) }
            }
            12 => {
                // SAFETY: the caller of `run` guarantees the buffer sizes; `corr` is null (independent inputs).
                unsafe { p::rm_cubiceos_saturation_z_propagate(fam, x, u, nul, ov, os, og, on, d) }
            }
            13 => {
                // SAFETY: the caller of `run` guarantees the buffer sizes; `corr` is null (independent inputs).
                unsafe { p::rm_cubiceos_saturation_temperature_propagate(fam, x, u, nul, ov, os, og, on, d) }
            }
            14 => {
                // SAFETY: the caller of `run` guarantees the buffer sizes; `corr` is null (independent inputs).
                unsafe { p::rm_cubiceos_alpha_derivs_propagate(form, f1, f2, f3, x, u, nul, ov, os, og, on, d) }
            }
            15 => {
                // SAFETY: the caller of `run` guarantees the buffer sizes; `corr` is null (independent inputs).
                unsafe { p::rm_cubiceos_pure_a_derivs_propagate(fam, form, f1, f2, f3, x, u, nul, ov, os, og, on, d) }
            }
            16 => {
                // SAFETY: the caller of `run` guarantees the buffer sizes; `corr` is null (independent inputs).
                unsafe { p::rm_cubiceos_pressure_alpha_propagate(fam, form, f1, f2, f3, x, u, nul, ov, os, og, on, d) }
            }
            17 => {
                // SAFETY: the caller of `run` guarantees the buffer sizes; `corr` is null (independent inputs).
                unsafe { p::rm_cubiceos_z_alpha_propagate(fam, form, f1, f2, f3, ph, x, u, nul, ov, os, og, on, d) }
            }
            18 => {
                // SAFETY: the caller of `run` guarantees the buffer sizes; `corr` is null (independent inputs).
                unsafe { p::rm_cubiceos_ln_phi_alpha_propagate(fam, form, f1, f2, f3, ph, x, u, nul, ov, os, og, on, d) }
            }
            _ => 6,
        }
    }
}

impl Propagate for f32 {
    #[rustfmt::skip]
    unsafe fn run(f: usize, e: [i32; 3], r: [Self; 3], x: &[Self], u: &[Self], out: Out<'_, Self>,
        d: &mut RmCubiceosErrorDetail) -> i32 {
        let (x, u) = (x.as_ptr(), u.as_ptr());
        let (ov, os, og, on) = (out.value.as_mut_ptr(), out.std_dev.as_mut_ptr(), out.grad.as_mut_ptr(), out.note.as_mut_ptr());
        let (fam, form, ph) = (e[0], e[1], e[2]);
        let (f1, f2, f3) = (r[0], r[1], r[2]);
        let nul = core::ptr::null();
        match f {
            0 => {
                // SAFETY: the caller of `run` guarantees the buffer sizes; `corr` is null (independent inputs).
                unsafe { p::rm_cubiceos_m_factor_propagate_f32(fam, x, u, nul, ov, os, og, on, d) }
            }
            1 => {
                // SAFETY: the caller of `run` guarantees the buffer sizes; `corr` is null (independent inputs).
                unsafe { p::rm_cubiceos_alpha_propagate_f32(fam, x, u, nul, ov, os, og, on, d) }
            }
            2 => {
                // SAFETY: the caller of `run` guarantees the buffer sizes; `corr` is null (independent inputs).
                unsafe { p::rm_cubiceos_pure_a_propagate_f32(fam, x, u, nul, ov, os, og, on, d) }
            }
            3 => {
                // SAFETY: the caller of `run` guarantees the buffer sizes; `corr` is null (independent inputs).
                unsafe { p::rm_cubiceos_pure_da_dt_propagate_f32(fam, x, u, nul, ov, os, og, on, d) }
            }
            4 => {
                // SAFETY: the caller of `run` guarantees the buffer sizes; `corr` is null (independent inputs).
                unsafe { p::rm_cubiceos_pure_b_propagate_f32(fam, x, u, nul, ov, os, og, on, d) }
            }
            5 => {
                // SAFETY: the caller of `run` guarantees the buffer sizes; `corr` is null (independent inputs).
                unsafe { p::rm_cubiceos_ln_phi_shift_propagate_f32(x, u, nul, ov, os, og, on, d) }
            }
            6 => {
                // SAFETY: the caller of `run` guarantees the buffer sizes; `corr` is null (independent inputs).
                unsafe { p::rm_cubiceos_wilson_k_propagate_f32(x, u, nul, ov, os, og, on, d) }
            }
            7 => {
                // SAFETY: the caller of `run` guarantees the buffer sizes; `corr` is null (independent inputs).
                unsafe { p::rm_cubiceos_wilson_ln_k_propagate_f32(x, u, nul, ov, os, og, on, d) }
            }
            8 => {
                // SAFETY: the caller of `run` guarantees the buffer sizes; `corr` is null (independent inputs).
                unsafe { p::rm_cubiceos_wilson_pressure_propagate_f32(x, u, nul, ov, os, og, on, d) }
            }
            9 => {
                // SAFETY: the caller of `run` guarantees the buffer sizes; `corr` is null (independent inputs).
                unsafe { p::rm_cubiceos_z_roots_propagate_f32(fam, x, u, nul, ov, os, og, on, d) }
            }
            10 => {
                // SAFETY: the caller of `run` guarantees the buffer sizes; `corr` is null (independent inputs).
                unsafe { p::rm_cubiceos_z_phase_propagate_f32(fam, ph, x, u, nul, ov, os, og, on, d) }
            }
            11 => {
                // SAFETY: the caller of `run` guarantees the buffer sizes; `corr` is null (independent inputs).
                unsafe { p::rm_cubiceos_saturation_pressure_propagate_f32(fam, x, u, nul, ov, os, og, on, d) }
            }
            12 => {
                // SAFETY: the caller of `run` guarantees the buffer sizes; `corr` is null (independent inputs).
                unsafe { p::rm_cubiceos_saturation_z_propagate_f32(fam, x, u, nul, ov, os, og, on, d) }
            }
            13 => {
                // SAFETY: the caller of `run` guarantees the buffer sizes; `corr` is null (independent inputs).
                unsafe { p::rm_cubiceos_saturation_temperature_propagate_f32(fam, x, u, nul, ov, os, og, on, d) }
            }
            14 => {
                // SAFETY: the caller of `run` guarantees the buffer sizes; `corr` is null (independent inputs).
                unsafe { p::rm_cubiceos_alpha_derivs_propagate_f32(form, f1, f2, f3, x, u, nul, ov, os, og, on, d) }
            }
            15 => {
                // SAFETY: the caller of `run` guarantees the buffer sizes; `corr` is null (independent inputs).
                unsafe { p::rm_cubiceos_pure_a_derivs_propagate_f32(fam, form, f1, f2, f3, x, u, nul, ov, os, og, on, d) }
            }
            16 => {
                // SAFETY: the caller of `run` guarantees the buffer sizes; `corr` is null (independent inputs).
                unsafe { p::rm_cubiceos_pressure_alpha_propagate_f32(fam, form, f1, f2, f3, x, u, nul, ov, os, og, on, d) }
            }
            17 => {
                // SAFETY: the caller of `run` guarantees the buffer sizes; `corr` is null (independent inputs).
                unsafe { p::rm_cubiceos_z_alpha_propagate_f32(fam, form, f1, f2, f3, ph, x, u, nul, ov, os, og, on, d) }
            }
            18 => {
                // SAFETY: the caller of `run` guarantees the buffer sizes; `corr` is null (independent inputs).
                unsafe { p::rm_cubiceos_ln_phi_alpha_propagate_f32(fam, form, f1, f2, f3, ph, x, u, nul, ov, os, og, on, d) }
            }
            _ => 6,
        }
    }
}
