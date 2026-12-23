//! scratch
use ricemath_cubic_eos::envelope::*;
use ricemath_cubic_eos::{Component, Family, Mixture};
#[test]
fn scratch() {
    let c = [Component { tc: 190.56_f64, pc: 4.5992e6, omega: 0.0114 }, Component { tc: 425.125, pc: 3.796e6, omega: 0.201 }];
    let mix = Mixture::new(Family::Pr, &c, &[]).unwrap();
    let mut w = vec![0.0; 100];
    let r = critical_point(&mix, &[0.4, 0.6], &mut w);
    println!("{r:?}");
    let c1 = [c[0]];
    let m1 = Mixture::new(Family::Pr, &c1, &[]).unwrap();
    println!("{:?}", critical_point(&m1, &[1.0], &mut w));
}
