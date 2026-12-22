//! Given/When/Then checks for phase-envelope continuation.
mod common;
use ricemath_cubic_eos::envelope::{
    EnvelopeBranch, EnvelopeOptions, EnvelopePoint, phase_envelope_with_options,
};
use ricemath_cubic_eos::{Float, Mixture};

fn regular<T: Float>(branch: EnvelopeBranch) {
    let c = common::case(2.0);
    let comps = c.comps::<T>();
    let mix = Mixture::new(common::family(2.0), &comps, &[]).unwrap();
    let n = comps.len();
    let count = 8;
    let mut points = vec![EnvelopePoint::default(); count];
    let mut incipient = vec![T::ZERO; count * n];
    let m = n + 2;
    let mut work = vec![T::ZERO; m * m + 8 * m + 7 * n];
    let options = EnvelopeOptions {
        branch,
        points: count,
        step: T::from_f64(1.0 / 32.0),
    };
    let summary = phase_envelope_with_options(
        &mix,
        &c.x::<T>(),
        T::from_f64(180.0),
        options,
        &mut work,
        &mut points,
        &mut incipient,
    )
    .unwrap();
    assert_eq!(summary.written, count);
    let feed = c.x::<T>();
    let sum = feed.iter().copied().fold(T::ZERO, |a, b| a + b);
    for (point, other) in points.iter().zip(incipient.chunks_exact(n)) {
        let (x, y) = if branch == EnvelopeBranch::Bubble {
            (&feed[..], other)
        } else {
            (other, &feed[..])
        };
        let (mut pl, mut pv) = (vec![T::ZERO; n], vec![T::ZERO; n]);
        ricemath_cubic_eos::ln_phi(
            &mix,
            x,
            point.t,
            point.p,
            point.z_liquid,
            &mut work,
            &mut pl,
        )
        .unwrap();
        ricemath_cubic_eos::ln_phi(&mix, y, point.t, point.p, point.z_vapor, &mut work, &mut pv)
            .unwrap();
        for i in 0..n {
            let (xi, yi) = if branch == EnvelopeBranch::Bubble {
                (x[i] / sum, y[i])
            } else {
                (x[i], y[i] / sum)
            };
            assert!(
                (Float::ln(xi) + pl[i] - Float::ln(yi) - pv[i])
                    .abs()
                    .to_f64()
                    < 8192.0 * T::EPSILON.to_f64()
            );
        }
        assert!(point.z_liquid < point.z_vapor);
    }
    assert!(points[1].t > points[0].t, "{branch:?}: {points:?}");
    assert!(
        points
            .iter()
            .all(|p| p.t <= points[summary.max_temperature].t)
    );
    assert!(points.iter().all(|p| p.p <= points[summary.max_pressure].p));
}

/// Given either regular branch, when traced, then every point satisfies equal fugacity.
#[test]
fn equal_fugacity_both_precisions() {
    for branch in [EnvelopeBranch::Bubble, EnvelopeBranch::Dew] {
        regular::<f64>(branch);
        regular::<f32>(branch);
    }
}
