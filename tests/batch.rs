//! Batch functions: each lane has the bits or the error of the scalar function.
use ricemath_cubic_eos::batch::{
    BatchError, alpha_batch, batch_kernel, ln_phi_shift_batch, m_factor_batch,
};
use ricemath_cubic_eos::{Error, Family, Float, alpha, ln_phi_shift, m_factor};

const LANES: [usize; 10] = [0, 1, 2, 3, 4, 5, 63, 64, 65, 200];
const FAMILIES: [Family; 4] = [Family::VanDerWaals, Family::Srk, Family::Pr, Family::Pr78];

fn same<T: Float>(a: Result<T, Error>, b: Result<T, Error>) -> bool {
    match (a, b) {
        (Ok(x), Ok(y)) => x.to_f64().to_bits() == y.to_f64().to_bits(),
        _ => a == b,
    }
}

/// Lane `i` of a deterministic series in `[lo, hi)`; lane 3 NaN, lane 5 infinite, lane 7 invalid.
fn series<T: Float>(n: usize, lo: f64, hi: f64, bad: f64) -> Vec<T> {
    (0..n)
        .map(|i| match i {
            3 => T::from_f64(f64::NAN),
            5 => T::from_f64(f64::INFINITY),
            7 => T::from_f64(bad),
            _ => T::from_f64(
                lo + (hi - lo) * f64::from(u32::try_from(i * 37 % 101).unwrap_or(0)) / 101.0,
            ),
        })
        .collect()
}

fn run<T: Float>() {
    for n in LANES {
        let zero = vec![Ok(T::ZERO); n];
        let omega = series::<T>(n, -0.2, 1.2, 9.0);
        let tr = series::<T>(n, 0.3, 2.0, -1.0);
        let c = series::<T>(n, -1e-4, 1e-4, f64::NAN);
        let t = series::<T>(n, 100.0, 600.0, 0.0);
        let p = series::<T>(n, 1e4, 1e7, -5.0);
        for fam in FAMILIES {
            let mut out = zero.clone();
            m_factor_batch(fam, &omega, &mut out).unwrap();
            for (i, r) in out.iter().enumerate() {
                assert!(same(*r, m_factor(fam, omega[i])));
            }
            let mut out = zero.clone();
            alpha_batch(fam, &omega, &tr, &mut out).unwrap();
            for (i, r) in out.iter().enumerate() {
                assert!(same(*r, alpha(fam, omega[i], tr[i])));
            }
        }
        let mut out = zero.clone();
        ln_phi_shift_batch(&c, &t, &p, &mut out).unwrap();
        for (i, r) in out.iter().enumerate() {
            assert!(same(*r, ln_phi_shift(c[i], t[i], p[i])));
        }
        if n > 7 {
            assert!(out.iter().any(Result::is_err) && out.iter().any(Result::is_ok));
        }
    }
    edge_lanes::<T>();
}

// Given branch boundaries and extreme inputs, when batching, then scalar bits and errors agree.
fn edge_lanes<T: Float>() {
    let omega = [
        -1.0,
        -0.0,
        0.491 - f64::EPSILON,
        0.491,
        0.491 + f64::EPSILON,
        3.0,
        3.0 + f64::EPSILON * 4.0,
        f64::NEG_INFINITY,
    ]
    .map(T::from_f64);
    let tiny = T::from_f64(f64::from(f32::from_bits(1)));
    let tr = [
        tiny,
        T::ONE,
        T::from_f64(100.0),
        T::from_f64(f64::MAX),
        T::ZERO,
        -T::ONE,
        T::from_f64(f64::NAN),
        T::ONE,
    ];
    for family in FAMILIES {
        let mut out = [Ok(T::ZERO); 8];
        m_factor_batch(family, &omega, &mut out).unwrap();
        for (o, r) in omega.iter().zip(out) {
            assert!(same(r, m_factor(family, *o)));
        }
        alpha_batch(family, &omega, &tr, &mut out).unwrap();
        for ((o, t), r) in omega.iter().zip(tr).zip(out) {
            assert!(same(r, alpha(family, *o, t)));
        }
    }
    let mut out = [Ok(T::ZERO); 8];
    ln_phi_shift_batch(&omega, &tr, &tr, &mut out).unwrap();
    for ((c, t), r) in omega.iter().zip(tr).zip(out) {
        assert!(same(r, ln_phi_shift(*c, t, t)));
    }
}

#[test]
fn lanes_match_scalar_f64() {
    run::<f64>();
}

#[test]
fn lanes_match_scalar_f32() {
    run::<f32>();
}

#[test]
fn length_errors_write_nothing() {
    let mark = Ok(7.0_f64);
    let mut out = [mark; 3];
    let e = |name, expected, got| {
        Err(BatchError {
            name,
            expected,
            got,
        })
    };
    assert_eq!(
        m_factor_batch(Family::Pr, &[0.1; 2], &mut out),
        e("out", 2, 3)
    );
    assert_eq!(
        alpha_batch(Family::Pr, &[0.1; 3], &[1.0; 2], &mut out),
        e("tr", 3, 2)
    );
    assert_eq!(
        alpha_batch(Family::Pr, &[0.1; 2], &[1.0; 2], &mut out),
        e("out", 2, 3)
    );
    assert_eq!(
        ln_phi_shift_batch(&[0.0; 3], &[1.0; 2], &[1.0; 3], &mut out),
        e("t", 3, 2)
    );
    assert_eq!(
        ln_phi_shift_batch(&[0.0; 3], &[1.0; 3], &[1.0; 4], &mut out),
        e("p", 3, 4)
    );
    assert_eq!(
        ln_phi_shift_batch(&[0.0; 2], &[1.0; 2], &[1.0; 2], &mut out),
        e("out", 2, 3)
    );
    assert!(out.iter().all(|r| *r == mark));
}

#[cfg(not(feature = "simd"))]
#[test]
fn kernel_is_scalar() {
    assert_eq!(batch_kernel(), "scalar");
}

/// With the feature, the AVX2 kernel (when the processor has it) and the forced scalar kernel
/// both give the bits of the scalar functions.
#[cfg(feature = "simd")]
#[test]
fn both_kernels_match_scalar() {
    use ricemath_cubic_eos::batch::force_scalar_kernel;
    #[cfg(target_arch = "aarch64")]
    let (fast, name) = (true, "neon");
    #[cfg(not(target_arch = "aarch64"))]
    let (fast, name) = (std::arch::is_x86_feature_detected!("avx2"), "avx2");
    run::<f64>();
    run::<f32>();
    assert_eq!(batch_kernel(), if fast { name } else { "scalar" });
    force_scalar_kernel(true);
    assert_eq!(batch_kernel(), "scalar");
    run::<f64>();
    run::<f32>();
    force_scalar_kernel(false);
}
