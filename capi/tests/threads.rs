//! Given independent callers, repeated concurrent C calls retain their serial codes and bits.
#![cfg(test)]
use core::ptr::{null, null_mut};
use ricemath_cubic_eos_capi as c;

type Outcome = (i32, Vec<u64>, c::RmCubiceosErrorDetail);
type Call = (i32, &'static str, fn() -> Outcome);

fn dirty() -> c::RmCubiceosErrorDetail {
    // SAFETY: the struct holds only integers, floats and char arrays, so every byte pattern is valid.
    unsafe { core::mem::transmute([0xA5_u8; size_of::<c::RmCubiceosErrorDetail>()]) }
}
fn text(d: &c::RmCubiceosErrorDetail) -> String {
    d.field
        .iter()
        .take_while(|&&b| b != 0)
        .map(|&b| char::from(b.cast_unsigned()))
        .collect()
}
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
    ($d:ident, $f:ident($($arg:expr),*)) => {{
        // SAFETY: each pointer is null or borrows live local storage valid for the stated length.
        unsafe { c::$f($($arg,)* &raw mut $d) }
    }};
}
#[rustfmt::skip]
macro_rules! scalar {
    ($ty:ty, $f:ident($($arg:expr),*)) => {{
        let mut out: $ty = 7.0;
        let mut d = dirty();
        let code = call!(d, $f($($arg,)* &raw mut out));
        (code,vec![u64::from(out.to_bits())],d)
    }};
}
#[rustfmt::skip]
const CALLS: &[Call] = &[
    (0,"",|| scalar!(f64,rm_cubiceos_wilson_k(&COMPS[0],150.0,3e6))),
    (0,"",|| scalar!(f64,rm_cubiceos_wilson_k(&COMPS[0],250.0,3e6))),
    (0,"",|| scalar!(f64,rm_cubiceos_wilson_k(&COMPS[0],350.0,3e6))),
    (0,"",|| scalar!(f32,rm_cubiceos_wilson_k_f32(&c::RmCubiceosComponent {tc:190.564,pc:4.5992e6,omega:0.011_42},150.0,3e6))),
    (0,"",|| scalar!(f32,rm_cubiceos_wilson_k_f32(&c::RmCubiceosComponent {tc:190.564,pc:4.5992e6,omega:0.011_42},250.0,3e6))),
    (0,"",|| scalar!(f32,rm_cubiceos_wilson_k_f32(&c::RmCubiceosComponent {tc:190.564,pc:4.5992e6,omega:0.011_42},350.0,3e6))),
    (0,"",|| { let mut d = dirty(); let mut out = c::RmCubiceosRoots {count:99,z:[7.0_f64;3]}; let code = call!(d,rm_cubiceos_z_roots(2,0.0,0.01,&raw mut out)); (code,[vec![u64::try_from(out.count).unwrap()],out.z.map(f64::to_bits).to_vec()].concat(),d) }),
    (0,"",|| { let mut d = dirty(); let comps = COMPS; let m = mixture(&comps); let (mut x,mut y) = ([7.0_f64;2],[8.0_f64;2]); let mut out = c::RmCubiceosFlash {v:7.0,z_liquid:8.0,z_vapor:9.0,phase:-9,iterations:99};
        let code = call!(d,rm_cubiceos_pt_flash(&raw const m,[0.4,0.6].as_ptr(),2,250.0,3e6,x.as_mut_ptr(),y.as_mut_ptr(),2,&raw mut out));
        (code,[vec![out.v.to_bits(),out.z_liquid.to_bits(),out.z_vapor.to_bits(),u64::try_from(out.phase).unwrap(),u64::from(out.iterations)],x.map(f64::to_bits).to_vec(),y.map(f64::to_bits).to_vec()].concat(),d) }),
    (0,"",|| { let mut d = dirty(); let comps = COMPS; let m = mixture(&comps); let mut out = [7.0_f64;2]; let mut tm = 8.0_f64;
        let code = call!(d,rm_cubiceos_stability_test(&raw const m,[2.0,0.0].as_ptr(),2,300.0,1e6,out.as_mut_ptr(),2,&raw mut tm)); (code,vec![out[0].to_bits(),out[1].to_bits(),tm.to_bits()],d) }),
    (769,"t",|| scalar!(f64,rm_cubiceos_pure_a(2,&COMPS[0],-1.0))),
    (513,"tc",|| scalar!(f64,rm_cubiceos_pure_a(2,&c::RmCubiceosComponent {tc:0.0,pc:4.5992e6,omega:0.011_42},300.0))),
    (2,"",|| scalar!(f64,rm_cubiceos_pure_a(2,&c::RmCubiceosComponent {tc:1e300,pc:1e-300,omega:0.0},1e300))),
    (1028,"out",|| { let mut d = dirty(); (call!(d,rm_cubiceos_pure_a(2,&COMPS[0],300.0,null_mut())),vec![],d) }),
    (513,"omega",|| scalar!(f64,rm_cubiceos_m_factor(2,4.0))),
    (257,"kij",|| { let mut d = dirty(); let comps = COMPS; let kij = [0.0,0.02,0.03,0.0]; let mut m = mixture(&comps); m.kij = kij.as_ptr(); m.kij_len = kij.len(); (call!(d,rm_cubiceos_mixture_check(&raw const m)),vec![],d) }),
];
/// Given serial results, when four threads run three rounds, then every code and bit agrees.
#[test]
fn independent_threads() {
    let reference = std::thread::spawn(|| {
        let mut d = dirty();
        CALLS
            .iter()
            .map(|(expected, field, call)| {
                let got = call();
                assert_eq!(got.0, *expected);
                assert_eq!(
                    (got.2.code, got.2.set, text(&got.2).as_str()),
                    (*expected, 0, *field)
                );
                got
            })
            .collect::<Vec<_>>()
    })
    .join()
    .unwrap();
    std::thread::scope(|scope| {
        for start in 0..4 {
            let reference = &reference;
            scope.spawn(move || {
                let mut d = dirty();
                for _ in 0..3 {
                    for offset in 0..CALLS.len() {
                        let i = (start + offset) % CALLS.len();
                        assert_eq!(CALLS[i].2(), reference[i], "call {i}");
                    }
                }
            });
        }
    });
}
