//! Given independent callers, repeated concurrent C calls retain their serial codes and bits.
#![cfg(test)]
use core::ptr::{null, null_mut};
use ricemath_cubic_eos_capi as c;

type Outcome = (i32, Vec<u64>);
type Call = (i32, fn() -> Outcome);
#[rustfmt::skip]
const COMPS: [c::RmCubiceosComponent<f64>; 2] = [
    c::RmCubiceosComponent {tc:190.564,pc:4.5992e6,omega:0.011_42},
    c::RmCubiceosComponent {tc:425.125,pc:3.796e6,omega:0.201},
];
#[rustfmt::skip]
fn mixture(comps: &[c::RmCubiceosComponent<f64>]) -> c::RmCubiceosMixture<f64> {
    c::RmCubiceosMixture {comps:comps.as_ptr(),comps_len:comps.len(),kij:null(),kij_len:0,family:2}
}
macro_rules! call {
    ($f:ident($($arg:expr),*)) => {{
        // SAFETY: each pointer is null or borrows live local storage valid for the stated length.
        unsafe { c::$f($($arg,)* null_mut()) }
    }};
}
#[rustfmt::skip]
macro_rules! scalar {
    ($ty:ty, $f:ident($($arg:expr),*)) => {{
        let mut out: $ty = 7.0;
        let code = call!($f($($arg,)* &raw mut out));
        (code,vec![u64::from(out.to_bits())])
    }};
}
#[rustfmt::skip]
const CALLS: &[Call] = &[
    (0,|| scalar!(f64,rm_cubiceos_wilson_k(&raw const COMPS[0],150.0,3e6))),
    (0,|| scalar!(f64,rm_cubiceos_wilson_k(&raw const COMPS[0],250.0,3e6))),
    (0,|| scalar!(f64,rm_cubiceos_wilson_k(&raw const COMPS[0],350.0,3e6))),
    (0,|| scalar!(f32,rm_cubiceos_wilson_k_f32(&raw const c::RmCubiceosComponent {tc:190.564,pc:4.5992e6,omega:0.011_42},150.0,3e6))),
    (0,|| scalar!(f32,rm_cubiceos_wilson_k_f32(&raw const c::RmCubiceosComponent {tc:190.564,pc:4.5992e6,omega:0.011_42},250.0,3e6))),
    (0,|| scalar!(f32,rm_cubiceos_wilson_k_f32(&raw const c::RmCubiceosComponent {tc:190.564,pc:4.5992e6,omega:0.011_42},350.0,3e6))),
    (0,|| { let mut out = c::RmCubiceosRoots {count:99,z:[7.0_f64;3]}; let code = call!(rm_cubiceos_z_roots(2,0.0,0.01,&raw mut out)); (code,[vec![u64::try_from(out.count).unwrap()],out.z.map(f64::to_bits).to_vec()].concat()) }),
    (0,|| { let comps = COMPS; let m = mixture(&comps); let (mut x,mut y) = ([7.0_f64;2],[8.0_f64;2]); let mut out = c::RmCubiceosFlash {v:7.0,z_liquid:8.0,z_vapor:9.0,phase:-9,iterations:99};
        let code = call!(rm_cubiceos_pt_flash(&raw const m,[0.4,0.6].as_ptr(),2,250.0,3e6,x.as_mut_ptr(),y.as_mut_ptr(),2,&raw mut out));
        (code,[vec![out.v.to_bits(),out.z_liquid.to_bits(),out.z_vapor.to_bits(),u64::try_from(out.phase).unwrap(),u64::from(out.iterations)],x.map(f64::to_bits).to_vec(),y.map(f64::to_bits).to_vec()].concat()) }),
    (0,|| { let comps = COMPS; let m = mixture(&comps); let mut out = [7.0_f64;2]; let mut tm = 8.0_f64;
        let code = call!(rm_cubiceos_stability_test(&raw const m,[2.0,0.0].as_ptr(),2,300.0,1e6,out.as_mut_ptr(),2,&raw mut tm)); (code,vec![out[0].to_bits(),out[1].to_bits(),tm.to_bits()]) }),
    (769,|| scalar!(f64,rm_cubiceos_pure_a(2,&raw const COMPS[0],-1.0))),
    (513,|| scalar!(f64,rm_cubiceos_pure_a(2,&raw const c::RmCubiceosComponent {tc:0.0,pc:4.5992e6,omega:0.011_42},300.0))),
    (2,|| scalar!(f64,rm_cubiceos_pure_a(2,&raw const c::RmCubiceosComponent {tc:1e300,pc:1e-300,omega:0.0},1e300))),
    (1028,|| (call!(rm_cubiceos_pure_a(2,&raw const COMPS[0],300.0,null_mut())),vec![])),
    (513,|| scalar!(f64,rm_cubiceos_m_factor(2,4.0))),
    (257,|| { let comps = COMPS; let kij = [0.0,0.02,0.03,0.0]; let mut m = mixture(&comps); m.kij = kij.as_ptr(); m.kij_len = kij.len(); (call!(rm_cubiceos_mixture_check(&raw const m)),vec![]) }),
];
/// Given serial results, when four threads run three rounds, then every code and bit agrees.
#[test]
fn independent_threads() {
    let reference = std::thread::spawn(|| {
        CALLS.iter().map(|(expected, call)| {
            let got = call();
            assert_eq!(got.0, *expected);
            got
        }).collect::<Vec<_>>()
    }).join().unwrap();
    std::thread::scope(|scope| {
        for start in 0..4 {
            let reference = &reference;
            scope.spawn(move || {
                for _ in 0..3 {
                    for offset in 0..CALLS.len() {
                        let i = (start + offset) % CALLS.len();
                        assert_eq!(CALLS[i].1(), reference[i], "call {i}");
                    }
                }
            });
        }
    });
}
