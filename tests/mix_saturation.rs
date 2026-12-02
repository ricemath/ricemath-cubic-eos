//! Given normalized or scaled feeds, saturation returns equilibrium phase compositions.
use ricemath_cubic_eos::fugacity::{
    SATURATION_WORK, bubble_pressure, dew_pressure, saturation_pressure,
};
use ricemath_cubic_eos::{Family, Float, Mixture};

mod common;
fn replay<T: Float>(text: &str) {
    let report = common::replay::<T, _>("omega_b", |a| {
        Ok(ricemath_cubic_eos::omega_b(common::family(a[0].to_f64())))
    });
    assert!(report.counts().0 > 0);
    let mut counts = [0; 3];
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let v: Vec<_> = line.split('\t').collect();
        let j: usize = v[2].parse().unwrap();
        let c = common::case(3.0);
        let (lo, hi) = [(0, 2), (1, 3), (2, 4), (1, 4)][j];
        let comps = c.comps::<T>()[lo..hi].to_vec();
        let mut feed = vec![T::ONE; hi - lo];
        let kij = c.kij::<T>();
        let mix = Mixture::new(common::family(v[1].parse().unwrap()), &comps, &kij).unwrap();
        let n = comps.len();
        let mut work = vec![T::ZERO; SATURATION_WORK * n];
        let mut out = vec![T::ZERO; n];
        let mut t = T::from_f64(v[3].parse().unwrap());
        match v[4] {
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
        if v[4] != "-" {
            counts[2] += 1;
            match result.unwrap_err() {
                ricemath_cubic_eos::Error::InvalidInput { name, .. } => {
                    assert_eq!(v[4], format!("InvalidInput:{name}"));
                }
                ricemath_cubic_eos::Error::NoValue { .. } => assert_eq!(v[4], "NoValue"),
                other => panic!("{line}: {other}"),
            }
            continue;
        }
        counts[usize::from(dew)] += 1;
        let p = result.unwrap_or_else(|e| panic!("{line}: {e}"));
        let k: f64 = v[6].parse().unwrap();
        assert!(k >= 16.0 && k.log2().fract() == 0.0);
        for ((got, o), x) in core::iter::once(&p)
            .chain(&out)
            .zip(v[5].split(','))
            .zip(v[7].split(','))
        {
            let (o, x): (f64, f64) = (o.parse().unwrap(), x.parse().unwrap());
            let bound = k * T::EPSILON.to_f64() * o.abs();
            assert!((got.to_f64() - o).abs() <= bound, "{line}: {got}");
            assert!((x - o).abs() <= 1e-8 * o.abs());
            assert!((got.to_f64() - x).abs() <= bound + (x - o).abs());
        }
        equilibrium(&mix, &feed, t, p, &out, dew, &mut work);
        let other = if dew { bubble_pressure } else { dew_pressure };
        let back = other(&mix, &feed, t, &mut work, &mut out)
            .unwrap_or_else(|e| panic!("opposite {line}: {e}"));
        assert!(if dew { p <= back } else { back <= p });
    }
    pure::<T>();
    assert_eq!(counts, [12, 12, 5]);
}
fn pure<T: Float>() {
    let c = common::case(1.0).comps::<T>();
    let mix = Mixture::new(Family::Pr, &c, &[]).unwrap();
    let t = T::from_f64(140.0);
    let mut w = [T::ZERO; SATURATION_WORK];
    for solve in [bubble_pressure, dew_pressure] {
        let p = solve(&mix, &[T::TWO], t, &mut w, &mut [T::ZERO]).unwrap();
        let pure = saturation_pressure(Family::Pr, &c[0], t).unwrap();
        let bound = if T::MANTISSA_DIGITS == 53 {
            T::from_f64(1e-9)
        } else {
            T::from_f64(128.0) * T::EPSILON
        };
        assert!((p / pure - T::ONE).abs() <= bound);
    }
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
    let mut potential = |f: &[T], phase| {
        let r = ricemath_cubic_eos::mixture_params(mix, f, t, work)
            .unwrap()
            .reduced(t, p);
        let z = ricemath_cubic_eos::z_phase(mix.family(), r.a, r.b, phase).unwrap();
        let mut phi = vec![T::ZERO; n];
        ricemath_cubic_eos::ln_phi(mix, f, t, p, z, work, &mut phi).unwrap();
        f.iter()
            .zip(phi)
            .map(|(&f, lp)| f.ln() + lp)
            .collect::<Vec<_>>()
    };
    let l = potential(liquid, ricemath_cubic_eos::Phase::Liquid);
    let v = potential(vapor, ricemath_cubic_eos::Phase::Vapor);
    assert!(
        l.iter()
            .zip(v)
            .all(|(&l, v)| (l - v).abs() <= T::from_f64(64.0) * T::EPSILON)
    );
}
#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/mix_saturation.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/mix_saturation_f32.tsv"));
}
