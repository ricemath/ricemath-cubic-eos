//! Wilson saturation estimates: oracle replay, independent routes and input boundaries.
mod common;
use ricemath_cubic_eos::wilson::{
    wilson_bubble_pressure, wilson_bubble_temperature, wilson_dew_pressure, wilson_dew_temperature,
    wilson_pressure,
};
use ricemath_cubic_eos::{Component, Error, Float};

fn call<T: Float>(name: &str, c: &[Component<T>], f: &[T], arg: T) -> Result<T, Error> {
    match name {
        "wilson_bubble_pressure" => wilson_bubble_pressure(c, f, arg),
        "wilson_dew_pressure" => wilson_dew_pressure(c, f, arg),
        "wilson_bubble_temperature" => wilson_bubble_temperature(c, f, arg),
        "wilson_dew_temperature" => wilson_dew_temperature(c, f, arg),
        _ => panic!("unknown function {name}"),
    }
}
const NAMES: [&str; 4] = [
    "wilson_bubble_pressure",
    "wilson_dew_pressure",
    "wilson_bubble_temperature",
    "wilson_dew_temperature",
];
fn close<T: Float>(got: T, want: f64, k: f64) {
    assert!(
        (got.to_f64() - want).abs() <= k * T::EPSILON.to_f64() * want.abs(),
        "{got} versus {want}, k={k}"
    );
}
fn replay<T: Float>(text: &str) {
    // Exercise the shared replay path alongside the new fixture format.
    assert_eq!(
        common::replay::<T, _>("wilson_pressure", |a| wilson_pressure(
            &Component {
                tc: a[0],
                pc: a[1],
                omega: a[2]
            },
            a[3]
        ))
        .counts(),
        (54, 18, 36)
    );
    let mut counts = [[0; 3]; 4];
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let v: Vec<_> = line.split('\t').collect();
        assert_eq!(v.len(), 8);
        let i = NAMES.iter().position(|&n| n == v[0]).unwrap();
        let case = common::case(v[1].parse().unwrap());
        let result = call(
            v[0],
            &case.comps::<T>(),
            &case.x::<T>(),
            T::from_f64(v[2].parse().unwrap()),
        );
        counts[i][0] += 1;
        if v[3] == "-" {
            let got = result.unwrap();
            let o: f64 = v[4].parse().unwrap();
            assert_eq!(v[5].parse::<f64>().unwrap().to_bits(), o.abs().to_bits());
            close(got, o, v[6].parse().unwrap());
            assert!((v[7].parse::<f64>().unwrap() - o).abs() <= 1e-9 * o.abs());
            close(
                got,
                v[7].parse().unwrap(),
                1e-9 / T::EPSILON.to_f64() + v[6].parse::<f64>().unwrap(),
            );
            counts[i][2] += 1;
        } else {
            match result.unwrap_err() {
                Error::InvalidInput { name, .. } => {
                    assert_eq!(v[3], format!("InvalidInput:{name}"));
                }
                Error::NoValue { .. } => assert_eq!(v[3], "NoValue"),
                other => panic!("unexpected error {other}"),
            }
            counts[i][1] += 1;
        }
    }
    assert_eq!(counts, [[34, 4, 30], [34, 4, 30], [35, 5, 30], [35, 5, 30]]);
}
#[test]
fn replay_f64() {
    replay::<f64>(include_str!("data/wilson_saturation.tsv"));
}
#[test]
fn replay_f32() {
    replay::<f32>(include_str!("data/wilson_saturation_f32.tsv"));
}

fn properties<T: Float>() {
    for code in [1.0, 2.0, 3.0, 4.0, 5.0, 6.0] {
        let case = common::case(code);
        let c = case.comps::<T>();
        let f = case.x::<T>();
        for t in [150.0, 250.0, 400.0, 600.0].map(T::from_f64) {
            let bubble = wilson_bubble_pressure(&c, &f, t).unwrap();
            let dew = wilson_dew_pressure(&c, &f, t).unwrap();
            assert!(dew <= bubble * (T::ONE + T::from_f64(8.0) * T::EPSILON));
            close(
                wilson_bubble_temperature(&c, &f, bubble).unwrap(),
                t.to_f64(),
                64.0,
            );
            close(
                wilson_dew_temperature(&c, &f, dew).unwrap(),
                t.to_f64(),
                64.0,
            );
            let scaled: Vec<_> = f.iter().map(|&v| v * T::TWO).collect();
            close(
                wilson_bubble_pressure(&c, &scaled, t).unwrap(),
                bubble.to_f64(),
                8.0,
            );
            close(
                wilson_dew_pressure(&c, &scaled, t).unwrap(),
                dew.to_f64(),
                8.0,
            );
            for comp in &c {
                let p = wilson_pressure(comp, t).unwrap();
                close(
                    wilson_bubble_pressure(&[*comp], &[T::ONE], t).unwrap(),
                    p.to_f64(),
                    8.0,
                );
                close(
                    wilson_dew_pressure(&[*comp], &[T::ONE], t).unwrap(),
                    p.to_f64(),
                    8.0,
                );
                close(
                    wilson_bubble_temperature(&[*comp], &[T::ONE], p).unwrap(),
                    t.to_f64(),
                    64.0,
                );
                close(
                    wilson_dew_temperature(&[*comp], &[T::ONE], p).unwrap(),
                    t.to_f64(),
                    64.0,
                );
            }
            let inactive = Component {
                tc: T::from_f64(1e30),
                pc: T::ONE,
                omega: T::ONE,
            };
            close(
                wilson_dew_pressure(&[c[0], inactive], &[T::ONE, T::ZERO], t).unwrap(),
                wilson_pressure(&c[0], t).unwrap().to_f64(),
                8.0,
            );
        }
    }
}
#[test]
fn properties_f64() {
    properties::<f64>();
}
#[test]
fn properties_f32() {
    properties::<f32>();
}

#[test]
fn invalid_inputs() {
    let c = Component {
        tc: 300.0_f64,
        pc: 4e6,
        omega: 0.1,
    };
    for name in NAMES {
        let fraction = if name.contains("dew") { "y" } else { "x" };
        for f in [
            &[][..],
            &[0.0],
            &[-1.0],
            &[f64::NAN],
            &[f64::INFINITY],
            &[1.0, 1.0],
        ] {
            assert!(
                matches!(call(name,&[c],f,300.0),Err(Error::InvalidInput {name,..}) if name == fraction)
            );
        }
        assert!(
            matches!(call(name,&[],&[],300.0),Err(Error::InvalidInput {name,..}) if name == fraction)
        );
        for (bad, field) in [
            (Component { tc: 0.0, ..c }, "tc"),
            (Component { pc: 0.0, ..c }, "pc"),
            (Component { omega: 4.0, ..c }, "omega"),
        ] {
            assert!(
                matches!(call(name,&[bad],&[],0.0),Err(Error::InvalidInput {name,..}) if name == field)
            );
        }
        let constant = Component { omega: -1.0, ..c };
        if name.contains("temperature") {
            for p in [1e3, c.pc, 1e10] {
                assert!(matches!(
                    call(name, &[constant], &[1.0], p),
                    Err(Error::NoValue { .. })
                ));
            }
        } else {
            close(call(name, &[constant], &[1.0], 300.0).unwrap(), c.pc, 8.0);
        }
    }
}

#[test]
fn bubble_temperature_rejects_constant_pressure_floor() {
    fn check<T: Float>() {
        for pc in [1.0, 2.0, 10.0, 100.0, 4e6].map(T::from_f64) {
            let comps = [
                Component {
                    tc: T::from_f64(300.0),
                    pc,
                    omega: -T::ONE,
                },
                Component {
                    tc: T::from_f64(300.0),
                    pc,
                    omega: T::from_f64(0.1),
                },
            ];
            for p in [pc / T::from_f64(4.0), pc / T::TWO] {
                assert!(matches!(
                    wilson_bubble_temperature(&comps, &[T::ONE, T::ONE], p),
                    Err(Error::NoValue { .. })
                ));
            }
        }
    }
    check::<f32>();
    check::<f64>();
}
