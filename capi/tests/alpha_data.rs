//! Given the alpha reference file, the C exports agree with it and reject invalid input.
#![cfg(test)]
use ricemath_cubic_eos_capi as c;

const DATA: &str = include_str!("../../tests/data/alpha.tsv");

fn close(got: f64, want: f64) -> bool {
    (got - want).abs() <= 1e-9 * want.abs().max(1e-3)
}

fn nums(s: &str, sep: char) -> Vec<f64> {
    s.split(sep).map(|v| v.parse().unwrap()).collect()
}

#[test]
fn given_reference_rows_when_calling_c_exports_then_values_agree() {
    let mut rows = 0;
    for line in DATA.lines().skip(2) {
        let f: Vec<&str> = line.split('\t').collect();
        let family = if f[1] == "Srk" { 1 } else { 2 };
        let form = match f[2] {
            "rk" => 0,
            "twu" => 1,
            _ => 2,
        };
        let (f1, f2, f3) = (
            f[3].parse().unwrap(),
            f[4].parse().unwrap(),
            f[5].parse().unwrap(),
        );
        let comps: Vec<c::RmCubiceosComponent<f64>> = f[6]
            .split(';')
            .map(|s| {
                let v = nums(s, ':');
                c::RmCubiceosComponent {
                    tc: v[0],
                    pc: v[1],
                    omega: v[2],
                }
            })
            .collect();
        let n = comps.len();
        let x = nums(f[7], ';');
        let kij: f64 = f[8].parse().unwrap();
        let mut k = vec![0.0; n * n];
        for i in 0..n {
            for j in 0..n {
                if i != j {
                    k[i * n + j] = kij;
                }
            }
        }
        let mix = c::RmCubiceosMixture {
            comps: comps.as_ptr(),
            comps_len: n,
            kij: k.as_ptr(),
            kij_len: n * n,
            family,
        };
        let t: f64 = f[9].parse().unwrap();
        let arg: f64 = f[10].parse().unwrap();
        let phase = i32::from(f[11] != "Liquid");
        let idx: usize = f[12].parse().unwrap();
        let want: f64 = f[13].parse().unwrap();
        let forms: Vec<f64> = (0..n).flat_map(|_| [f64::from(form), f1, f2, f3]).collect();
        let mut out = [0.0_f64; 70];
        let o = out.as_mut_ptr();
        let none = core::ptr::null_mut();
        // SAFETY: every pointer refers to a live local array of the stated length.
        let code = unsafe {
            match f[0] {
                "alpha_derivs" => {
                    c::rm_cubiceos_alpha_derivs(form, f1, f2, f3, comps[0].tc, t, o, none)
                }
                "pure_a_derivs" => c::rm_cubiceos_pure_a_derivs(
                    family,
                    form,
                    f1,
                    f2,
                    f3,
                    comps.as_ptr(),
                    t,
                    o,
                    none,
                ),
                "pressure_alpha" => c::rm_cubiceos_pressure_alpha(
                    family,
                    form,
                    f1,
                    f2,
                    f3,
                    comps.as_ptr(),
                    t,
                    arg,
                    o,
                    none,
                ),
                "z_alpha" => c::rm_cubiceos_z_alpha(
                    family,
                    form,
                    f1,
                    f2,
                    f3,
                    comps.as_ptr(),
                    t,
                    arg,
                    phase,
                    o,
                    none,
                ),
                "ln_phi_alpha" => c::rm_cubiceos_ln_phi_alpha(
                    family,
                    form,
                    f1,
                    f2,
                    f3,
                    comps.as_ptr(),
                    t,
                    arg,
                    phase,
                    o,
                    none,
                ),
                "mixture_pressure_alpha" => c::rm_cubiceos_mixture_pressure_alpha(
                    &raw const mix,
                    forms.as_ptr(),
                    forms.len(),
                    x.as_ptr(),
                    n,
                    t,
                    arg,
                    o,
                    none,
                ),
                "mixture_z_alpha" => c::rm_cubiceos_mixture_z_alpha(
                    &raw const mix,
                    forms.as_ptr(),
                    forms.len(),
                    x.as_ptr(),
                    n,
                    t,
                    arg,
                    phase,
                    o,
                    none,
                ),
                "mixture_ln_phi_alpha" => c::rm_cubiceos_mixture_ln_phi_alpha(
                    &raw const mix,
                    forms.as_ptr(),
                    forms.len(),
                    x.as_ptr(),
                    n,
                    t,
                    arg,
                    phase,
                    o,
                    n + 1,
                    none,
                ),
                other => panic!("unknown op {other}"),
            }
        };
        assert_eq!(code, 0, "{line}");
        let got = if f[0] == "alpha_derivs"
            || f[0] == "pure_a_derivs"
            || f[0] == "mixture_ln_phi_alpha"
        {
            out[idx]
        } else {
            out[0]
        };
        assert!(close(got, want), "{line}: got {got}");
        rows += 1;
    }
    assert!(rows > 600);
}

#[test]
fn given_invalid_inputs_when_calling_c_exports_then_code_and_outputs_unchanged() {
    let comp = c::RmCubiceosComponent {
        tc: 190.6,
        pc: 4.6e6,
        omega: 0.011,
    };
    let mut out = [7.0_f64; 3];
    // SAFETY: the pointers refer to live locals.
    let bad_form = unsafe {
        c::rm_cubiceos_alpha_derivs(
            9,
            0.0,
            0.0,
            0.0,
            190.6,
            150.0,
            out.as_mut_ptr(),
            core::ptr::null_mut(),
        )
    };
    assert_eq!(bad_form & 255, 1);
    // SAFETY: as above.
    let bad_t = unsafe {
        c::rm_cubiceos_pure_a_derivs(
            1,
            0,
            0.0,
            0.0,
            0.0,
            &raw const comp,
            -1.0,
            out.as_mut_ptr(),
            core::ptr::null_mut(),
        )
    };
    assert_eq!(bad_t & 255, 1);
    // SAFETY: as above.
    let null = unsafe {
        c::rm_cubiceos_z_alpha(
            1,
            0,
            0.0,
            0.0,
            0.0,
            core::ptr::null(),
            150.0,
            1e5,
            1,
            out.as_mut_ptr(),
            core::ptr::null_mut(),
        )
    };
    assert_eq!(null & 255, 4);
    assert_eq!(out, [7.0; 3]);
}
