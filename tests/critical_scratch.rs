//! scratch
use ricemath_cubic_eos::envelope::*;
use ricemath_cubic_eos::{Component, Family, Mixture};
#[test]
fn branches() {
    let c = [
        Component { tc: 190.56_f64, pc: 4.5992e6, omega: 0.0114 },
        Component { tc: 425.125, pc: 3.796e6, omega: 0.201 },
    ];
    let mix = Mixture::new(Family::Pr, &c, &[]).unwrap();
    for branch in [EnvelopeBranch::Bubble, EnvelopeBranch::Dew] {
        let mut points = vec![EnvelopePoint::default(); 400];
        let mut inc = vec![0.0; 800];
        let mut work = vec![0.0; 200];
        let o = EnvelopeOptions { branch, step: 1.0 / 32.0, points: 400 };
        let s = phase_envelope_with_options(&mix, &[0.4, 0.6], 250.0, o, &mut work, &mut points, &mut inc);
        println!("{branch:?} {s:?}");
        for (i, p) in points.iter().take(400).enumerate() {
            if i % 4 == 0 && inc[2*i] > 0.3 && inc[2*i] < 0.5 {
                println!("{i} {} {} {:?}", p.t, p.p, &inc[2 * i..2 * i + 2]);
            }
        }
    }
}
#[test]
fn scratch() {
    let c = [
        Component { tc: 190.56_f64, pc: 4.5992e6, omega: 0.0114 },
        Component { tc: 425.125, pc: 3.796e6, omega: 0.201 },
    ];
    let mix = Mixture::new(Family::Pr, &c, &[]).unwrap();
    for step in [1.0 / 32.0, 1.0 / 64.0] {
        let mut points = vec![EnvelopePoint::default(); 801];
        let mut inc = vec![0.0; 1602];
        let mut work = vec![0.0; 200];
        let o = FullEnvelopeOptions { step, points: 400 };
        let s = full_phase_envelope(&mix, &[0.4, 0.6], 250.0, o, &mut work, &mut points, &mut inc);
        println!("{s:?}");
        if let Ok(s) = s {
            for p in points.iter().take(s.written).step_by(8) {
                println!("{} {}", p.t, p.p);
            }
        }
    }
}
