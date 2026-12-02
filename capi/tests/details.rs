//! Given failing C calls, the caller-owned detail struct holds the code, field and reason.
#![cfg(test)]
use core::ffi::c_char;
use core::ptr::{null, null_mut};
use ricemath_cubic_eos_capi as c;

type D = c::RmCubiceosErrorDetail;
type Case<'a> = (&'a dyn Fn(*mut D) -> i32, i32, &'a str, &'a str);

fn dirty() -> D {
    // SAFETY: the struct holds only integers, floats and char arrays, so every byte pattern is valid.
    unsafe { core::mem::transmute::<[u8; size_of::<D>()], D>([0xA5; size_of::<D>()]) }
}
fn zeroed() -> D {
    // SAFETY: the struct holds only integers, floats and char arrays, so all zero bytes are valid.
    unsafe { core::mem::zeroed() }
}
fn text(buf: &[c_char]) -> String {
    let end = buf.iter().position(|&b| b == 0).expect("terminated text");
    assert!(
        buf[end..].iter().all(|&b| b == 0),
        "bytes after the text are zero"
    );
    buf[..end]
        .iter()
        .map(|&b| char::from(b.cast_unsigned()))
        .collect()
}
fn expect(d: &D, code: i32, field: &str, reason: &str) {
    assert_eq!((d.code, d.set), (code, 0));
    assert_eq!(text(&d.field), field);
    assert_eq!(text(&d.reason), reason);
}
fn run(cases: &[Case<'_>]) {
    for (i, (call, code, field, reason)) in cases.iter().enumerate() {
        let mut d = dirty();
        assert_eq!(call(&raw mut d), *code, "case {i}");
        expect(&d, *code, field, reason);
        assert_eq!(call(null_mut()), *code, "case {i} null detail");
    }
}
macro_rules! suite {
    ($module:ident, $t:ty, $ln_phi:ident, $gibbs:ident, $tpd:ident, $comp:ident, $stab:ident, $pflash:ident) => {
        mod $module {
            use super::*;
            type T = $t;
            fn mix<'a>(
                comps: &'a [c::RmCubiceosComponent<T>],
                kij: &'a [T],
            ) -> c::RmCubiceosMixture<T> {
                c::RmCubiceosMixture {
                    comps: comps.as_ptr(),
                    comps_len: comps.len(),
                    kij: if kij.is_empty() { null() } else { kij.as_ptr() },
                    kij_len: kij.len(),
                    family: 2,
                }
            }
            const X: [T; 2] = [0.4, 0.6];
            fn comps() -> [c::RmCubiceosComponent<T>; 2] {
                [
                    c::RmCubiceosComponent {
                        tc: 190.564,
                        pc: 4.5992e6,
                        omega: 0.011_42,
                    },
                    c::RmCubiceosComponent {
                        tc: 425.125,
                        pc: 3.796e6,
                        omega: 0.201,
                    },
                ]
            }
            fn untouched(v: &[T]) {
                assert!(v.iter().all(|&e| e == 7.0), "outputs keep their marker");
            }
            #[test]
            fn errors_fill_detail() {
                let cs = comps();
                let m = mix(&cs, &[]);
                let bad_kij = [0.0, 0.02, 0.03, 0.0];
                let mk = mix(&cs, &bad_kij);
                let big = [0.5; 65];
                // SAFETY (all calls below): pointers are null or borrow live locals of the stated lengths.
                let case1 = |d: *mut D| {
                    let mut out = [7.0; 2];
                    let r = unsafe {
                        c::$ln_phi(
                            &raw const m,
                            X.as_ptr(),
                            2,
                            300.0,
                            5e6,
                            1.0,
                            out.as_mut_ptr(),
                            1,
                            d,
                        )
                    };
                    untouched(&out);
                    r
                };
                let case2 = |d: *mut D| {
                    let mut out = 7.0;
                    let r = unsafe {
                        c::$gibbs(
                            &raw const m,
                            X.as_ptr(),
                            2,
                            300.0,
                            0.0,
                            1.0,
                            &raw mut out,
                            d,
                        )
                    };
                    untouched(&[out]);
                    r
                };
                let case3 = |d: *mut D| {
                    let mut out = 7.0;
                    let r = unsafe {
                        c::$tpd(
                            &raw const m,
                            [1.0, 0.0].as_ptr(),
                            2,
                            [1.0, 1.0].as_ptr(),
                            2,
                            300.0,
                            1e6,
                            &raw mut out,
                            d,
                        )
                    };
                    untouched(&[out]);
                    r
                };
                let case4 = |d: *mut D| {
                    let (mut x, mut y) = ([7.0; 65], [7.0; 65]);
                    let r = unsafe {
                        c::$comp(
                            big.as_ptr(),
                            65,
                            big.as_ptr(),
                            65,
                            0.5,
                            x.as_mut_ptr(),
                            y.as_mut_ptr(),
                            65,
                            d,
                        )
                    };
                    untouched(&x);
                    untouched(&y);
                    r
                };
                let case5 = |d: *mut D| {
                    let (mut x, mut y) = ([7.0; 2], [7.0; 2]);
                    let r = unsafe {
                        c::$pflash(
                            &raw const m,
                            X.as_ptr(),
                            2,
                            250.0,
                            3e6,
                            x.as_mut_ptr(),
                            y.as_mut_ptr(),
                            2,
                            null_mut(),
                            d,
                        )
                    };
                    untouched(&x);
                    untouched(&y);
                    r
                };
                let case6 = |d: *mut D| {
                    let (mut x, mut y) = ([7.0; 2], [7.0; 2]);
                    let mut o = c::RmCubiceosFlash {
                        v: 7.0,
                        z_liquid: 7.0,
                        z_vapor: 7.0,
                        phase: -9,
                        iterations: 99,
                    };
                    let r = unsafe {
                        c::$pflash(
                            &raw const mk,
                            X.as_ptr(),
                            2,
                            250.0,
                            3e6,
                            x.as_mut_ptr(),
                            y.as_mut_ptr(),
                            2,
                            &raw mut o,
                            d,
                        )
                    };
                    untouched(&x);
                    untouched(&y);
                    assert_eq!((o.phase, o.iterations), (-9, 99));
                    r
                };
                let case7 = |d: *mut D| {
                    let mut out = [7.0; 2];
                    let r = unsafe {
                        c::$stab(
                            &raw const m,
                            [2.0, 0.0].as_ptr(),
                            2,
                            300.0,
                            1e6,
                            out.as_mut_ptr(),
                            2,
                            null_mut(),
                            d,
                        )
                    };
                    untouched(&out);
                    r
                };
                run(&[
                    (&case1, 1793, "out", "the slice is too short"),
                    (&case2, 1281, "p", "must be finite and greater than 0"),
                    (&case3, 2, "", "trial outside feed support"),
                    (&case4, 257, "z", "has more than 64 entries"),
                    (&case5, 2308, "out", "the pointer is null"),
                    (
                        &case6,
                        257,
                        "kij",
                        "needs n * n finite entries < 1, symmetric, 0 on the diagonal (or none)",
                    ),
                    (&case7, 2052, "tm", "the pointer is null"),
                ]);
            }
            #[test]
            fn success_clears_detail() {
                let cs = comps();
                let m = mix(&cs, &[]);
                let mut d = dirty();
                let (mut x, mut y) = ([7.0; 2], [7.0; 2]);
                let mut o = c::RmCubiceosFlash {
                    v: 7.0,
                    z_liquid: 7.0,
                    z_vapor: 7.0,
                    phase: -9,
                    iterations: 99,
                };
                // SAFETY: pointers borrow live locals of the stated lengths.
                let bad = unsafe {
                    c::$pflash(
                        &raw const m,
                        X.as_ptr(),
                        2,
                        250.0,
                        3e6,
                        x.as_mut_ptr(),
                        y.as_mut_ptr(),
                        2,
                        null_mut(),
                        &raw mut d,
                    )
                };
                assert_eq!(bad, 2308);
                // SAFETY: as above, with a valid output pointer.
                let ok = unsafe {
                    c::$pflash(
                        &raw const m,
                        X.as_ptr(),
                        2,
                        250.0,
                        3e6,
                        x.as_mut_ptr(),
                        y.as_mut_ptr(),
                        2,
                        &raw mut o,
                        &raw mut d,
                    )
                };
                assert_eq!(ok, 0);
                assert_eq!(d, zeroed());
            }
        }
    };
}
suite!(
    double,
    f64,
    rm_cubiceos_ln_phi,
    rm_cubiceos_residual_gibbs,
    rm_cubiceos_tangent_plane_distance,
    rm_cubiceos_phase_compositions,
    rm_cubiceos_stability_test,
    rm_cubiceos_pt_flash
);
suite!(
    single,
    f32,
    rm_cubiceos_ln_phi_f32,
    rm_cubiceos_residual_gibbs_f32,
    rm_cubiceos_tangent_plane_distance_f32,
    rm_cubiceos_phase_compositions_f32,
    rm_cubiceos_stability_test_f32,
    rm_cubiceos_pt_flash_f32
);
