//! Given the measured C exports (`_u` and `_f32_u`), they keep the frozen layouts, match the
//! plain and propagation forms, report notes and errors, and keep outputs on failure.
#![cfg(test)]
use core::mem::{offset_of, size_of};
use core::ptr::{null, null_mut};
use ricemath_cubic_eos::Float;
use ricemath_cubic_eos_capi::propagate as p;
use ricemath_cubic_eos_capi::propagate::measured as m;
use ricemath_cubic_eos_capi::{self as c, RmCubiceosErrorDetail};

const SENT: f64 = 123.456;
const PR: i32 = c::RM_CUBICEOS_FAMILY_PR;

fn detail() -> RmCubiceosErrorDetail {
    // SAFETY: the struct holds plain integers, floats and byte arrays; all zero is valid.
    unsafe { core::mem::zeroed() }
}

fn mm(value: f64, std_dev: f64) -> m::Measured<f64> {
    m::Measured { value, std_dev }
}

fn sent_out(n: usize) -> Vec<m::MeasuredOut<f64>> {
    vec![
        m::MeasuredOut {
            value: SENT,
            std_dev: SENT,
            note: 77
        };
        n
    ]
}

fn unchanged(o: &[m::MeasuredOut<f64>]) -> bool {
    o.iter().all(|d| {
        d.value.to_bits() == SENT.to_bits() && d.std_dev.to_bits() == SENT.to_bits() && d.note == 77
    })
}

fn comp(tc: f64, pc: f64, omega: f64, rel: f64) -> m::ComponentU<f64> {
    m::ComponentU {
        tc: mm(tc, tc * rel),
        pc: mm(pc, pc * rel),
        omega: mm(omega, omega * rel),
    }
}

#[test]
fn frozen_layouts() {
    assert_eq!(size_of::<m::Measured<f64>>(), 16);
    assert_eq!(offset_of!(m::Measured<f64>, std_dev), 8);
    assert_eq!(size_of::<m::Measured<f32>>(), 8);
    assert_eq!(offset_of!(m::Measured<f32>, std_dev), 4);
    assert_eq!(size_of::<m::MeasuredOut<f64>>(), 24);
    assert_eq!(offset_of!(m::MeasuredOut<f64>, note), 16);
    assert_eq!(size_of::<m::MeasuredOut<f32>>(), 12);
    assert_eq!(offset_of!(m::MeasuredOut<f32>, note), 8);
    assert_eq!(size_of::<m::ComponentU<f64>>(), 48);
    assert_eq!(offset_of!(m::ComponentU<f64>, omega), 32);
    assert_eq!(size_of::<m::ComponentU<f32>>(), 24);
}

#[test]
fn replay_reference_rows_at_both_precisions() {
    let root = env!("CARGO_MANIFEST_DIR");
    let text =
        std::fs::read_to_string(format!("{root}/../tests/data/uncertain_reference.tsv")).unwrap();
    let mut rows = 0;
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        if f[0] != "pure_b" {
            continue;
        }
        let fam: i32 = f[1].parse().unwrap();
        let x: Vec<f64> = f[4].split(',').map(|v| v.parse().unwrap()).collect();
        let value: f64 = f[6].parse().unwrap();
        let grad: Vec<f64> = f[7].split(',').map(|v| v.parse().unwrap()).collect();
        let u: Vec<f64> = x.iter().map(|v| v * 0.01).collect();
        let want_std = grad
            .iter()
            .zip(&u)
            .map(|(g, s)| (g * s) * (g * s))
            .sum::<f64>()
            .sqrt();
        let cu = comp(x[0], x[1], x[2], 0.01);
        let (mut out, mut d) = (sent_out(1), detail());
        // SAFETY: all pointers are valid for the documented lengths.
        let code =
            unsafe { m::rm_cubiceos_pure_b_u(fam, &raw const cu, out.as_mut_ptr(), &raw mut d) };
        assert_eq!(code, 0, "{line}");
        let plain = c::RmCubiceosComponent {
            tc: x[0],
            pc: x[1],
            omega: x[2],
        };
        let mut pv = SENT;
        // SAFETY: valid pointers.
        let pcode =
            unsafe { c::rm_cubiceos_pure_b(fam, &raw const plain, &raw mut pv, null_mut()) };
        assert_eq!(pcode, 0);
        assert_eq!(out[0].value.to_bits(), pv.to_bits(), "{line}");
        assert!(
            (out[0].value - value).abs() <= 1e-13 * value.abs(),
            "{line}"
        );
        assert!(
            (out[0].std_dev - want_std).abs() <= 1e-6 * want_std,
            "{line}"
        );
        assert_eq!(out[0].note, 0);
        // f32
        let c32 = |v: f64, r: f64| m::Measured::<f32> {
            value: <f32 as Float>::from_f64(v),
            std_dev: <f32 as Float>::from_f64(v * r),
        };
        let comp32 = m::ComponentU::<f32> {
            tc: c32(x[0], 0.01),
            pc: c32(x[1], 0.01),
            omega: c32(x[2], 0.01),
        };
        let mut o32 = [m::MeasuredOut::<f32> {
            value: 1.0,
            std_dev: 1.0,
            note: 77,
        }];
        // SAFETY: all pointers are valid.
        let code = unsafe {
            m::rm_cubiceos_pure_b_f32_u(fam, &raw const comp32, o32.as_mut_ptr(), null_mut())
        };
        assert_eq!(code, 0);
        assert!(
            (f64::from(o32[0].value) - value).abs() <= 1e-4 * value.abs(),
            "{line}"
        );
        assert!(
            (f64::from(o32[0].std_dev) - want_std).abs() <= 1e-3 * want_std,
            "{line}"
        );
        rows += 1;
    }
    assert_eq!(rows, 8);
}

#[test]
fn exact_inputs_give_zero_deviation_and_match_propagate() {
    let mut out = sent_out(3);
    // SAFETY: valid pointers; out holds three results.
    let code = unsafe {
        m::rm_cubiceos_z_roots_u(
            PR,
            mm(0.05, 0.0),
            mm(0.01, 0.0),
            out.as_mut_ptr(),
            null_mut(),
        )
    };
    assert_eq!(code, 0);
    let (mut v, mut s, mut g, mut n) = ([SENT; 3], [SENT; 3], [SENT; 6], [77_i32; 3]);
    let (x, u) = ([0.05_f64, 0.01], [0.0_f64, 0.0]);
    // SAFETY: valid pointers.
    let code2 = unsafe {
        p::rm_cubiceos_z_roots_propagate(
            PR,
            x.as_ptr(),
            u.as_ptr(),
            null(),
            v.as_mut_ptr(),
            s.as_mut_ptr(),
            g.as_mut_ptr(),
            n.as_mut_ptr(),
            null_mut(),
        )
    };
    assert_eq!(code2, 0);
    for k in 0..3 {
        assert_eq!(out[k].value.to_bits(), v[k].to_bits());
        assert_eq!(out[k].std_dev.to_bits(), s[k].to_bits());
        assert_eq!(out[k].note, n[k]);
        if out[k].note == 0 {
            assert_eq!(out[k].std_dev, 0.0);
        }
    }
}

#[test]
fn warning_names_the_input_and_unavailable_output_has_nan() {
    let mut out = sent_out(1);
    // SAFETY: valid pointers.
    let code = unsafe {
        m::rm_cubiceos_alpha_u(
            PR,
            mm(0.2, 0.01),
            mm(0.9, 0.6),
            out.as_mut_ptr(),
            null_mut(),
        )
    };
    assert_eq!(code, 0);
    assert_eq!(out[0].note, p::RM_CUBICEOS_NOTE_NEAR_LIMIT + 256 * 2);
    // z_roots beyond the root count: kind 2 note with NaN value and deviation.
    let mut z = sent_out(3);
    // SAFETY: valid pointers.
    let code = unsafe {
        m::rm_cubiceos_z_roots_u(
            PR,
            mm(0.05, 1e-4),
            mm(0.01, 1e-4),
            z.as_mut_ptr(),
            null_mut(),
        )
    };
    assert_eq!(code, 0);
    for o in &z {
        if o.note == p::RM_CUBICEOS_NOTE_UNAVAILABLE {
            assert!(o.value.is_nan() && o.std_dev.is_nan());
        } else {
            assert!(o.value.is_finite());
        }
    }
    assert!(z.iter().any(|o| o.note == p::RM_CUBICEOS_NOTE_UNAVAILABLE));
}

#[test]
fn failures_keep_outputs() {
    let mut d = detail();
    // negative standard deviation
    let mut out = sent_out(1);
    // SAFETY: valid pointers.
    let code = unsafe {
        m::rm_cubiceos_alpha_u(
            PR,
            mm(0.2, -1.0),
            mm(0.9, 0.0),
            out.as_mut_ptr(),
            &raw mut d,
        )
    };
    assert_eq!(code & 255, p::RM_CUBICEOS_BAD_STD_DEV);
    assert!(unchanged(&out));
    // nominal out of range
    // SAFETY: valid pointers.
    let code = unsafe {
        m::rm_cubiceos_alpha_u(
            PR,
            mm(0.2, 0.0),
            mm(-0.9, 0.0),
            out.as_mut_ptr(),
            null_mut(),
        )
    };
    assert_eq!(code & 255, 1);
    assert!(unchanged(&out));
    // null component and null output
    // SAFETY: null pointers are the case under test.
    let code = unsafe { m::rm_cubiceos_pure_b_u(PR, null(), out.as_mut_ptr(), null_mut()) };
    assert_eq!(code & 255, 4);
    assert!(unchanged(&out));
    let cu = comp(190.564, 4_599_200.0, 0.01142, 0.0);
    // SAFETY: a null output is the case under test.
    let code = unsafe { m::rm_cubiceos_pure_b_u(PR, &raw const cu, null_mut(), null_mut()) };
    assert_eq!(code & 255, 4);
    // a jump inside the uncertainty: no valid output
    let mut o = sent_out(1);
    // SAFETY: valid pointers.
    let code = unsafe {
        m::rm_cubiceos_m_factor_u(
            c::RM_CUBICEOS_FAMILY_PR78,
            mm(0.491, 0.01),
            o.as_mut_ptr(),
            null_mut(),
        )
    };
    assert_eq!(code, p::RM_CUBICEOS_UNAVAILABLE);
    assert!(unchanged(&o));
}

#[test]
fn four_threads_do_not_interfere() {
    let run = |omega: f64, std: f64, want: i32| {
        for _ in 0..200 {
            let mut o = sent_out(1);
            // SAFETY: valid pointers.
            let code = unsafe {
                m::rm_cubiceos_m_factor_u(PR, mm(omega, std), o.as_mut_ptr(), null_mut())
            };
            assert_eq!(code & 255, want);
            if want == 0 {
                assert!(o[0].value.is_finite());
            } else {
                assert!(unchanged(&o));
            }
        }
    };
    std::thread::scope(|s| {
        s.spawn(|| run(0.2, 0.01, 0));
        s.spawn(|| run(0.3, 0.0, 0));
        s.spawn(|| run(0.2, -1.0, p::RM_CUBICEOS_BAD_STD_DEV));
        s.spawn(|| run(-3.0, 0.0, 1));
    });
}

#[test]
fn header_declares_every_measured_export() {
    let root = env!("CARGO_MANIFEST_DIR");
    let h =
        std::fs::read_to_string(format!("{root}/include/ricemath_cubic_eos_uncertain.h")).unwrap();
    let plain = std::fs::read_to_string(format!("{root}/include/ricemath_cubiceos.h")).unwrap();
    assert_eq!(h.matches("_f32_u(").count(), 19);
    assert_eq!(h.matches("_u(").count() - 19, 19);
    assert!(h.contains("RM_MEASURED_TYPES_DEFINED"));
    assert!(!plain.contains("rm_measured"));
}
