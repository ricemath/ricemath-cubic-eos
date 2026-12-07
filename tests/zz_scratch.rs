use ricemath_cubic_eos::rachford_rice;
use std::fmt::Write;
#[test]
fn scan() {
    let mut out = String::new();
    let ks = [
        1e-12, 1e-6, 0.001, 0.1, 0.5, 0.9, 0.999, 0.999_999, 1.000_001, 1.001, 1.1, 2.0, 10.0, 1e3,
        1e6, 1e12,
    ];
    let zs = [1e-9, 0.001, 0.1, 0.25, 0.5, 0.75, 0.9, 0.999, 1.0 - 1e-9];
    for &a in &zs {
        for &k1 in &ks {
            for &k2 in &ks {
                for &k3 in &ks {
                    let z = [a, (1.0 - a) / 2.0, (1.0 - a) / 2.0];
                    let r = rachford_rice(&z, &[k1, k2, k3]);
                    writeln!(out, "{a:e} {k1:e} {k2:e} {k3:e} {:?}", r.map(f64::to_bits)).unwrap();
                }
                let r = rachford_rice(&[a as f32, 1.0 - a as f32], &[k1 as f32, k2 as f32]);
                writeln!(out, "f32 {a:e} {k1:e} {k2:e} {:?}", r.map(f32::to_bits)).unwrap();
            }
        }
    }
    std::fs::write(std::env::var("SCAN_OUT").unwrap(), out).unwrap();
}
