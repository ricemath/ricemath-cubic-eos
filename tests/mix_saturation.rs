//! Given normalized or scaled feeds, saturation returns equilibrium phase compositions.
use ricemath_cubic_eos::fugacity::{
    SATURATION_WORK, bubble_pressure, dew_pressure, saturation_pressure,
};
use ricemath_cubic_eos::{Component, Family, Float, Mixture};

fn pure<T: Float>() {
    let c = [Component {
        tc: T::from_f64(190.6),
        pc: T::from_f64(4.6e6),
        omega: T::from_f64(0.011),
    }];
    let mix = Mixture::new(Family::Pr, &c, &[]).unwrap();
    let t = T::from_f64(140.0);
    let expected = saturation_pressure(Family::Pr, &c[0], t).unwrap();
    for solve in [bubble_pressure, dew_pressure] {
        let p = solve(
            &mix,
            &[T::TWO],
            t,
            &mut [T::ZERO; SATURATION_WORK],
            &mut [T::ZERO],
        )
        .unwrap();
        assert!((p / expected - T::ONE).abs() <= T::from_f64(128.0) * T::EPSILON);
    }
}
#[test]
fn pure_f64() {
    pure::<f64>();
}
#[test]
fn pure_f32() {
    pure::<f32>();
}
mod common;
fn replay<T: Float>(text: &str) {
    assert!(
        common::replay::<T, _>("wilson_pressure", |a| {
            ricemath_cubic_eos::wilson::wilson_pressure(
                &Component {
                    tc: a[0],
                    pc: a[1],
                    omega: a[2],
                },
                a[3],
            )
        })
        .counts()
        .0 > 0
    );
    let mut counts = [0; 3];
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let v: Vec<_> = line.split('\t').collect();
        let j: usize = v[2].parse().unwrap();
        let mut c = common::case(3.0);
        let (lo, hi) = [(0, 2), (1, 3), (2, 4), (1, 4)][j];
        c.tc = c.tc[lo..hi].to_vec();
        c.pc = c.pc[lo..hi].to_vec();
        c.omega = c.omega[lo..hi].to_vec();
        c.x = c.x[lo..hi].to_vec();
        let comps = c.comps::<T>();
        let mut feed = vec![T::ONE; hi - lo];
        let kij = c.kij::<T>();
        let mix = Mixture::new(common::family(v[1].parse().unwrap()), &comps, &kij).unwrap();
        let n = comps.len();
        let mut work = vec![T::ZERO; SATURATION_WORK * n];
        let mut out = vec![T::ZERO; n];
        let mut t = T::from_f64(v[3].parse().unwrap());
        match v[5] {
            "InvalidInput:x" => feed[0] = -T::ONE,
            "InvalidInput:t" => t = T::ZERO,
            "InvalidInput:work" => work.truncate(work.len() - 1),
            "InvalidInput:y" => out.truncate(n - 1),
            "NoValue" => t = T::from_f64(1000.0),
            _ => (),
        }
        let dew = v[0] == "dew_pressure";
        let solve = if dew { dew_pressure } else { bubble_pressure };
        let result = solve(&mix, &feed, t, &mut work, &mut out);
        if v[5] != "-" {
            counts[2] += 1;
            match result.unwrap_err() {
                ricemath_cubic_eos::Error::InvalidInput { name, .. } => {
                    assert_eq!(v[5], format!("InvalidInput:{name}"));
                }
                ricemath_cubic_eos::Error::NoValue { .. } => assert_eq!(v[5], "NoValue"),
                other => panic!("{line}: {other}"),
            }
            continue;
        }
        counts[usize::from(dew)] += 1;
        let p = result.unwrap_or_else(|e| panic!("{line}: {e}"));
        let field: usize = v[4].parse().unwrap();
        let got = if field == 0 { p } else { out[field - 1] }.to_f64();
        let (o, k, x): (f64, f64, f64) = (
            v[6].parse().unwrap(),
            v[7].parse().unwrap(),
            v[8].parse().unwrap(),
        );
        let bound = k * T::EPSILON.to_f64() * o.abs();
        assert!(k >= 16.0 && k.log2().fract() == 0.0);
        assert!((got - o).abs() <= bound, "{line}: got {got}, bound {bound}");
        assert!((x - o).abs() <= 1e-8 * o.abs());
        assert!((got - x).abs() <= bound + (x - o).abs());
        equilibrium(&mix, &feed, t, p, &out, dew, &mut work);
        let other = if dew { bubble_pressure } else { dew_pressure };
        let back = other(&mix, &feed, t, &mut work, &mut out)
            .unwrap_or_else(|e| panic!("opposite {line}: {e}"));
        assert!(if dew { p <= back } else { back <= p });
    }
    assert_eq!(counts, [16, 16, 5]);
}
fn equilibrium<T: Float>(
    mix: &Mixture<'_, T>,
    feed: &[T],
    t: T,
    p: T,
    out: &[T],
    dew: bool,
    work: &mut [T],
) {
    let n = feed.len();
    let total = feed.iter().copied().fold(T::ZERO, |a, b| a + b);
    let normalized: Vec<_> = feed.iter().map(|&f| f / total).collect();
    let (liquid, vapor) = if dew {
        (out, &normalized[..])
    } else {
        (&normalized[..], out)
    };
    let mut phis = Vec::new();
    for (f, phase) in [
        (liquid, ricemath_cubic_eos::Phase::Liquid),
        (vapor, ricemath_cubic_eos::Phase::Vapor),
    ] {
        let r = ricemath_cubic_eos::mixture_params(mix, f, t, work)
            .unwrap()
            .reduced(t, p);
        let z = ricemath_cubic_eos::z_phase(mix.family(), r.a, r.b, phase).unwrap();
        let mut phi = vec![T::ZERO; n];
        ricemath_cubic_eos::ln_phi(mix, f, t, p, z, work, &mut phi).unwrap();
        phis.push(phi);
    }
    for i in 0..n {
        assert!(
            ((liquid[i].ln() + phis[0][i]) - (vapor[i].ln() + phis[1][i])).abs()
                <= T::from_f64(64.0) * T::EPSILON,
            "component {i}"
        );
    }
}
#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/mix_saturation.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/mix_saturation_f32.tsv"));
}
