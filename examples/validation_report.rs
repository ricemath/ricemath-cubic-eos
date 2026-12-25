//! Writes the validation report as JSON to the path of the first argument.
//!
//! One line for each function of `PLAN.md` and each type (`f64` first, then `f32`): the rows,
//! the error rows, the route X rows, the largest route O error in units of `eps * scale` and
//! the largest `k` of the rows. The output is the same bytes on every run. The gate compares
//! it with `docs/validation-report.json`.

use core::fmt::Write as _;

#[path = "validation_report/extra.rs"]
mod extra;

use common::{Report, case, family, index, phase, replay};
use ricemath_cubic_eos::{
    Component, Error, FLASH_WORK, Family, FlashPhase, Float, MIX_WORK, Mixture, alpha, ln_phi,
    ln_phi_shift, m_factor, mixture_params, omega_a, omega_b, phase_compositions, pressure,
    pt_flash, pure_a, pure_b, pure_da_dt, rachford_rice, residual_enthalpy, residual_entropy,
    residual_gibbs, translated_volume, wilson_k, wilson_ln_k, wilson_pressure, z_phase, z_roots,
};

/// A missing fixture entry becomes NaN so the replay rejects it.
fn at<T: Float>(a: &[T], i: usize) -> T {
    a.get(i).copied().unwrap_or_else(|| T::from_f64(f64::NAN))
}

type Entry = (&'static str, Report);

fn r<T: Float, F: Fn(&[T]) -> Result<T, Error>>(name: &'static str, f: F) -> Result<Entry, Error> {
    Ok((name, replay::<T, _>(name, f)?))
}

fn comp<T: Float>(a: &[T]) -> Component<T> {
    Component {
        tc: at(a, 1),
        pc: at(a, 2),
        omega: at(a, 3),
    }
}

fn fam<T: Float>(a: &[T]) -> Result<Family, Error> {
    family(at(a, 0).to_f64())
}

/// `mixture_params (family, case, t, code)`.
fn params<T: Float>(a: &[T]) -> Result<T, Error> {
    let c = case(at(a, 1).to_f64())?;
    let comps = c.comps::<T>();
    let kij = c.kij::<T>();
    let mix = Mixture::new(family(at(a, 0).to_f64())?, &comps, &kij)?;
    let n = comps.len();
    let mut work = vec![T::ZERO; MIX_WORK * n];
    let p = mixture_params(&mix, &c.x::<T>(), at(a, 2), &mut work)?;
    Ok(match index(at(a, 3).to_f64())? {
        0 => p.a,
        1 => p.b,
        2 => p.da_dt,
        i => at(&work, 2 * n + i - 3),
    })
}

fn coefficients<T: Float>(a: &[T]) -> Result<T, Error> {
    let c = case(at(a, 1).to_f64())?;
    let comps = c.comps::<T>();
    let kij = c.kij::<T>();
    let mix = Mixture::new(family(at(a, 0).to_f64())?, &comps, &kij)?;
    let n = comps.len();
    let mut work = vec![T::ZERO; MIX_WORK * n];
    let mut out = vec![T::ZERO; n];
    ln_phi(
        &mix,
        &c.x::<T>(),
        at(a, 2),
        at(a, 3),
        at(a, 4),
        &mut work,
        &mut out,
    )?;
    Ok(at(&out, index(at(a, 5).to_f64())?))
}

type Residual<T> = fn(&Mixture<'_, T>, &[T], T, T, T, &mut [T]) -> Result<T, Error>;

fn residual_row<T: Float>(function: Residual<T>, a: &[T]) -> Result<T, Error> {
    let c = case(at(a, 1).to_f64())?;
    let comps = c.comps::<T>();
    let kij = c.kij::<T>();
    let mix = Mixture::new(family(at(a, 0).to_f64())?, &comps, &kij)?;
    let mut work = vec![T::ZERO; MIX_WORK * comps.len()];
    function(&mix, &c.x::<T>(), at(a, 2), at(a, 3), at(a, 4), &mut work)
}

fn pressure_row<T: Float>(a: &[T]) -> Result<T, Error> {
    let c = case(at(a, 1).to_f64())?;
    let comps = c.comps::<T>();
    let kij = c.kij::<T>();
    let mix = Mixture::new(family(at(a, 0).to_f64())?, &comps, &kij)?;
    let mut work = vec![T::ZERO; MIX_WORK * comps.len()];
    pressure(&mix, &c.x::<T>(), at(a, 2), at(a, 3), &mut work)
}

fn translated_row<T: Float>(a: &[T]) -> Result<T, Error> {
    let c = case(at(a, 0).to_f64())?;
    translated_volume(&c.x::<T>(), &c.c::<T>(), at(a, 1))
}

fn roots_row<T: Float>(a: &[T]) -> Result<T, Error> {
    let r = z_roots(family(at(a, 0).to_f64())?, at(a, 1), at(a, 2))?;
    Ok(match index(at(a, 3).to_f64())? {
        0 => T::from_f64(f64::from(u32::try_from(r.count).unwrap_or(u32::MAX))),
        i => at(&r.z, i - 1),
    })
}

fn compositions_row<T: Float>(a: &[T]) -> Result<T, Error> {
    let c = case(at(a, 0).to_f64())?;
    let n = c.x::<T>().len();
    let mut x = vec![T::ZERO; n];
    let mut y = vec![T::ZERO; n];
    phase_compositions(&c.x::<T>(), &c.k::<T>(), at(a, 1), &mut x, &mut y)?;
    let i = index(at(a, 2).to_f64())?;
    Ok(if i < n { at(&x, i) } else { at(&y, i - n) })
}

fn flash_value<T: Float>(a: &[T]) -> Result<T, Error> {
    let c = case(at(a, 1).to_f64())?;
    let comps = c.comps::<T>();
    let kij = c.kij::<T>();
    let mix = Mixture::new(family(at(a, 0).to_f64())?, &comps, &kij)?;
    let n = comps.len();
    let mut work = vec![T::ZERO; FLASH_WORK * n];
    let mut x = vec![T::ZERO; n];
    let mut y = vec![T::ZERO; n];
    let f = pt_flash(
        &mix,
        &c.x::<T>(),
        at(a, 2),
        at(a, 3),
        &mut work,
        &mut x,
        &mut y,
    )?;
    Ok(match index(at(a, 4).to_f64())? {
        0 => f.v,
        1 => T::from_f64(match f.phase {
            FlashPhase::Liquid => 0.0,
            FlashPhase::Vapor => 1.0,
            FlashPhase::TwoPhase => 2.0,
            FlashPhase::Single => 3.0,
            _ => 4.0,
        }),
        2 => f.z_liquid,
        3 => f.z_vapor,
        i if i < 4 + n => at(&x, i - 4),
        i => at(&y, i - 4 - n),
    })
}

/// The 23 functions of `PLAN.md`, in the order of its table.
fn all<T: Float>() -> Result<Vec<Entry>, Error> {
    let w = |a: &[T]| Component {
        tc: at(a, 0),
        pc: at(a, 1),
        omega: at(a, 2),
    };
    let mut entries = [
        r::<T, _>("omega_a", |a| Ok(omega_a::<T>(fam(a)?))),
        r::<T, _>("omega_b", |a| Ok(omega_b::<T>(fam(a)?))),
        r::<T, _>("m_factor", |a| m_factor(fam(a)?, at(a, 1))),
        r::<T, _>("alpha", |a| alpha(fam(a)?, at(a, 1), at(a, 2))),
        r::<T, _>("pure_a", |a| pure_a(fam(a)?, &comp(a), at(a, 4))),
        r::<T, _>("pure_da_dt", |a| pure_da_dt(fam(a)?, &comp(a), at(a, 4))),
        r::<T, _>("pure_b", |a| pure_b(fam(a)?, &comp(a))),
        r::<T, _>("mixture_params", params),
    ]
    .into_iter()
    .collect::<Result<Vec<_>, _>>()?;
    let rest = [
        r::<T, _>("z_roots", roots_row),
        r::<T, _>("z_phase", |a| {
            z_phase(
                family(at(a, 0).to_f64())?,
                at(a, 1),
                at(a, 2),
                phase(at(a, 3).to_f64())?,
            )
        }),
        r::<T, _>("ln_phi", coefficients),
        r::<T, _>("residual_enthalpy", |a| {
            residual_row(residual_enthalpy::<T>, a)
        }),
        r::<T, _>("residual_entropy", |a| {
            residual_row(residual_entropy::<T>, a)
        }),
        r::<T, _>("residual_gibbs", |a| residual_row(residual_gibbs::<T>, a)),
        r::<T, _>("pressure", pressure_row),
        r::<T, _>("translated_volume", translated_row),
        r::<T, _>("ln_phi_shift", |a| {
            ln_phi_shift(at(a, 0), at(a, 1), at(a, 2))
        }),
        r::<T, _>("rachford_rice", |a| {
            let c = case(at(a, 0).to_f64())?;
            rachford_rice(&c.x::<T>(), &c.k::<T>())
        }),
        r::<T, _>("phase_compositions", compositions_row),
        r::<T, _>("wilson_k", |a| wilson_k(&w(a), at(a, 3), at(a, 4))),
        r::<T, _>("wilson_ln_k", |a| wilson_ln_k(&w(a), at(a, 3), at(a, 4))),
        r::<T, _>("wilson_pressure", |a| wilson_pressure(&w(a), at(a, 3))),
        r::<T, _>("pt_flash", flash_value),
    ]
    .into_iter()
    .collect::<Result<Vec<_>, _>>()?;
    entries.extend(rest);
    Ok(entries)
}

/// The functions that are added after the first release, in the order of the report.
fn extras<T: Float>() -> Result<Vec<extra::Extra>, Error> {
    let mut all = extra::alpha::<T>()?;
    all.extend(extra::d2a::<T>()?);
    all.extend(extra::wilson_saturation::<T>()?);
    all.extend(extra::wilson_flash_rows::<T>()?);
    all.extend(extra::pure_saturation::<T>()?);
    all.extend(extra::mix_saturation::<T>()?);
    all.extend(extra::stability::<T>()?);
    all.extend(extra::mixing_ge::<T>()?);
    all.extend(extra::flash_energy::<T>()?);
    all.extend(extra::flash_stable::<T>()?);
    all.extend(extra::envelope::<T>()?);
    all.extend(extra::critical::<T>()?);
    Ok(all)
}

/// The largest `k` of the value rows of `function`.
fn max_k<T: Float>(function: &str) -> Result<f64, Error> {
    Ok(common::rows::<T>()?
        .iter()
        .filter(|r| r.function == function)
        .fold(0.0_f64, |m, r| m.max(r.k)))
}

fn line(
    out: &mut String,
    name: &str,
    ty: &str,
    r: &Report,
    k: f64,
    last: bool,
) -> Result<(), core::fmt::Error> {
    let (rows, error_rows, x_rows) = (r.rows, r.error_rows, r.x_rows);
    let comma = if last { "" } else { "," };
    writeln!(
        out,
        "  {{\"function\":\"{name}\",\"type\":\"{ty}\",\"rows\":{rows},\"error_rows\":{error_rows},\"x_rows\":{x_rows},\"worst\":{:.3e},\"k\":{k:.3e}}}{comma}",
        r.worst
    )
}

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let path = std::env::args()
        .nth(1)
        .ok_or("usage: validation_report <output path>")?;
    std::fs::write(path, render_report()?)?;
    Ok(())
}

fn render_report() -> Result<String, Box<dyn core::error::Error>> {
    let (a, b) = (all::<f64>()?, all::<f32>()?);
    let (e64, e32) = (extras::<f64>()?, extras::<f32>()?);
    let mut out = String::from("[\n");
    for ((name, r64), (_, r32)) in a.iter().zip(b.iter()) {
        line(&mut out, name, "f64", r64, max_k::<f64>(name)?, false)?;
        line(&mut out, name, "f32", r32, max_k::<f32>(name)?, false)?;
    }
    for (i, (name, r64, k64)) in e64.iter().enumerate() {
        let r32 = e32.iter().find(|e| e.0 == *name);
        let last = i + 1 == e64.len();
        line(&mut out, name, "f64", r64, *k64, last && r32.is_none())?;
        if let Some((_, r32, k32)) = r32 {
            line(&mut out, name, "f32", r32, *k32, last)?;
        }
    }
    out.push_str("]\n");
    Ok(out)
}

/// Given both float types, when replayed, then every function has rows within its bound.
#[test]
fn report_covers_both_types_within_bounds() -> Result<(), Error> {
    let (a, b) = (all::<f64>()?, all::<f32>()?);
    assert_eq!((a.len(), b.len()), (23, 23));
    for ((name, r64), (other, r32)) in a.iter().zip(&b) {
        assert_eq!(name, other);
        for (report, k) in [(r64, max_k::<f64>(name)?), (r32, max_k::<f32>(name)?)] {
            assert!(report.rows > report.error_rows);
            assert!(report.x_rows > 0);
            assert!(report.worst.is_finite() && report.worst <= k);
        }
    }
    Ok(())
}

// Report-specific fallible fixture reader; the shared test helper remains test-only.
mod common {
    use std::collections::HashMap;
    use std::fs;
    use std::path::PathBuf;

    use ricemath_cubic_eos::{Component, Error, Family, Float, Phase};

    /// One data row of a fixture file.
    #[derive(Clone, Debug)]
    pub(crate) struct Row {
        /// The function name.
        pub(crate) function: String,
        /// The arguments `a1` to `a7` that are not `-`, as `f64` (exact values of the type).
        pub(crate) args: Vec<f64>,
        /// `None`, or the expected error: `NoValue` or `InvalidInput:<name>`.
        pub(crate) error: Option<String>,
        /// Route O: the oracle value (rounded to `f64`).
        pub(crate) o: f64,
        /// The scale of the bound (`|o|`).
        pub(crate) scale: f64,
        /// The tolerance factor of the bound.
        pub(crate) k: f64,
        /// Route X: the numpy/scipy value, where the row has one.
        pub(crate) x: Option<f64>,
        /// Route P: `up`, `down` or `-`.
        pub(crate) mono: String,
        /// The group of the monotonic check.
        pub(crate) group: String,
    }

    const FIXTURE_ERROR: Error = Error::InvalidInput {
        name: "fixture",
        reason: "invalid report fixture",
    };

    fn num(field: &str) -> Result<f64, Error> {
        field.parse().map_err(|_| FIXTURE_ERROR)
    }

    fn opt(field: &str) -> Result<Option<f64>, Error> {
        if field == "-" {
            Ok(None)
        } else {
            num(field).map(Some)
        }
    }

    fn fixture_text(name: &str) -> Result<String, Error> {
        let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
            .iter()
            .collect();
        fs::read_to_string(path).map_err(|_| FIXTURE_ERROR)
    }

    /// The name of the fixture file of the type `T`.
    pub(crate) fn file_of<T: Float>() -> &'static str {
        if T::MANTISSA_DIGITS == 53 {
            "values.tsv"
        } else {
            "values_f32.tsv"
        }
    }

    /// Reads every data row of the fixture file of the type `T` (the `#` lines are the header).
    pub(crate) fn rows<T: Float>() -> Result<Vec<Row>, Error> {
        let name = file_of::<T>();
        let text = fixture_text(name)?;
        let mut lines = text.lines().filter(|l| !l.starts_with('#'));
        let columns = "function\ta1\ta2\ta3\ta4\ta5\ta6\ta7\terror\to\tscale\tk\tx\tmono\tgroup";
        assert_eq!(lines.next(), Some(columns), "{name}: column line");
        lines
            .map(|l| {
                let fields: Vec<&str> = l.split('\t').collect();
                let f: [&str; 15] = fields.try_into().map_err(|_| FIXTURE_ERROR)?;
                let [
                    function,
                    a1,
                    a2,
                    a3,
                    a4,
                    a5,
                    a6,
                    a7,
                    error,
                    o,
                    scale,
                    k,
                    x,
                    mono,
                    group,
                ] = f;
                let value = error == "-";
                Ok(Row {
                    function: function.to_string(),
                    args: [a1, a2, a3, a4, a5, a6, a7]
                        .into_iter()
                        .map(opt)
                        .collect::<Result<Vec<_>, _>>()?
                        .into_iter()
                        .flatten()
                        .collect(),
                    error: (!value).then(|| error.to_string()),
                    o: if value { num(o)? } else { f64::NAN },
                    scale: if value { num(scale)? } else { f64::NAN },
                    k: if value { num(k)? } else { f64::NAN },
                    x: opt(x)?,
                    mono: mono.to_string(),
                    group: group.to_string(),
                })
            })
            .collect()
    }

    /// One case of `tests/fixtures/cases.tsv` (values exact in f32 and f64). A field that the
    /// case does not have is empty.
    #[derive(Clone, Debug, Default)]
    pub(crate) struct Case {
        /// Critical temperatures in K.
        pub(crate) tc: Vec<f64>,
        /// Critical pressures in Pa.
        pub(crate) pc: Vec<f64>,
        /// Acentric factors.
        pub(crate) omega: Vec<f64>,
        /// Row-major `k_ij` (empty: all 0).
        pub(crate) kij: Vec<f64>,
        /// The feed (mole fractions or amounts).
        pub(crate) x: Vec<f64>,
        /// K values.
        pub(crate) k: Vec<f64>,
        /// Volume shifts in m^3/mol.
        pub(crate) c: Vec<f64>,
    }

    fn conv<T: Float>(v: &[f64]) -> Vec<T> {
        v.iter().map(|&x| T::from_f64(x)).collect()
    }

    impl Case {
        /// The components in the type `T`.
        pub(crate) fn comps<T: Float>(&self) -> Vec<Component<T>> {
            self.tc
                .iter()
                .zip(&self.pc)
                .zip(&self.omega)
                .map(|((&tc, &pc), &omega)| Component {
                    tc: T::from_f64(tc),
                    pc: T::from_f64(pc),
                    omega: T::from_f64(omega),
                })
                .collect()
        }
        /// `kij` in the type `T`.
        pub(crate) fn kij<T: Float>(&self) -> Vec<T> {
            conv(&self.kij)
        }
        /// The feed in the type `T`.
        pub(crate) fn x<T: Float>(&self) -> Vec<T> {
            conv(&self.x)
        }
        /// The K values in the type `T`.
        pub(crate) fn k<T: Float>(&self) -> Vec<T> {
            conv(&self.k)
        }
        /// The volume shifts in the type `T`.
        pub(crate) fn c<T: Float>(&self) -> Vec<T> {
            conv(&self.c)
        }
    }

    /// The case of a code (`a[i].to_f64()` of a case argument).
    pub(crate) fn case(code: f64) -> Result<Case, Error> {
        let text = fixture_text("cases.tsv")?;
        let want = index(code)?.to_string();
        let mut out = Case::default();
        for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
            let fields: Vec<&str> = line.split('\t').collect();
            let [id, field, values]: [&str; 3] = fields.try_into().map_err(|_| FIXTURE_ERROR)?;
            if id != want {
                continue;
            }
            let v: Vec<f64> = if values == "-" {
                Vec::new()
            } else {
                values.split(',').map(num).collect::<Result<_, _>>()?
            };
            match field {
                "tc" => out.tc = v,
                "pc" => out.pc = v,
                "omega" => out.omega = v,
                "kij" => out.kij = v,
                "x" => out.x = v,
                "k" => out.k = v,
                "c" => out.c = v,
                _ => return Err(FIXTURE_ERROR),
            }
        }
        assert!(!out.x.is_empty(), "cases.tsv: no case {want}");
        if out.tc.len() != out.pc.len() || out.tc.len() != out.omega.len() {
            return Err(FIXTURE_ERROR);
        }
        Ok(out)
    }

    /// A small non-negative integer code as `usize` (family, phase, case, output index).
    pub(crate) fn index(code: f64) -> Result<usize, Error> {
        assert!(
            (0.0..=1e6).contains(&code) && code.fract().to_bits() == 0,
            "bad code {code}"
        );
        format!("{code:.0}").parse().map_err(|_| FIXTURE_ERROR)
    }

    /// The family of a code: 0 van der Waals, 1 SRK, 2 PR, 3 PR78.
    pub(crate) fn family(code: f64) -> Result<Family, Error> {
        match index(code)? {
            0 => Ok(Family::VanDerWaals),
            1 => Ok(Family::Srk),
            2 => Ok(Family::Pr),
            3 => Ok(Family::Pr78),
            _ => Err(FIXTURE_ERROR),
        }
    }

    /// The phase of a code: 0 liquid, 1 vapor, 2 stable.
    pub(crate) fn phase(code: f64) -> Result<Phase, Error> {
        match index(code)? {
            0 => Ok(Phase::Liquid),
            1 => Ok(Phase::Vapor),
            2 => Ok(Phase::Stable),
            _ => Err(FIXTURE_ERROR),
        }
    }

    /// What a replay did. A test compares the counts with the numbers of the fixture.
    #[derive(Clone, Copy, Debug, Default, PartialEq)]
    pub(crate) struct Report {
        /// The rows of the function.
        pub(crate) rows: usize,
        /// The rows that must give an error (`NoValue` or `InvalidInput`).
        pub(crate) error_rows: usize,
        /// The rows with a route X value.
        pub(crate) x_rows: usize,
        /// The largest error of route O, in units of `eps * scale` of its row (the bound is `k`).
        pub(crate) worst: f64,
    }

    /// `err <= bound`, false for NaN: the form of every bound check of the helper.
    fn within(err: f64, bound: f64) -> bool {
        err <= bound
    }

    fn error_matches(want: &str, got: Result<f64, Error>) -> bool {
        match want.strip_prefix("InvalidInput:") {
            Some(name) => matches!(got, Err(Error::InvalidInput { name: n, .. }) if n == name),
            None => matches!(got, Err(Error::NoValue { .. })),
        }
    }

    /// The code tables of the fixture header (a self-check of [`family`], [`phase`] and
    /// [`case`]).
    fn self_check<T: Float>() -> Result<(), Error> {
        assert_eq!(family(3.0)?, Family::Pr78);
        assert_eq!(phase(2.0)?, Phase::Stable);
        let c = case(3.0)?;
        assert_eq!(c.comps::<T>().len(), c.x::<T>().len());
        assert_eq!(c.kij::<T>().len() + c.k::<T>().len(), 0);
        assert_eq!(c.c::<T>().len(), 5);
        Ok(())
    }

    /// Replays every row of `function` through `f(args)`, in the type `T`.
    ///
    /// - Column `error`: `NoValue` must give `Error::NoValue`; `InvalidInput:<name>` must give
    ///   `Error::InvalidInput` with that name.
    /// - Route O, other rows: `|y - o| <= k * eps * scale` (a row with scale 0 must give
    ///   exactly `o`).
    /// - Route X: `|y - x| <= k * eps * scale + |x - o|` where the row has an `x`.
    /// - Route P, column `mono` (`up` or `down`): over the rows of one `group` in the order of
    ///   the file, no step against the direction larger than `2 * k * eps * scale` (the larger
    ///   bound of the two rows).
    pub(crate) fn replay<T: Float, F: Fn(&[T]) -> Result<T, Error>>(
        function: &str,
        f: F,
    ) -> Result<Report, Error> {
        let file = file_of::<T>();
        self_check::<T>()?;
        let eps = T::EPSILON.to_f64();
        let mut report = Report::default();
        let mut failures = Vec::new();
        let mut last: HashMap<String, (f64, f64)> = HashMap::new();
        for r in rows::<T>()?.iter().filter(|r| r.function == function) {
            report.rows += 1;
            let at = format!("{file} {function}{:?}", r.args);
            let a: Vec<T> = r.args.iter().map(|&v| T::from_f64(v)).collect();
            let got = f(&a).map(Float::to_f64);
            if let Some(want) = &r.error {
                report.error_rows += 1;
                if !error_matches(want, got) {
                    failures.push(format!("{at}: expected {want}, got {got:?}"));
                }
                continue;
            }
            let y = match got {
                Ok(y) => y,
                Err(err) => {
                    failures.push(format!("{at}: expected {:e}, got the error {err:?}", r.o));
                    continue;
                }
            };
            let unit = eps * r.scale;
            let bound = r.k * unit;
            if unit > 0.0 {
                report.worst = report.worst.max((y - r.o).abs() / unit);
            }
            if !within((y - r.o).abs(), bound) {
                failures.push(format!(
                    "{at}: route O: got {y:e}, oracle {:e}, error {:e}, bound {bound:e}",
                    r.o,
                    (y - r.o).abs()
                ));
            }
            if let Some(x) = r.x {
                report.x_rows += 1;
                if !within((y - x).abs(), bound + (x - r.o).abs()) {
                    failures.push(format!("{at}: route X: got {y:e}, numpy {x:e}"));
                }
            }
            if r.mono != "-" {
                if let Some(&(py, pb)) = last.get(&r.group) {
                    let step = if r.mono == "up" { y - py } else { py - y };
                    if !within(-step, 2.0 * bound.max(pb)) {
                        failures.push(format!("{at}: route P: not {}: {py:e} then {y:e}", r.mono));
                    }
                }
                last.insert(r.group.clone(), (y, bound));
            }
        }
        assert!(report.rows > 0, "{file}: no rows of {function}");
        assert!(
            failures.is_empty(),
            "{file} {function}: {} failed rows:\n{}",
            failures.len(),
            failures.join("\n")
        );
        Ok(report)
    }

    #[cfg(test)]
    mod tests {
        use super::{family, num, opt, phase};

        /// Given the generated fixtures, when rendered, then the report is byte-identical.
        #[test]
        fn report_matches_committed_bytes() {
            assert_eq!(
                crate::render_report().unwrap(),
                include_str!("../docs/validation-report.json")
            );
        }

        /// Given invalid numeric fields or codes, when decoded, then errors are returned.
        #[test]
        fn invalid_fields_and_codes_return_errors() {
            assert!(num("invalid").is_err());
            assert_eq!(opt("-").unwrap(), None);
            assert!(opt("invalid").is_err());
            assert!(family(4.0).is_err());
            assert!(phase(3.0).is_err());
        }
    }
}
