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

#[test]
fn discontinuity_returns_unavailable_and_keeps_sentinels() {
    // PR78 omega switch: step is larger than 0.01 times the deviation.
    let x = [0.491_f64];
    let u = [0.01];
    let (mut v, mut s, mut g, mut n) = (SENT, SENT, [SENT], 77_i32);
    let mut d = detail();
    // SAFETY: all pointers are valid for the documented lengths.
    let code = unsafe {
        p::rm_cubiceos_m_factor_propagate(
            c::RM_CUBICEOS_FAMILY_PR78,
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
    assert_eq!(code & 255, p::RM_CUBICEOS_UNAVAILABLE);
    assert_eq!((v, s, g[0], n), (SENT, SENT, SENT, 77));
    // A large deviation makes the step small: a corner, status 0, near_limit naming omega.
    let u = [0.5];
    // SAFETY: as above.
    let code = unsafe {
        p::rm_cubiceos_m_factor_propagate(
            c::RM_CUBICEOS_FAMILY_PR78,
            x.as_ptr(),
            u.as_ptr(),
            null(),
            &raw mut v,
            &raw mut s,
            g.as_mut_ptr(),
            &raw mut n,
            null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert_eq!(n, p::RM_CUBICEOS_NOTE_NEAR_LIMIT + 256);
    assert!((g[0].abs() * 0.5 - s).abs() <= 1e-12 * s);
}

#[test]
fn replay_matches_rust_for_independent_and_linked_inputs() {
    let fams = [
        (c::RM_CUBICEOS_FAMILY_VAN_DER_WAALS, Family::VanDerWaals),
        (c::RM_CUBICEOS_FAMILY_SRK, Family::Srk),
        (c::RM_CUBICEOS_FAMILY_PR, Family::Pr),
    ];
    for (code_f, fam) in fams {
        for k in 0..6_u32 {
            let t = f64::from(k);
            let x = [
                400.0 + 10.0 * t,
                4.0e6 + 1.0e5 * t,
                0.2 + 0.05 * t,
                300.0 + 5.0 * t,
            ];
            let u = [1.0, 2.0e4, 0.005, 0.5];
            let mut m = [[0.0_f64; 4]; 4];
            for (i, row) in m.iter_mut().enumerate() {
                for (j, d) in row.iter_mut().enumerate() {
                    *d = if i == j { 1.0 } else { 0.1 };
                }
            }
            let flat: Vec<f64> = m.iter().flatten().copied().collect();
            for corr in [None, Some(&m)] {
                let want = e::eos::pure_a_propagate(fam, x, u, corr).unwrap();
                let (mut v, mut s, mut g, mut n) = (SENT, SENT, [SENT; 4], 5_i32);
                let cp = if corr.is_some() {
                    flat.as_ptr()
                } else {
                    null()
                };
                // SAFETY: all pointers are valid for the documented lengths.
                let code = unsafe {
                    p::rm_cubiceos_pure_a_propagate(
                        code_f,
                        x.as_ptr(),
                        u.as_ptr(),
                        cp,
                        &raw mut v,
                        &raw mut s,
                        g.as_mut_ptr(),
                        &raw mut n,
                        null_mut(),
                    )
                };
                assert_eq!(code, 0);
                assert_eq!(v.to_bits(), want.output.value.to_bits());
                assert_eq!(s.to_bits(), want.output.std_dev.to_bits());
                assert_eq!(g.map(f64::to_bits), want.gradient.map(f64::to_bits));
                // Full covariance: s^2 = g^T C g with C = D R D.
                let mut var = 0.0;
                for i in 0..4 {
                    for j in 0..4 {
                        let r = corr.map_or(f64::from(u8::from(i == j)), |r| r[i][j]);
                        var += g[i] * g[j] * u[i] * u[j] * r;
                    }
                }
                assert!((var.sqrt() - s).abs() <= 1e-9 * s.abs().max(1e-300));
            }
        }
    }
}

#[test]
fn plain_header_has_no_propagation_and_new_header_is_exported() {
    let root = env!("CARGO_MANIFEST_DIR");
    let plain = std::fs::read_to_string(format!("{root}/include/ricemath_cubiceos.h")).unwrap();
    let new =
        std::fs::read_to_string(format!("{root}/include/ricemath_cubic_eos_uncertain.h")).unwrap();
    assert!(!plain.contains("_propagate") && !plain.contains("note_text"));
    assert!(new.contains("#include \"ricemath_cubiceos.h\""));
    let src = std::fs::read_to_string(format!("{root}/src/propagate.rs")).unwrap();
    let mut seen = 0;
    for w in new.split(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_')) {
        if w.starts_with("rm_cubiceos_") && w.contains("_propagate") {
            assert!(
                src.contains(w.trim_end_matches("_f32")),
                "{w} is not exported"
            );
            seen += 1;
        }
    }
    assert!(seen >= 8);
    assert!(new.contains("rm_cubiceos_note_text"));
}

#[test]
fn replay_matches_reference_file() {
    let root = env!("CARGO_MANIFEST_DIR");
    let path = format!("{root}/../tests/data/uncertain_eos_reference.tsv");
    let text = std::fs::read_to_string(path).unwrap();
    let mut rows = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let fam: i32 = f[0].parse().unwrap();
        let linked = f[1] == "1";
        let n: Vec<f64> = f[2..].iter().map(|v| v.parse().unwrap()).collect();
        let (x, u, value, grad, std) = (&n[0..4], &n[4..8], n[8], &n[9..13], n[13]);
        let mut m = [0.0_f64; 16];
        for (i, d) in m.iter_mut().enumerate() {
            *d = if i / 4 == i % 4 {
                1.0
            } else if linked {
                0.1
            } else {
                0.0
            };
        }
        let cp = if linked { m.as_ptr() } else { null() };
        let (mut v, mut s, mut g, mut note) = (SENT, SENT, [SENT; 4], 5_i32);
        // SAFETY: all pointers are valid for the documented lengths.
        let code = unsafe {
            p::rm_cubiceos_pure_a_propagate(
                fam,
                x.as_ptr(),
                u.as_ptr(),
                cp,
                &raw mut v,
                &raw mut s,
                g.as_mut_ptr(),
                &raw mut note,
                null_mut(),
            )
        };
        assert_eq!(code, 0, "{line}");
        assert!((v - value).abs() <= 1e-13 * value.abs(), "value {line}");
        assert!((s - std).abs() <= 1e-6 * std, "std {line}: {s} vs {std}");
        for i in 0..4 {
            let tol = 1e-6 * grad[i].abs().max(1e-12 * value.abs());
            assert!((g[i] - grad[i]).abs() <= tol, "grad {i} {line}");
        }
        rows += 1;
    }
    assert_eq!(rows, 36);
}

#[test]
fn plain_header_is_byte_exact() {
    let root = env!("CARGO_MANIFEST_DIR");
    let header = std::fs::read_to_string(format!("{root}/include/ricemath_cubiceos.h")).unwrap();
    let forms = std::fs::read_to_string(format!("{root}/include/number_forms.inc")).unwrap();
    let footer = "#ifdef __cplusplus\n}\n#endif\n#endif\n";
    // Only the generated number forms may extend the original header. Their
    // contents are checked separately by gen_capi_number_forms.py --check.
    let original = header
        .strip_suffix(footer)
        .unwrap()
        .strip_suffix(forms.as_str())
        .expect("number forms must be the final declarations before the footer");
    let plain = format!("{original}{footer}").into_bytes();
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in &plain {
        h = (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3);
    }
    assert_eq!((plain.len(), h), (27210, 0x2d52_8be2_9f07_86c7));
}
