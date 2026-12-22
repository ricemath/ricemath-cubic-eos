//! Given generated stable-flash cases, the C ABI preserves values and error details.
use ricemath_cubic_eos_capi as c;

#[test]
fn given_invalid_temperature_when_stable_flash_then_outputs_unchanged() {
    let comps = [c::RmCubiceosComponent { tc: 190.6, pc: 4.6e6, omega: 0.011 }];
    let mix = c::RmCubiceosMixture { comps: comps.as_ptr(), comps_len: 1, kij: core::ptr::null(), kij_len: 0, family: 2 };
    let mut x = [123.0];
    let mut y = [456.0];
    let mut out = c::RmCubiceosFlash { v: 789.0, z_liquid: 0.0, z_vapor: 0.0, phase: -1, iterations: 0 };
    // SAFETY: all pointers borrow live, disjoint objects of the stated lengths.
    let code = unsafe { c::rm_cubiceos_pt_flash_stable(&raw const mix, [1.0].as_ptr(), 1, 0.0, 1e5, x.as_mut_ptr(), y.as_mut_ptr(), 1, &raw mut out, core::ptr::null_mut()) };
    assert_eq!(code, 1 + 256 * 4);
    assert_eq!((x, y, out.v), ([123.0], [456.0], 789.0));
}
