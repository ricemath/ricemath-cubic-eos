//! Stability validation through independent reference data and thermodynamic identities.
mod common;
use ricemath_cubic_eos::fugacity::{stability_test, tangent_plane_distance};
use ricemath_cubic_eos::{Float, Mixture};

/// Given a feed, when tested against itself, then its tangent-plane distance is zero.
#[test]
fn feed_identity() {
    let c = common::case(2.0);
    let comps = c.comps::<f64>();
    let mix = Mixture::new(common::family(2.0), &comps, &[]).unwrap();
    let mut work = [0.0; 12];
    let z = c.x::<f64>();
    assert_eq!(
        tangent_plane_distance(&mix, &z, &z, 300.0, 1e6, &mut work).unwrap(),
        0.0
    );
    assert!(stability_test(&mix, &z, 300.0, 1e6, &mut work, &mut [0.0; 2]).unwrap() < 0.0);
}
