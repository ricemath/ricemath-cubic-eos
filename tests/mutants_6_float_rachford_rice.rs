//! Exploration only (deleted before commit): copy of the solver loop with the scale choice as a parameter.
fn rr(z: &[f64], k: &[f64], mode: u8) -> Option<f64> {
    let sum: f64 = z.iter().sum();
    let (mut k_min, mut k_max) = (1.0_f64, 1.0_f64);
    for (&zi, &ki) in z.iter().zip(k) {
        if zi > 0.0 {
            k_min = k_min.min(ki);
            k_max = k_max.max(ki);
        }
    }
    if !(k_min < 1.0 && k_max > 1.0) {
        return None;
    }
    let mut lo = 1.0 / (1.0 - k_max);
    let mut hi = 1.0 / (1.0 - k_min);
    let mut v = 0.5;
    let tol = 4.0 * f64::EPSILON;
    for _ in 0..200 {
        let (mut g, mut gp) = (0.0_f64, 0.0_f64);
        for (&zi, &ki) in z.iter().zip(k) {
            if zi > 0.0 {
                let delta = ki - 1.0;
                let den = delta.mul_add(v, 1.0);
                let term = (zi / sum) * delta / den;
                g += term;
                gp -= (term * delta) / den;
            }
        }
        if g > 0.0 {
            lo = v;
        } else if g < 0.0 {
            hi = v;
        } else {
            return Some(v);
        }
        let mut vn = v - g / gp;
        if !(vn > lo && vn < hi) {
            vn = (lo + hi) / 2.0;
        }
        if (vn - v).abs() <= tol * vn.abs() {
            return Some(vn);
        }
        let pick = match mode {
            0 => lo.abs() > hi.abs(),
            1 => lo.abs() < hi.abs(),
            _ => lo.abs() == hi.abs(),
        };
        let scale = if pick { lo.abs() } else { hi.abs() };
        if hi - lo <= tol * scale {
            return Some(vn);
        }
        v = vn;
    }
    None
}

#[test]
fn scan() {
    let ks = [
        1e-12, 1e-6, 0.001, 0.1, 0.5, 0.9, 0.999, 0.999_999, 1.000_001, 1.001, 1.1, 2.0, 10.0, 1e3,
        1e6, 1e12,
    ];
    let zs = [1e-9, 0.001, 0.1, 0.25, 0.5, 0.75, 0.9, 0.999, 1.0 - 1e-9];
    let (mut n1, mut n2) = (0, 0);
    for &a in &zs {
        for &k1 in &ks {
            for &k2 in &ks {
                for &k3 in &ks {
                    let z = [a, (1.0 - a) / 2.0, (1.0 - a) / 2.0];
                    let k = [k1, k2, k3];
                    let real = ricemath_cubic_eos::rachford_rice(&z, &k).ok();
                    assert_eq!(real.map(f64::to_bits), rr(&z, &k, 0).map(f64::to_bits));
                    if rr(&z, &k, 1).map(f64::to_bits) != real.map(f64::to_bits) && n1 < 5 {
                        n1 += 1;
                        println!("LT {z:?} {k:?} {real:?} {:?}", rr(&z, &k, 1));
                    }
                    if rr(&z, &k, 2).map(f64::to_bits) != real.map(f64::to_bits) && n2 < 5 {
                        n2 += 1;
                        println!("EQ {z:?} {k:?} {real:?} {:?}", rr(&z, &k, 2));
                    }
                }
            }
        }
    }
}
