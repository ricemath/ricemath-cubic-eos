//! Given/When/Then checks for critical points and joined phase envelopes.
mod common;
use ricemath_cubic_eos::envelope::{
    EnvelopePoint, FullEnvelopeOptions, critical_point, critical_point_from, critical_work_size,
    full_envelope_work_size, full_phase_envelope,
};
use ricemath_cubic_eos::{Component, Error, Family, Mixture};

fn close(actual: f64, reference: f64) {
    assert!(
        (actual / reference - 1.0).abs() < 1e-5,
        "{actual} != {reference}"
    );
}

/// Given generated high-precision values, when either solver runs, then T, P and V agree.
#[test]
fn independent_critical_references() {
    let mut count = 0;
    for line in include_str!("data/critical_replay.tsv").lines() {
        let f: Vec<_> = line.split('\t').collect();
        if !matches!(f[0], "critical_point" | "critical_point_from") {
            continue;
        }
        let num = |i: usize| f[i].parse::<f64>().unwrap();
        let c = common::case(num(2));
        let comps = c.comps::<f64>();
        let kij = c.kij::<f64>();
        let mix = Mixture::new(common::family(num(1)), &comps, &kij).unwrap();
        let mut work = vec![0.0; critical_work_size(comps.len())];
        let point = if f[0] == "critical_point" {
            critical_point(&mix, &c.x::<f64>(), &mut work)
        } else {
            critical_point_from(
                &mix,
                &c.x::<f64>(),
                (num(3) * 1.01, num(5) * 1.01),
                &mut work,
            )
        }
        .unwrap_or_else(|error| panic!("{line}: {error:?}"));
        for (actual, reference) in
            [point.t, point.p, point.v]
                .into_iter()
                .zip([num(3), num(4), num(5)])
        {
            close(actual, reference);
        }
        count += 1;
    }
    assert_eq!(count, 12);
    assert!(
        common::replay::<f64, _>("omega_a", |a| {
            Ok(ricemath_cubic_eos::omega_a(common::family(a[0])))
        })
        .counts()
        .0 > 0
    );
}

/// Given two sampling steps, when both branches are joined, then phases meet and maxima agree.
#[test]
fn joined_branches_and_refined_maxima() {
    let c = [
        Component {
            tc: 190.56_f64,
            pc: 4.5992e6,
            omega: 0.0114,
        },
        Component {
            tc: 425.125,
            pc: 3.796e6,
            omega: 0.201,
        },
    ];
    let mix = Mixture::new(Family::Pr, &c, &[]).unwrap();
    let mut maxima = Vec::new();
    for step in [1.0 / 32.0, 1.0 / 64.0] {
        let mut points = vec![EnvelopePoint::default(); 801];
        let mut inc = vec![0.0; 1602];
        let mut work = vec![0.0; full_envelope_work_size(2)];
        let options = FullEnvelopeOptions { step, points: 400 };
        let s = full_phase_envelope(
            &mix,
            &[0.4, 0.6],
            250.0,
            options,
            &mut work,
            &mut points,
            &mut inc,
        )
        .unwrap();
        let k = s.critical_index;
        assert!(k > 0 && k + 1 < s.written);
        assert_eq!(points[k].t, s.critical.t);
        assert_eq!(points[k].p, s.critical.p);
        assert_eq!(points[k].z_liquid, points[k].z_vapor);
        assert_eq!(&inc[2 * k..2 * k + 2], &[0.4, 0.6]);
        for neighbour in [k - 1, k + 1] {
            let distance = (points[neighbour].t / s.critical.t).ln().abs()
                + (points[neighbour].p / s.critical.p).ln().abs();
            assert!(distance <= 8.0 * step);
        }
        assert!(
            points[..s.written]
                .iter()
                .all(|p| p.t <= s.max_temperature.t)
        );
        assert!(points[..s.written].iter().all(|p| p.p <= s.max_pressure.p));
        maxima.push((s.max_temperature.t, s.max_pressure.p));
    }
    close(maxima[0].0, maxima[1].0);
    close(maxima[0].1, maxima[1].1);
}

/// Given generated workspace rows and invalid inputs, when checked, then sizes and names agree.
#[test]
fn workspace_and_invalid_arguments() {
    for line in include_str!("data/critical_replay.tsv").lines() {
        let f: Vec<_> = line.split('\t').collect();
        if !matches!(f[0], "critical_work_size" | "full_envelope_work_size") {
            continue;
        }
        let n = f[2].parse().unwrap();
        let expected: usize = f[3].parse().unwrap();
        let actual = if f[0] == "critical_work_size" {
            critical_work_size(n)
        } else {
            full_envelope_work_size(n)
        };
        assert_eq!(actual, expected);
    }
    assert_eq!(critical_work_size(usize::MAX), usize::MAX);
    assert_eq!(full_envelope_work_size(usize::MAX), usize::MAX);
    let c = [Component {
        tc: 190.6_f64,
        pc: 4.6e6,
        omega: 0.011,
    }];
    let mix = Mixture::new(Family::Pr, &c, &[]).unwrap();
    for (feed, guess, length, expected) in [
        (0.0, (200.0, 1.2e-4), 12, "z"),
        (1.0, (f64::NAN, 1.2e-4), 12, "guess"),
        (1.0, (200.0, 0.0), 12, "guess"),
        (1.0, (200.0, 1.2e-4), 11, "work"),
    ] {
        let error = critical_point_from(&mix, &[feed], guess, &mut vec![0.0; length]).unwrap_err();
        assert!(matches!(error, Error::InvalidInput { name, .. } if name == expected));
    }
}
