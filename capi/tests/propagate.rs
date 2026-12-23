//! Given the C propagation exports, they match the Rust `_propagate` results, keep the plain
//! ABI, and leave caller memory unchanged on error.
#![cfg(test)]
use core::ptr::{null, null_mut};
use ricemath_cubic_eos::{self as e, Family};
use ricemath_cubic_eos_capi::propagate as p;
use ricemath_cubic_eos_capi::{self as c, RmCubiceosErrorDetail};
use std::ffi::CStr;

const SENT: f64 = 123.456;

fn detail() -> RmCubiceosErrorDetail {
    // SAFETY: the struct holds plain integers, floats and byte arrays; all zero is valid.
    unsafe { core::mem::zeroed() }
}

#[test]
fn alpha_matches_rust_bits_and_gradient() {
    let x = [0.2_f64, 0.9];
    let u = [0.01, 0.02];
    let want = e::eos::alpha_propagate(Family::Pr, x, u, None).unwrap();
    let (mut v, mut s, mut g, mut n) = (SENT, SENT, [SENT; 2], 99_i32);
    let mut d = detail();
    // SAFETY: all pointers are valid for the documented lengths.
    let code = unsafe {
        p::rm_cubiceos_alpha_propagate(
            c::RM_CUBICEOS_FAMILY_PR,
            x.as_ptr(),
            u.as_ptr(),
            null(),
            &raw mut v,
            &raw mut s,
            g.as_mut_ptr(),
            &raw mut n,
            &raw mut d,
        )
    };
    assert_eq!(code, 0);
    assert_eq!(v.to_bits(), want.output.value.to_bits());
    assert_eq!(s.to_bits(), want.output.std_dev.to_bits());
    assert_eq!(g.map(f64::to_bits), want.gradient.map(f64::to_bits));
    assert_eq!(n, 0);
}

#[test]
fn all_exact_inputs_give_zero_deviation_and_optional_grad_is_skipped() {
    let x = [0.2_f64];
    let u = [0.0];
    let (mut v, mut s, mut n) = (SENT, SENT, 9_i32);
    // SAFETY: all pointers are valid; corr, out_grad and detail are null.
    let code = unsafe {
        p::rm_cubiceos_m_factor_propagate(
            c::RM_CUBICEOS_FAMILY_SRK,
            x.as_ptr(),
            u.as_ptr(),
            null(),
            &raw mut v,
            &raw mut s,
            null_mut(),
            &raw mut n,
            null_mut(),
        )
    };
    assert_eq!((code, s, n), (0, 0.0, 0));
    assert_eq!(
        v.to_bits(),
        e::m_factor(Family::Srk, 0.2_f64).unwrap().to_bits()
    );
}

#[test]
fn bad_std_dev_names_std_dev_and_keeps_sentinels() {
    for bad in [-1.0, f64::INFINITY, f64::NAN] {
        let x = [0.2_f64, 0.9];
        let u = [bad, 0.0];
        let (mut v, mut s, mut g, mut n) = (SENT, SENT, [SENT; 2], 77_i32);
        let mut d = detail();
        // SAFETY: all pointers are valid.
        let code = unsafe {
            p::rm_cubiceos_alpha_propagate(
                c::RM_CUBICEOS_FAMILY_PR,
                x.as_ptr(),
                u.as_ptr(),
                null(),
                &raw mut v,
                &raw mut s,
                g.as_mut_ptr(),
                &raw mut n,
                &raw mut d,
            )
        };
        assert_eq!(code, p::RM_CUBICEOS_BAD_STD_DEV + 256 * 3);
        assert_eq!(d.code, code);
        assert_eq!(
            CStr::from_bytes_until_nul(&d.field.map(|b| b.to_ne_bytes()[0]))
                .unwrap()
                .to_str()
                .unwrap(),
            "std_dev"
        );
        assert_eq!((v, s, g, n), (SENT, SENT, [SENT; 2], 77));
    }
}

#[test]
fn out_of_range_and_null_pointer_keep_sentinels() {
    let x = [-5.0_f64];
    let u = [0.0];
    let (mut v, mut s, mut n) = (SENT, SENT, 5_i32);
    // SAFETY: all pointers are valid.
    let code = unsafe {
        p::rm_cubiceos_m_factor_propagate(
            c::RM_CUBICEOS_FAMILY_PR,
            x.as_ptr(),
            u.as_ptr(),
            null(),
            &raw mut v,
            &raw mut s,
            null_mut(),
            &raw mut n,
            null_mut(),
        )
    };
    assert_eq!(code, 1 + 256 * 2);
    // SAFETY: a null required pointer is the case under test; the others are valid.
    let code = unsafe {
        p::rm_cubiceos_m_factor_propagate(
            c::RM_CUBICEOS_FAMILY_PR,
            x.as_ptr(),
            null(),
            null(),
            &raw mut v,
            &raw mut s,
            null_mut(),
            &raw mut n,
            null_mut(),
        )
    };
    assert_eq!(code, 4 + 256 * 3);
    assert_eq!((v, s, n), (SENT, SENT, 5));
}

#[test]
fn bad_correlation_has_its_own_code() {
    let x = [0.2_f64, 0.9];
    let u = [0.01, 0.02];
    let corr = [1.0, 0.5, 0.4, 1.0];
    let (mut v, mut s, mut n) = (SENT, SENT, 5_i32);
    // SAFETY: all pointers are valid.
    let code = unsafe {
        p::rm_cubiceos_alpha_propagate(
            c::RM_CUBICEOS_FAMILY_PR,
            x.as_ptr(),
            u.as_ptr(),
            corr.as_ptr(),
            &raw mut v,
            &raw mut s,
            null_mut(),
            &raw mut n,
            null_mut(),
        )
    };
    assert_eq!(code, p::RM_CUBICEOS_BAD_CORRELATION + 256 * 4);
    assert_eq!((v, s, n), (SENT, SENT, 5));
}

#[test]
fn near_limit_note_and_text() {
    let x = [0.2_f64, 0.9];
    let u = [0.01, 0.6];
    let (mut v, mut s, mut n) = (SENT, SENT, 0_i32);
    // SAFETY: all pointers are valid.
    let code = unsafe {
        p::rm_cubiceos_alpha_propagate(
            c::RM_CUBICEOS_FAMILY_PR,
            x.as_ptr(),
            u.as_ptr(),
            null(),
            &raw mut v,
            &raw mut s,
            null_mut(),
            &raw mut n,
            null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert_eq!(
        n,
        p::RM_CUBICEOS_NOTE_NEAR_LIMIT + 256 * 2,
        "tr is input position 1"
    );
    let text = |k: i32| {
        // SAFETY: the function returns a static NUL-terminated string.
        unsafe { CStr::from_ptr(p::rm_cubiceos_note_text(k)) }
            .to_str()
            .unwrap()
            .to_owned()
    };
    assert!(text(n).starts_with("near_limit"));
    assert!(text(0).starts_with("normal"));
    assert!(text(p::RM_CUBICEOS_NOTE_UNAVAILABLE).starts_with("unavailable"));
}
