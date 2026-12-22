//! Given generated stable-flash cases, the C ABI preserves values and error details.
#![cfg(test)]
use ricemath_cubic_eos_capi as c;

#[test]
fn given_invalid_temperature_when_stable_flash_then_outputs_unchanged() {
    let comps = [c::RmCubiceosComponent {
        tc: 190.6,
        pc: 4.6e6,
        omega: 0.011,
    }];
    let mix = c::RmCubiceosMixture {
        comps: comps.as_ptr(),
        comps_len: 1,
        kij: core::ptr::null(),
        kij_len: 0,
        family: 2,
    };
    let mut x = [123.0];
    let mut y = [456.0];
    let mut out = c::RmCubiceosFlash {
        v: 789.0,
        z_liquid: 0.0,
        z_vapor: 0.0,
        phase: -1,
        iterations: 0,
    };
    // SAFETY: all pointers borrow live, disjoint objects of the stated lengths.
    let code = unsafe {
        c::rm_cubiceos_pt_flash_stable(
            &raw const mix,
            [1.0].as_ptr(),
            1,
            0.0,
            1e5,
            x.as_mut_ptr(),
            y.as_mut_ptr(),
            1,
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(code, 1 + 256 * 4);
    assert_eq!((x, y, out.v), ([123.0], [456.0], 789.0));
}

fn case_values<T: ricemath_cubic_eos::Float>(case: &str, field: &str) -> Vec<T> {
    let values = include_str!("../../tests/fixtures/cases.tsv")
        .lines()
        .find_map(
            |line| match line.split('\t').collect::<Vec<_>>().as_slice() {
                [id, name, values] if *id == case && *name == field => Some(*values),
                _ => None,
            },
        )
        .expect("case field exists");
    if values == "-" {
        return vec![];
    }
    values
        .split(',')
        .map(|v| T::from_f64(v.parse().expect("case number")))
        .collect()
}

macro_rules! reference_test {
    ($name:ident, $real:ty, $precision:literal, $call:ident) => {
        #[test]
        fn $name() {
            use ricemath_cubic_eos::Float;
            for line in include_str!("../../tests/data/flash_stable.tsv")
                .lines()
                .filter(|line| line.starts_with("pt_flash_stable\t"))
            {
                let fields: Vec<_> = line.split('\t').collect();
                if fields[5] != $precision {
                    continue;
                }
                let number = |i: usize| fields[i].parse::<f64>().unwrap();
                let case = fields[2];
                let values = |field| case_values::<$real>(case, field);
                let comps: Vec<_> = values("tc")
                    .into_iter()
                    .zip(values("pc"))
                    .zip(values("omega"))
                    .map(|((tc, pc), omega)| c::RmCubiceosComponent { tc, pc, omega })
                    .collect();
                let kij = values("kij");
                let z = values("x");
                let mix = c::RmCubiceosMixture {
                    comps: comps.as_ptr(),
                    comps_len: comps.len(),
                    kij: kij.as_ptr(),
                    kij_len: kij.len(),
                    family: fields[1].parse().unwrap(),
                };
                let (mut x, mut y) = (vec![123.0; z.len() + 1], vec![456.0; z.len() + 1]);
                let mut out = c::RmCubiceosFlash {
                    v: 0.0,
                    z_liquid: 0.0,
                    z_vapor: 0.0,
                    phase: -1,
                    iterations: 0,
                };
                // SAFETY: pointers borrow live nonoverlapping storage with the declared lengths.
                let code = unsafe {
                    c::$call(
                        &raw const mix,
                        z.as_ptr(),
                        z.len(),
                        <$real>::from_f64(number(3)),
                        <$real>::from_f64(number(4)),
                        x.as_mut_ptr(),
                        y.as_mut_ptr(),
                        z.len() + 1,
                        &raw mut out,
                        core::ptr::null_mut(),
                    )
                };
                assert_eq!(code, 0, "{line}");
                assert_eq!(out.phase, c::RM_CUBICEOS_FLASH_TWO_PHASE);
                assert_eq!(x.pop(), Some(123.0));
                assert_eq!(y.pop(), Some(456.0));
                let actual: Vec<_> = [out.v, out.z_liquid, out.z_vapor]
                    .into_iter()
                    .chain(x)
                    .chain(y)
                    .collect();
                for column in [7, 8] {
                    for (a, b) in actual
                        .iter()
                        .zip(fields[column].split(',').map(|v| v.parse::<f64>().unwrap()))
                    {
                        assert!(
                            (a.to_f64() - b).abs()
                                <= number(6) * f64::from(<$real>::EPSILON) * b.abs(),
                            "{line}: {a} != {b}"
                        );
                    }
                }
            }
        }
    };
}
reference_test!(
    given_f64_references_when_c_flash_then_agrees,
    f64,
    "64",
    rm_cubiceos_pt_flash_stable
);
reference_test!(
    given_f32_references_when_c_flash_then_agrees,
    f32,
    "32",
    rm_cubiceos_pt_flash_stable_f32
);
