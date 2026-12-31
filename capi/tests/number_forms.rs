//! Number forms are generated from the shared index and preserve the C boundary contract.
use std::path::Path;
use std::process::Command;

#[test]
fn indexed_forms_are_generated_and_exceptions_are_documented() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let run = Command::new("python3")
        .current_dir(root)
        .args(["-I", "tools/gen_capi_number_forms.py", "--check"])
        .output()
        .unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
}

use ricemath_cubic_eos::volume;
use ricemath_cubic_eos_capi as c;
use std::ptr::null_mut;

fn q(num: i64, den: i64) -> c::RmRatio {
    c::RmRatio { num, den }
}

#[test]
fn scalar_examples_match_plain_functions_and_exact_ratios() {
    let (mut plain, mut ratio, mut single) = (0.0, 0.0, 0.0_f32);
    // SAFETY: all outputs point to live exclusive storage of the declared type.
    unsafe {
        assert_eq!(c::rm_cubiceos_m_factor(2, 0.0, &mut plain, null_mut()), 0);
        assert_eq!(
            c::rm_cubiceos_m_factor_ratio(2, q(0, 1), &mut ratio, null_mut()),
            0
        );
        assert_eq!(plain, ratio);
        assert_eq!(c::rm_cubiceos_m_factor_i64(2, 0, &mut ratio, null_mut()), 0);
        assert_eq!(plain, ratio);
        assert_eq!(
            c::rm_cubiceos_m_factor_f32(2, 0.0, &mut single, null_mut()),
            0
        );
        assert!((f64::from(single) - plain).abs() < 1e-6);
        assert_eq!(c::rm_cubiceos_alpha(2, 0.2, 1.0, &mut plain, null_mut()), 0);
        assert_eq!(
            c::rm_cubiceos_alpha_ratio(2, q(1, 5), q(1, 1), &mut ratio, null_mut()),
            0
        );
        assert_eq!(plain, ratio);
        assert_eq!(
            c::rm_cubiceos_alpha_f32(2, 0.2, 1.0, &mut single, null_mut()),
            0
        );
        assert_eq!(f64::from(single), plain);
        assert_eq!(c::rm_cubiceos_alpha_i64(2, 0, 1, &mut ratio, null_mut()), 0);
        assert_eq!(ratio, 1.0);
        let (mut a, mut b, mut c) = ([0.0; 3], [0.0; 3], [0.0_f32; 3]);
        assert_eq!(
            c::rm_cubiceos_alpha_derivs(0, 0.0, 0.0, 0.0, 190.0, 190.0, a.as_mut_ptr(), null_mut()),
            0
        );
        assert_eq!(
            c::rm_cubiceos_alpha_derivs_ratio(
                0,
                q(0, 1),
                q(0, 1),
                q(0, 1),
                q(190, 1),
                q(190, 1),
                b.as_mut_ptr(),
                null_mut()
            ),
            0
        );
        assert_eq!(a, b);
        assert_eq!(
            c::rm_cubiceos_alpha_derivs_i64(0, 0, 0, 0, 190, 190, b.as_mut_ptr(), null_mut()),
            0
        );
        assert_eq!(a, b);
        assert_eq!(
            c::rm_cubiceos_alpha_derivs_f32(
                0,
                0.0,
                0.0,
                0.0,
                190.0,
                190.0,
                c.as_mut_ptr(),
                null_mut()
            ),
            0
        );
        for (x, y) in a.iter().zip(c) {
            assert!((x - f64::from(y)).abs() <= x.abs() * 1e-6);
        }
        let mut roots = c::RmCubiceosRoots {
            count: 0,
            z: [0.0; 3],
        };
        let mut roots_ratio = roots;
        let mut roots_single = c::RmCubiceosRoots {
            count: 0,
            z: [0.0_f32; 3],
        };
        assert_eq!(
            c::rm_cubiceos_z_roots(2, 0.0, 0.125, &mut roots, null_mut()),
            0
        );
        assert_eq!(
            c::rm_cubiceos_z_roots_ratio(2, q(0, 1), q(1, 8), &mut roots_ratio, null_mut()),
            0
        );
        assert_eq!(roots, roots_ratio);
        assert_eq!(
            c::rm_cubiceos_z_roots_i64(2, 0, 1, &mut roots_ratio, null_mut()),
            0
        );
        assert_eq!(roots_ratio.z[0], 2.0);
        assert_eq!(
            c::rm_cubiceos_z_roots_f32(2, 0.0, 0.125, &mut roots_single, null_mut()),
            0
        );
        assert_eq!(roots.count, roots_single.count);
        assert_eq!(roots.z[0], f64::from(roots_single.z[0]));
        let mut exact = q(0, 1);
        assert_eq!(
            c::rm_cubiceos_ln_phi_shift_ratio(
                q(3, 100_000),
                q(300, 1),
                q(100_000, 1),
                &mut exact,
                null_mut()
            ),
            0
        );
        let expected =
            volume::ln_phi_shift_ratio((3_i64, 100_000_i64), 300_i64, 100_000_i64).unwrap();
        assert_eq!(i128::from(exact.num), expected.numer());
        assert_eq!(i128::from(exact.den), expected.denom());
        assert_eq!(
            c::rm_cubiceos_ln_phi_shift_i64(1, 300, 100_000, &mut exact, null_mut()),
            0
        );
        let expected = volume::ln_phi_shift_ratio(1_i64, 300_i64, 100_000_i64).unwrap();
        assert_eq!(i128::from(exact.num), expected.numer());
        assert_eq!(i128::from(exact.den), expected.denom());
        assert_eq!(
            c::rm_cubiceos_ln_phi_shift_f32(3e-5, 300.0, 1e5, &mut single, null_mut()),
            0
        );
        assert_eq!(
            c::rm_cubiceos_ln_phi_shift(3e-5, 300.0, 1e5, &mut plain, null_mut()),
            0
        );
        assert!((plain - f64::from(single)).abs() <= plain.abs() * 1e-6);
    }
}

#[test]
fn invalid_numbers_preserve_outputs_and_report_the_argument() {
    let mut out = 42.0;
    let big = 9_007_199_254_740_993;
    // SAFETY: all non-null pointers refer to valid, disjoint output storage.
    unsafe {
        for x in [q(big, 1), q(0, 0), q(big, -1)] {
            let code = c::rm_cubiceos_alpha_ratio(2, q(0, 1), x, &mut out, null_mut());
            assert_eq!(code, 1 + 256 * 3);
            assert_eq!(out, 42.0);
        }
        assert_eq!(
            c::rm_cubiceos_alpha_i64(2, 0, big, &mut out, null_mut()),
            1 + 256 * 3
        );
        assert_eq!(
            c::rm_cubiceos_m_factor_ratio(2, q(0, 0), null_mut(), null_mut()),
            4 + 256 * 3
        );
        let mut detail = std::mem::zeroed();
        assert_eq!(
            c::rm_cubiceos_alpha_i64(2, 0, big, &mut out, &mut detail),
            1 + 256 * 3
        );
        assert_eq!(detail.code, 1 + 256 * 3);
        assert_eq!(c::rm_cubiceos_alpha_i64(2, 0, 1, &mut out, &mut detail), 0);
        assert_eq!(detail.code, 0);
        let mut exact = q(7, 11);
        let code = c::rm_cubiceos_ln_phi_shift_i64(1, i64::MAX, 1, &mut exact, null_mut());
        assert_eq!(c::rm_cubiceos_error_kind(code), c::RM_CUBICEOS_NO_VALUE);
        assert_eq!(exact, q(7, 11));
        assert_ne!(
            c::rm_cubiceos_ln_phi_shift_ratio(q(1, 0), q(300, 1), q(1, 1), &mut exact, null_mut()),
            0
        );
        let mut single = 7.0;
        assert_ne!(
            c::rm_cubiceos_ln_phi_shift_f32(f32::MAX, 1.0, f32::MAX, &mut single, null_mut()),
            0
        );
        assert_eq!(single, 7.0);
    }
}

#[test]
fn every_indexed_form_has_a_declaration_or_a_named_exception() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let index = std::fs::read_to_string(root.join("docs/number-forms.tsv")).unwrap();
    let header = std::fs::read_to_string(root.join("capi/include/ricemath_cubiceos.h")).unwrap();
    let page = std::fs::read_to_string(root.join("docs/c-number-form-coverage.md")).unwrap();
    for line in index.lines().skip(1) {
        let fields: Vec<_> = line.split('\t').collect();
        let name = fields[1];
        let exception = page
            .lines()
            .find(|row| row.starts_with(&format!("| `{name}` |")));
        for (column, form) in [(3, "f32"), (5, "ratio"), (6, "i64")] {
            if fields[column] == "-" {
                assert!(!header.contains(&format!(" rm_cubiceos_{name}_{form}(")));
                continue;
            }
            if !header.contains(&format!(" rm_cubiceos_{name}_{form}(")) {
                let row = exception.unwrap_or_else(|| panic!("{name}_{form}: no named exception"));
                assert!(row.split('|').nth(2).unwrap().contains(form), "{row}");
                assert!(!row.split('|').nth(3).unwrap().trim().is_empty(), "{row}");
            }
        }
    }
}
