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

fn references<T: Float>(precision: &str) {
    let mut lines: Vec<_> = include_str!("data/envelope.tsv")
        .lines()
        .filter(|line| {
            line.starts_with("phase_envelope\t")
                || line.starts_with("phase_envelope_with_options\t")
        })
        .map(|line| line.split('\t').collect::<Vec<_>>())
        .filter(|f| f[4] == precision)
        .collect();
    lines.sort_by(|a, b| (a[0], a[1], a[3], a[5]).cmp(&(b[0], b[1], b[3], b[5])));
    for group in lines.chunks_exact(8) {
        let first = &group[0];
        let c = common::case(2.0);
        let comps = c.comps::<T>();
        let mix = Mixture::new(common::family(first[1].parse().unwrap()), &comps, &[]).unwrap();
        let n = comps.len();
        let m = n + 2;
        let mut work = vec![T::ZERO; m * m + 8 * m + 7 * n];
        let mut points = [EnvelopePoint::default(); 8];
        let mut incipient = vec![T::ZERO; 8 * n];
        if first[0] == "phase_envelope" {
            ricemath_cubic_eos::envelope::phase_envelope(
                &mix,
                &c.x::<T>(),
                T::from_f64(180.0),
                &mut work,
                &mut points,
                &mut incipient,
            )
            .unwrap();
        } else {
            let options = EnvelopeOptions {
                points: 8,
                branch: if first[3] == "0" {
                    EnvelopeBranch::Bubble
                } else {
                    EnvelopeBranch::Dew
                },
                ..EnvelopeOptions::default()
            };
            phase_envelope_with_options(
                &mix,
                &c.x::<T>(),
                T::from_f64(180.0),
                options,
                &mut work,
                &mut points,
                &mut incipient,
            )
            .unwrap_or_else(|e| panic!("{first:?}: {e:?}"));
        }
        for (index, fields) in group.iter().enumerate() {
            let actual: Vec<_> = [points[index].t, points[index].p]
                .into_iter()
                .chain(incipient[index * n..(index + 1) * n].iter().copied())
                .collect();
            for column in [7, 8] {
                for (a, b) in actual
                    .iter()
                    .zip(fields[column].split(',').map(|v| v.parse::<f64>().unwrap()))
                {
                    assert!(
                        (a.to_f64() - b).abs() <= 32768.0 * T::EPSILON.to_f64() * b.abs(),
                        "{fields:?}: {a} != {b}"
                    );
                }
            }
        }
    }
    assert_eq!(lines.len(), 72);
}

/// Given generated O and X segments, when both APIs run, then all samples meet their bounds.
#[test]
fn independent_references() {
    references::<f64>("64");
    references::<f32>("32");
    assert!(
        common::replay::<f64, _>("wilson_k", |a| {
            let c = ricemath_cubic_eos::Component {
                tc: a[0],
                pc: a[1],
                omega: a[2],
            };
            ricemath_cubic_eos::wilson_k(&c, a[3], a[4])
        })
        .counts()
        .0 > 0
    );
}

/// Given bounded arguments, when an invalid value is passed, then it is named before output writes.
#[test]
fn invalid_arguments() {
    let c = common::case(2.0);
    let comps = c.comps::<f64>();
    let mix = Mixture::new(common::family(2.0), &comps, &[]).unwrap();
    let defaults = EnvelopeOptions {
        points: 4,
        ..EnvelopeOptions::default()
    };
    let check = |feed: &[f64], t, options, short_work, expected| {
        let mut points = [EnvelopePoint::default(); 4];
        let mut incipient = [0.0; 8];
        let mut work = [0.0; 62];
        let error = phase_envelope_with_options(
            &mix,
            feed,
            t,
            options,
            if short_work {
                &mut work[..61]
            } else {
                &mut work
            },
            &mut points,
            &mut incipient,
        )
        .unwrap_err();
        assert!(
            matches!(error.error, ricemath_cubic_eos::Error::InvalidInput { name, .. } if name == expected),
            "{error:?}"
        );
        assert_eq!(error.written, 0);
        assert!(points.iter().all(|p| p.p == 0.0));
    };
    for feed in [
        &[][..],
        &[0.0, 0.0],
        &[-1.0, 2.0],
        &[f64::NAN, 1.0],
        &[f64::MAX, f64::MAX],
    ] {
        check(feed, 180.0, defaults, false, "z");
    }
    for t in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        check(&[0.5, 0.5], t, defaults, false, "t");
    }
    for step in [0.0, 2.0, -2.0, f64::NAN, f64::INFINITY] {
        check(
            &[0.5, 0.5],
            180.0,
            EnvelopeOptions { step, ..defaults },
            false,
            "step",
        );
    }
    check(
        &[0.5, 0.5],
        180.0,
        EnvelopeOptions {
            points: 0,
            ..defaults
        },
        false,
        "points",
    );
    check(&[0.5, 0.5], 180.0, defaults, true, "work");
}

/// Given short output buffers, when tracing, then the error counts only fully committed points.
#[test]
fn short_buffers_preserve_prefixes_and_suffixes() {
    let c = common::case(2.0);
    let comps = c.comps::<f64>();
    let mix = Mixture::new(common::family(2.0), &comps, &[]).unwrap();
    let mut full = [EnvelopePoint::default(); 4];
    let mut other = [0.0; 8];
    let mut work = [0.0; 63];
    let options = EnvelopeOptions {
        points: 4,
        ..EnvelopeOptions::default()
    };
    phase_envelope_with_options(
        &mix,
        &[0.5, 0.5],
        180.0,
        options,
        &mut work,
        &mut full,
        &mut other,
    )
    .unwrap();
    for (capacity, composition_capacity, expected, written) in [
        (0, 8, "out", 0),
        (2, 8, "out", 2),
        (4, 0, "incipient", 0),
        (4, 5, "incipient", 2),
    ] {
        let mut out = [EnvelopePoint::default(); 5];
        let mut inc = [9.0; 11];
        work.fill(9.0);
        let error = phase_envelope_with_options(
            &mix,
            &[0.5, 0.5],
            180.0,
            options,
            &mut work,
            &mut out[..capacity],
            &mut inc[..composition_capacity],
        )
        .unwrap_err();
        assert_eq!(error.written, written);
        assert!(
            matches!(error.error, ricemath_cubic_eos::Error::InvalidInput { name, .. } if name == expected)
        );
        assert_eq!(&out[..written], &full[..written]);
        assert_eq!(&inc[..written * 2], &other[..written * 2]);
        assert!(
            inc[written * 2..]
                .iter()
                .all(|&v| v.to_bits() == 9.0_f64.to_bits())
        );
        assert!(out[written..].iter().all(|p| p.p == 0.0));
        assert_eq!(work[62], 9.0);
        assert!(error.to_string().contains(&written.to_string()));
        assert!(core::error::Error::source(&error).is_some());
    }
}

fn pure<T: Float>() {
    let c = common::case(1.0);
    let comps = c.comps::<T>();
    for family in [0.0, 1.0, 2.0, 3.0] {
        let mix = Mixture::new(common::family(family), &comps, &[]).unwrap();
        for branch in [EnvelopeBranch::Bubble, EnvelopeBranch::Dew] {
            let mut points = [EnvelopePoint::default(); 6];
            let options = EnvelopeOptions {
                branch,
                points: 6,
                step: -T::ONE / T::from_f64(32.0),
            };
            phase_envelope_with_options(
                &mix,
                &[T::TWO],
                T::from_f64(140.0),
                options,
                &mut [T::ZERO; 40],
                &mut points,
                &mut [T::ZERO; 6],
            )
            .unwrap();
            assert!(points[1].t < points[0].t);
            for p in points {
                let expected =
                    ricemath_cubic_eos::fugacity::saturation_pressure(mix.family(), &comps[0], p.t)
                        .unwrap();
                assert!((p.p / expected - T::ONE).abs().to_f64() < 16384.0 * T::EPSILON.to_f64());
            }
        }
    }
}

/// Given a pure feed, when either branch is traced backwards, then it agrees with pure saturation.
#[test]
fn pure_saturation_limit() {
    pure::<f64>();
    pure::<f32>();
}
