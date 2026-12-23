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

macro_rules! ffi {
    ($e:expr) => {
        // SAFETY: every pointer refers to a live array of the stated length.
        unsafe { $e }
    };
}

struct Row<'a> {
    family: i32,
    form: i32,
    p: (f64, f64, f64),
    comps: &'a [c::RmCubiceosComponent<f64>],
    mix: &'a c::RmCubiceosMixture<f64>,
    forms: &'a [f64],
    x: &'a [f64],
    cond: (f64, f64, i32),
}

/// Calls the export that the row names with its own outputs, and returns the status code.
fn call(op: &str, r: &Row<'_>, o: *mut f64) -> i32 {
    let none = core::ptr::null_mut();
    let (f1, f2, f3) = r.p;
    let (t, arg, phase) = r.cond;
    let cp = r.comps.as_ptr();
    let (fp, fl, xp, n) = (r.forms.as_ptr(), r.forms.len(), r.x.as_ptr(), r.x.len());
    let m = core::ptr::from_ref(r.mix);
    {
        match op {
            "alpha_derivs" => {
                ffi!(c::rm_cubiceos_alpha_derivs(
                    r.form,
                    f1,
                    f2,
                    f3,
                    r.comps[0].tc,
                    t,
                    o,
                    none
                ))
            }
            "pure_a_derivs" => {
                ffi!(c::rm_cubiceos_pure_a_derivs(
                    r.family, r.form, f1, f2, f3, cp, t, o, none
                ))
            }
            "pressure_alpha" => {
                ffi!(c::rm_cubiceos_pressure_alpha(
                    r.family, r.form, f1, f2, f3, cp, t, arg, o, none
                ))
            }
            "z_alpha" => {
                ffi!(c::rm_cubiceos_z_alpha(
                    r.family, r.form, f1, f2, f3, cp, t, arg, phase, o, none
                ))
            }
            "ln_phi_alpha" => ffi!(c::rm_cubiceos_ln_phi_alpha(
                r.family, r.form, f1, f2, f3, cp, t, arg, phase, o, none,
            )),
            "mixture_pressure_alpha" => {
                ffi!(c::rm_cubiceos_mixture_pressure_alpha(
                    m, fp, fl, xp, n, t, arg, o, none
                ))
            }
            "mixture_z_alpha" => {
                ffi!(c::rm_cubiceos_mixture_z_alpha(
                    m, fp, fl, xp, n, t, arg, phase, o, none
                ))
            }
            "mixture_ln_phi_alpha" => {
                ffi!(c::rm_cubiceos_mixture_ln_phi_alpha(
                    m,
                    fp,
                    fl,
                    xp,
                    n,
                    t,
                    arg,
                    phase,
                    o,
                    n + 1,
                    none
                ))
            }
            other => panic!("unknown op {other}"),
        }
    }
}

fn kij_matrix(n: usize, kij: f64) -> Vec<f64> {
    let mut k = vec![0.0; n * n];
    for (i, j) in (0..n).flat_map(|i| (0..n).map(move |j| (i, j))) {
        if i != j {
            k[i * n + j] = kij;
        }
    }
    k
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
        let p: (f64, f64, f64) = (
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
        let k = kij_matrix(n, f[8].parse().unwrap());
        let mix = c::RmCubiceosMixture {
            comps: comps.as_ptr(),
            comps_len: n,
            kij: k.as_ptr(),
            kij_len: n * n,
            family,
        };
        let forms: Vec<f64> = (0..n)
            .flat_map(|_| [f64::from(form), p.0, p.1, p.2])
            .collect();
        let x = nums(f[7], ';');
        let cond = (
            f[9].parse().unwrap(),
            f[10].parse().unwrap(),
            i32::from(f[11] != "Liquid"),
        );
        let r = Row {
            family,
            form,
            p,
            comps: &comps,
            mix: &mix,
            forms: &forms,
            x: &x,
            cond,
        };
        let idx: usize = f[12].parse().unwrap();
        let want: f64 = f[13].parse().unwrap();
        let mut out = [0.0_f64; 70];
        let code = call(f[0], &r, out.as_mut_ptr());
        assert_eq!(code, 0, "{line}");
        let multi = ["alpha_derivs", "pure_a_derivs", "mixture_ln_phi_alpha"].contains(&f[0]);
        let got = if multi { out[idx] } else { out[0] };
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
