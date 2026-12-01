//! The fixture reader and the replay helper, shared by every test file (`mod common;`).
//!
//! [`replay`] runs one function over all its rows of `tests/fixtures/values.tsv` (f64) or
//! `values_f32.tsv` (f32). The rules of the routes O, X and P are written in the header of
//! each fixture file and in the doc of [`replay`]. The helper collects every failed check and
//! panics at the end with the text `failed rows` and the list. `tests/replay_guard.rs` proves
//! that the helper rejects wrong results.
//!
//! A function under test is given as a closure of the numeric arguments of the row, in the
//! order of the fixture key (`a[0]` is `a1`; a column `-` is no argument). Code arguments go
//! through [`family`], [`phase`], [`index`] and [`case`] (a row of
//! `tests/fixtures/cases.tsv`: the components, `kij`, the feed `x`, the K values `k` and the
//! volume shifts `c` of a mixture). Example: `|a| omega_b(family(a[0]))`.
//!
//! Every item here is reachable from [`replay`], so a test file that calls it uses them all
//! (no dead code in any test crate).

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

fn num(field: &str) -> f64 {
    field
        .parse()
        .unwrap_or_else(|e| panic!("bad number {field:?}: {e}"))
}

fn opt(field: &str) -> Option<f64> {
    (field != "-").then(|| num(field))
}

fn fixture_text(name: &str) -> String {
    let path: PathBuf = [env!("CARGO_MANIFEST_DIR"), "tests", "fixtures", name]
        .iter()
        .collect();
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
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
pub(crate) fn rows<T: Float>() -> Vec<Row> {
    let name = file_of::<T>();
    let text = fixture_text(name);
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    let columns = "function\ta1\ta2\ta3\ta4\ta5\ta6\ta7\terror\to\tscale\tk\tx\tmono\tgroup";
    assert_eq!(lines.next(), Some(columns), "{name}: column line");
    lines
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 15, "{name}: bad row {l:?}");
            let value = f[8] == "-";
            Row {
                function: f[0].to_string(),
                args: f[1..8].iter().filter_map(|v| opt(v)).collect(),
                error: (!value).then(|| f[8].to_string()),
                o: if value { num(f[9]) } else { f64::NAN },
                scale: if value { num(f[10]) } else { f64::NAN },
                k: if value { num(f[11]) } else { f64::NAN },
                x: opt(f[12]),
                mono: f[13].to_string(),
                group: f[14].to_string(),
            }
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
        (0..self.tc.len())
            .map(|i| Component {
                tc: T::from_f64(self.tc[i]),
                pc: T::from_f64(self.pc[i]),
                omega: T::from_f64(self.omega[i]),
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
pub(crate) fn case(code: f64) -> Case {
    let text = fixture_text("cases.tsv");
    let want = index(code).to_string();
    let mut out = Case::default();
    for line in text.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        assert_eq!(f.len(), 3, "cases.tsv: bad row {line:?}");
        if f[0] != want {
            continue;
        }
        let v: Vec<f64> = if f[2] == "-" {
            Vec::new()
        } else {
            f[2].split(',').map(num).collect()
        };
        match f[1] {
            "tc" => out.tc = v,
            "pc" => out.pc = v,
            "omega" => out.omega = v,
            "kij" => out.kij = v,
            "x" => out.x = v,
            "k" => out.k = v,
            "c" => out.c = v,
            other => panic!("cases.tsv: unknown field {other}"),
        }
    }
    assert!(!out.x.is_empty(), "cases.tsv: no case {want}");
    out
}

/// A small non-negative integer code as `usize` (family, phase, case, output index).
pub(crate) fn index(code: f64) -> usize {
    assert!(
        (0.0..=1e6).contains(&code) && code.fract().to_bits() == 0,
        "bad code {code}"
    );
    format!("{code:.0}")
        .parse()
        .unwrap_or_else(|e| panic!("bad code {code}: {e}"))
}

/// The family of a code: 0 van der Waals, 1 SRK, 2 PR, 3 PR78.
pub(crate) fn family(code: f64) -> Family {
    match index(code) {
        0 => Family::VanDerWaals,
        1 => Family::Srk,
        2 => Family::Pr,
        3 => Family::Pr78,
        _ => panic!("no family code {code}"),
    }
}

/// The phase of a code: 0 liquid, 1 vapor, 2 stable.
pub(crate) fn phase(code: f64) -> Phase {
    match index(code) {
        0 => Phase::Liquid,
        1 => Phase::Vapor,
        2 => Phase::Stable,
        _ => panic!("no phase code {code}"),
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

impl Report {
    /// `(rows, error_rows, x_rows)`: the counts that a test compares with the fixture.
    pub(crate) fn counts(&self) -> (usize, usize, usize) {
        (self.rows, self.error_rows, self.x_rows)
    }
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
fn self_check<T: Float>() {
    assert_eq!(family(3.0), Family::Pr78);
    assert_eq!(phase(2.0), Phase::Stable);
    let c = case(3.0);
    assert_eq!(c.comps::<T>().len(), c.x::<T>().len());
    assert_eq!(c.kij::<T>().len() + c.k::<T>().len(), 0);
    assert_eq!(c.c::<T>().len(), 5);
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
pub(crate) fn replay<T: Float, F: Fn(&[T]) -> Result<T, Error>>(function: &str, f: F) -> Report {
    let file = file_of::<T>();
    self_check::<T>();
    let eps = T::EPSILON.to_f64();
    let mut report = Report::default();
    let mut failures = Vec::new();
    let mut last: HashMap<String, (f64, f64)> = HashMap::new();
    for r in rows::<T>().iter().filter(|r| r.function == function) {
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
    report
}
