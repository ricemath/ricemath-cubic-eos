//! Native results of every fixture row through the numbered `call` of the module, written as
//! `R` lines for the WebAssembly replay (`wasm/tests/replay.mjs`). The Python and Perl replays
//! read the same lines.
//!
//! Each line has eight tab-separated fields: `R`, the type (`f64` or `f32`), the function
//! number, the row (`file:line`), the arguments and the results (each value as 16 hex digits of
//! `to_bits`, comma-separated, `-` when empty), the status (0, the C code of a core error) and
//! the name of the argument that the error names (`-` when none). The last line is `END <count>`.
//! A `BadCall`, or a row whose outcome is not the one of its error column, is a failure
//! (standard error, exit 1). A row whose error comes only from the length of a caller buffer
//! (`work`, `out`, `x`, `y` of the core call) has no such argument in the module; it is
//! listed by file and row below, with the Rust test covering the buffer error, and skipped.
use ricemath_cubic_eos_wasm::{FUNCTION_NAMES, Fault, call};
use std::io::Write as _;
use std::process::ExitCode;

const CASES: &str = include_str!("../../tests/fixtures/cases.tsv");
const FILES: [(&str, &str); 14] = [
    ("values", include_str!("../../tests/fixtures/values.tsv")),
    (
        "values_f32",
        include_str!("../../tests/fixtures/values_f32.tsv"),
    ),
    (
        "mix_saturation",
        include_str!("../../tests/data/mix_saturation.tsv"),
    ),
    (
        "mix_saturation_f32",
        include_str!("../../tests/data/mix_saturation_f32.tsv"),
    ),
    (
        "mixing_d2a",
        include_str!("../../tests/data/mixing_d2a.tsv"),
    ),
    (
        "mixing_d2a_f32",
        include_str!("../../tests/data/mixing_d2a_f32.tsv"),
    ),
    (
        "pure_saturation",
        include_str!("../../tests/data/pure_saturation.tsv"),
    ),
    (
        "pure_saturation_f32",
        include_str!("../../tests/data/pure_saturation_f32.tsv"),
    ),
    ("stability", include_str!("../../tests/data/stability.tsv")),
    (
        "stability_f32",
        include_str!("../../tests/data/stability_f32.tsv"),
    ),
    (
        "wilson_flash",
        include_str!("../../tests/data/wilson_flash.tsv"),
    ),
    (
        "wilson_flash_f32",
        include_str!("../../tests/data/wilson_flash_f32.tsv"),
    ),
    (
        "wilson_saturation",
        include_str!("../../tests/data/wilson_saturation.tsv"),
    ),
    (
        "wilson_saturation_f32",
        include_str!("../../tests/data/wilson_saturation_f32.tsv"),
    ),
];

type Res<V> = Result<V, String>;

/// One case of `cases.tsv`.
#[derive(Default)]
struct Case {
    code: f64,
    comps: Vec<f64>,
    kij: Vec<f64>,
    x: Vec<f64>,
    k: Vec<f64>,
    c: Vec<f64>,
}

/// One call to make, and the error that its row expects.
struct Job {
    name: String,
    args: Vec<f64>,
    error: Option<String>,
}

/// What a call gave.
struct Outcome {
    status: i32,
    out: Vec<f64>,
    field: String,
}

fn num(s: &str) -> Res<f64> {
    s.parse().map_err(|e| format!("bad number {s:?}: {e}"))
}

fn nums(s: &str) -> Res<Vec<f64>> {
    if s == "-" {
        Ok(Vec::new())
    } else {
        s.split(',').map(num).collect()
    }
}

fn field<'a>(f: &[&'a str], i: usize) -> Res<&'a str> {
    f.get(i).copied().ok_or_else(|| format!("no field {i}"))
}

fn at(a: &[f64], i: usize) -> Res<f64> {
    a.get(i).copied().ok_or_else(|| format!("no argument {i}"))
}

fn parse_cases() -> Res<Vec<Case>> {
    let mut cases: Vec<Case> = Vec::new();
    let (mut tc, mut pc): (Vec<f64>, Vec<f64>) = (Vec::new(), Vec::new());
    for line in CASES.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        let Ok(code) = num(field(&f, 0)?) else {
            continue;
        };
        if cases
            .last()
            .is_none_or(|c| c.code.to_bits() != code.to_bits())
        {
            cases.push(Case {
                code,
                ..Case::default()
            });
        }
        let v = nums(field(&f, 2)?)?;
        let name = field(&f, 1)?;
        if let Some(c) = cases.last_mut() {
            match name {
                "tc" => tc = v,
                "pc" => pc = v,
                "omega" => {
                    for ((a, b), w) in tc.iter().zip(&pc).zip(&v) {
                        c.comps.extend([*a, *b, *w]);
                    }
                }
                "kij" => c.kij = v,
                "x" => c.x = v,
                "k" => c.k = v,
                "c" => c.c = v,
                other => return Err(format!("cases.tsv: unknown field {other}")),
            }
        }
    }
    Ok(cases)
}

fn find(cases: &[Case], code: f64) -> Res<&Case> {
    cases
        .iter()
        .find(|c| c.code.to_bits() == code.to_bits())
        .ok_or_else(|| format!("no case {code}"))
}

fn count(n: usize) -> Res<f64> {
    u32::try_from(n)
        .map(f64::from)
        .map_err(|e| format!("count: {e}"))
}

/// The components `lo..hi` of a case as the argument list: the count, then `tc pc omega` each.
fn comps_part(c: &Case, lo: usize, hi: usize) -> Res<Vec<f64>> {
    let part = c
        .comps
        .get(3 * lo..3 * hi)
        .ok_or_else(|| "components out of range".to_string())?;
    let mut out = vec![count(part.len() / 3)?];
    out.extend_from_slice(part);
    Ok(out)
}

/// A mixture as the argument list: family, components, `kij`.
fn mixture(family: f64, c: &Case, lo: usize, hi: usize) -> Res<Vec<f64>> {
    let mut out = vec![family];
    out.extend(comps_part(c, lo, hi)?);
    out.push(count(c.kij.len())?);
    out.extend_from_slice(&c.kij);
    Ok(out)
}

fn whole(c: &Case) -> usize {
    c.comps.len() / 3
}

/// The arguments of a row of `values.tsv`: the numeric fields `a1..` of the row.
fn values_args(cases: &[Case], name: &str, a: &[f64]) -> Res<Vec<f64>> {
    let case_at = |i: usize| find(cases, at(a, i)?);
    let mixed = |end: usize| -> Res<Vec<f64>> {
        let c = case_at(1)?;
        let mut out = mixture(at(a, 0)?, c, 0, whole(c))?;
        out.extend_from_slice(&c.x);
        out.extend_from_slice(a.get(2..end).ok_or("too few arguments")?);
        Ok(out)
    };
    let lists = |tail: Option<usize>, with_c: bool| -> Res<Vec<f64>> {
        let c = case_at(0)?;
        let mut out = vec![count(c.x.len())?];
        out.extend_from_slice(&c.x);
        out.extend_from_slice(if with_c { &c.c } else { &c.k });
        if let Some(i) = tail {
            out.push(at(a, i)?);
        }
        Ok(out)
    };
    match name {
        "z_roots" => Ok(a.get(..3).ok_or("too few arguments")?.to_vec()),
        "mixture_params" => mixed(3),
        "ln_phi" | "residual_enthalpy" | "residual_entropy" | "residual_gibbs" => mixed(5),
        "pressure" | "pt_flash" => mixed(4),
        "translated_volume" => lists(Some(1), true),
        "rachford_rice" => lists(None, false),
        "phase_compositions" => lists(Some(1), false),
        _ => Ok(a.to_vec()),
    }
}

fn values_job(cases: &[Case], f: &[&str]) -> Res<Job> {
    let a: Vec<f64> = f
        .get(1..8)
        .ok_or("short row")?
        .iter()
        .filter(|s| **s != "-")
        .map(|s| num(s))
        .collect::<Res<_>>()?;
    let name = field(f, 0)?;
    let error = field(f, 8)?;
    Ok(Job {
        name: name.to_string(),
        args: values_args(cases, name, &a)?,
        error: (error != "-").then(|| error.to_string()),
    })
}

fn error_of(f: &[&str], i: usize) -> Res<Option<String>> {
    let e = field(f, i)?;
    Ok((e != "-").then(|| e.to_string()))
}

fn mix_saturation_job(cases: &[Case], f: &[&str]) -> Res<Job> {
    let c = find(cases, 3.0)?;
    let j: usize = field(f, 2)?
        .parse()
        .map_err(|e| format!("case index: {e}"))?;
    let (lo, hi) = *[(0, 2), (1, 3), (2, 4), (1, 4)]
        .get(j)
        .ok_or("no such subset")?;
    let mut feed = vec![1.0; hi - lo];
    let mut t = num(field(f, 3)?)?;
    match field(f, 4)? {
        "InvalidInput:x" => feed.fill(-1.0),
        "InvalidInput:t" => t = 0.0,
        "NoValue" => t = 1000.0,
        _ => {}
    }
    let mut args = mixture(num(field(f, 1)?)?, c, lo, hi)?;
    args.extend(feed);
    args.push(t);
    Ok(Job {
        name: field(f, 0)?.to_string(),
        args,
        error: error_of(f, 4)?,
    })
}

fn mixing_d2a_job(cases: &[Case], f: &[&str]) -> Res<Job> {
    let c = find(cases, num(field(f, 2)?)?)?;
    let mut args = mixture(num(field(f, 1)?)?, c, 0, whole(c))?;
    args.extend_from_slice(&c.x);
    args.push(num(field(f, 3)?)?);
    let error = field(f, 4)?;
    Ok(Job {
        name: field(f, 0)?.to_string(),
        args,
        error: error
            .starts_with("InvalidInput:")
            .then(|| error.to_string()),
    })
}

fn pure_saturation_job(f: &[&str]) -> Res<Job> {
    let args = f
        .get(1..6)
        .ok_or("short row")?
        .iter()
        .map(|s| num(s))
        .collect::<Res<_>>()?;
    Ok(Job {
        name: field(f, 0)?.to_string(),
        args,
        error: error_of(f, 7)?,
    })
}

fn stability_job(cases: &[Case], f: &[&str]) -> Res<Job> {
    let c = find(cases, num(field(f, 2)?)?)?;
    let name = field(f, 0)?;
    let mut z = c.x.clone();
    let mut w: Vec<f64> = c.x.iter().rev().copied().collect();
    let (mut t, mut p) = (num(field(f, 3)?)?, num(field(f, 4)?)?);
    match field(f, 5)? {
        "InvalidInput:z" => z.fill(0.0),
        "InvalidInput:w" => w.fill(0.0),
        "InvalidInput:t" => t = 0.0,
        "InvalidInput:p" => p = 0.0,
        _ => {}
    }
    let mut args = mixture(num(field(f, 1)?)?, c, 0, whole(c))?;
    args.extend(z);
    if name != "stability_test" {
        args.extend(w);
    }
    args.extend([t, p]);
    Ok(Job {
        name: name.to_string(),
        args,
        error: error_of(f, 5)?,
    })
}

/// A row with a case, then the numeric fields `from..to` after the feed: the Wilson functions.
fn wilson_job(cases: &[Case], f: &[&str], from: usize, to: usize, error: usize) -> Res<Job> {
    let c = find(cases, num(field(f, 1)?)?)?;
    let mut args = comps_part(c, 0, whole(c))?;
    args.extend_from_slice(&c.x);
    for i in from..to {
        args.push(num(field(f, i)?)?);
    }
    Ok(Job {
        name: field(f, 0)?.to_string(),
        args,
        error: if error == 0 {
            None
        } else {
            error_of(f, error)?
        },
    })
}

fn job(cases: &[Case], file: &str, f: &[&str]) -> Res<Job> {
    match file.trim_end_matches("_f32") {
        "values" => values_job(cases, f),
        "mix_saturation" => mix_saturation_job(cases, f),
        "mixing_d2a" => mixing_d2a_job(cases, f),
        "pure_saturation" => pure_saturation_job(f),
        "stability" => stability_job(cases, f),
        "wilson_flash" => {
            let mut j = wilson_job(cases, f, 2, 4, 0)?;
            let k = nums(field(f, 5)?)?;
            if !k.iter().any(|v| *v < 1.0) || !k.iter().any(|v| *v > 1.0) {
                j.error = Some("InvalidInput:k".to_string());
            }
            Ok(j)
        }
        "wilson_saturation" => wilson_job(cases, f, 2, 3, 3),
        other => Err(format!("no reader for {other}")),
    }
}

fn run(single: bool, number: u32, args: &[f64]) -> Res<Outcome> {
    let mut out = Vec::new();
    let done = if single {
        call::<f32>(number, args, &mut out)
    } else {
        call::<f64>(number, args, &mut out)
    };
    match done {
        Ok(()) => Ok(Outcome {
            status: 0,
            out,
            field: "-".to_string(),
        }),
        Err(Fault::BadCall(why)) => Err(format!("BadCall: {why}")),
        Err(Fault::Core(fault)) => {
            let d = fault.detail();
            let bytes: Vec<u8> = d
                .field
                .iter()
                .map(|c| c.to_ne_bytes()[0])
                .take_while(|b| *b != 0)
                .collect();
            let name = String::from_utf8_lossy(&bytes).into_owned();
            Ok(Outcome {
                status: d.code,
                out: Vec::new(),
                field: if name.is_empty() {
                    "-".to_string()
                } else {
                    name
                },
            })
        }
    }
}

/// Check the row's error class and, for an invalid input, the detail field.
fn check(error: Option<&str>, o: &Outcome) -> Res<()> {
    let valid = match error {
        None => o.status == 0,
        Some(want) => match want.strip_prefix("InvalidInput:") {
            Some(field) => o.status & 255 == 1 && o.field == field,
            None => o.status & 255 == 2,
        },
    };
    if valid {
        Ok(())
    } else {
        Err(format!(
            "expected {error:?}, got status {} {}",
            o.status, o.field
        ))
    }
}

fn hex(v: &[f64]) -> String {
    if v.is_empty() {
        return "-".to_string();
    }
    let parts: Vec<String> = v.iter().map(|x| format!("{:016x}", x.to_bits())).collect();
    parts.join(",")
}

fn row_line(single: bool, number: usize, label: &str, j: &Job, o: &Outcome) -> String {
    let ty = if single { "f32" } else { "f64" };
    let (a, r) = (hex(&j.args), hex(&o.out));
    format!(
        "R\t{ty}\t{number}\t{label}\t{a}\t{r}\t{}\t{}",
        o.status, o.field
    )
}

fn one_row(cases: &[Case], file: &str, line: &str, label: &str) -> Res<String> {
    let f: Vec<&str> = line.split('\t').collect();
    let j = job(cases, file, &f)?;
    let number = FUNCTION_NAMES
        .iter()
        .position(|n| n.to_bytes() == j.name.as_bytes())
        .ok_or_else(|| format!("no function {}", j.name))?;
    let single = file.ends_with("_f32");
    let o = run(
        single,
        u32::try_from(number).map_err(|e| e.to_string())?,
        &j.args,
    )?;
    check(j.error.as_deref(), &o)?;
    Ok(row_line(single, number, label, &j, &o))
}

// Only buffer lengths absent from the numbered ABI may be skipped.
// Each entry names the existing Rust regression test for that error.
const SKIPS: &[(&str, &[usize], &str)] = &[
    ("values", &[979], "tests/mixing.rs::replay_f64"),
    ("values", &[1958], "tests/fugacity.rs::replay_f64"),
    ("values", &[2415], "tests/volume.rs::replay_f64"),
    ("values", &[2428, 2429], "tests/volume.rs::replay_f64"),
    ("values", &[2725], "tests/rachford_rice.rs::replay_f64"),
    ("values", &[2870], "tests/rachford_rice.rs::replay_f64"),
    ("values_f32", &[978], "tests/mixing.rs::replay_f32"),
    ("values_f32", &[1957], "tests/fugacity.rs::replay_f32"),
    (
        "values_f32",
        &[2414, 2427, 2428],
        "tests/volume.rs::replay_f32",
    ),
    (
        "values_f32",
        &[2724, 2869],
        "tests/rachford_rice.rs::replay_f32",
    ),
    (
        "mix_saturation",
        &[31, 32],
        "tests/mix_saturation.rs::replay_f64",
    ),
    (
        "mix_saturation_f32",
        &[31, 32],
        "tests/mix_saturation.rs::replay_f32",
    ),
    ("mixing_d2a", &[169], "tests/mixing_d2a.rs::route_o_f64"),
    ("mixing_d2a_f32", &[169], "tests/mixing_d2a.rs::route_o_f32"),
    ("stability", &[49, 77, 78], "tests/stability.rs::references"),
    (
        "stability_f32",
        &[49, 77, 78],
        "tests/stability.rs::references",
    ),
];

fn replay(w: &mut impl std::io::Write) -> Res<usize> {
    let cases = parse_cases()?;
    let mut rows = 0;
    let mut stderr = std::io::stderr();
    for (file, text) in FILES {
        let mut header = false;
        for (i, line) in text.lines().enumerate() {
            if line.starts_with('#') {
                continue;
            }
            if !header {
                header = true;
                continue;
            }
            let label = format!("{file}:{}", i + 1);
            if let Some((_, _, test)) = SKIPS
                .iter()
                .find(|(f, rows, _)| *f == file && rows.contains(&(i + 1)))
            {
                writeln!(stderr, "skipped {label}: buffer length covered by {test}")
                    .map_err(|e| e.to_string())?;
                continue;
            }
            let out = one_row(&cases, file, line, &label).map_err(|e| format!("{label}: {e}"))?;
            writeln!(w, "{out}").map_err(|e| e.to_string())?;
            rows += 1;
        }
    }
    Ok(rows)
}

// MATLAB also binds two C helpers absent from the numbered WebAssembly ABI.
fn matlab_extra<T: ricemath_cubic_eos::Float>(w: &mut impl std::io::Write) -> Res<()> {
    use ricemath_cubic_eos::{Component, Family, MIX_WORK, Mixture, mixture_params};
    let cases = parse_cases()?;
    let c = cases.first().ok_or("no fixture case")?;
    let comps: Vec<_> = c
        .comps
        .chunks_exact(3)
        .map(|v| Component {
            tc: T::from_f64(at(v, 0).unwrap_or_default()),
            pc: T::from_f64(at(v, 1).unwrap_or_default()),
            omega: T::from_f64(at(v, 2).unwrap_or_default()),
        })
        .collect();
    let kij: Vec<_> = c.kij.iter().copied().map(T::from_f64).collect();
    let x: Vec<_> = c.x.iter().copied().map(T::from_f64).collect();
    let mix = Mixture::new(Family::Pr, &comps, &kij).map_err(|e| e.to_string())?;
    let first = comps.first().ok_or("no fixture component")?;
    let (t, p) = (first.tc, first.pc);
    let mut work = vec![T::ZERO; MIX_WORK * comps.len()];
    let params = mixture_params(&mix, &x, t, &mut work).map_err(|e| e.to_string())?;
    let reduced = params.reduced(t, p);
    let single = T::MANTISSA_DIGITS == 24;
    for (id, args, out) in [
        (37, mixture(2.0, c, 0, whole(c))?, Vec::new()),
        (
            38,
            vec![
                params.a.to_f64(),
                params.b.to_f64(),
                params.da_dt.to_f64(),
                t.to_f64(),
                p.to_f64(),
            ],
            vec![reduced.a.to_f64(), reduced.b.to_f64()],
        ),
    ] {
        let j = Job {
            name: String::new(),
            args,
            error: None,
        };
        let o = Outcome {
            status: 0,
            out,
            field: "-".to_string(),
        };
        writeln!(w, "{}", row_line(single, id, "cases:helpers", &j, &o))
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn main() -> ExitCode {
    let mut buf = std::io::BufWriter::new(std::io::stdout().lock());
    let rows = if std::env::args().any(|a| a == "--matlab-extra") {
        matlab_extra::<f64>(&mut buf)
            .and_then(|()| matlab_extra::<f32>(&mut buf))
            .map(|()| 4)
    } else {
        replay(&mut buf)
    };
    let result = rows.and_then(|rows| {
        writeln!(buf, "END {rows}")
            .and_then(|()| buf.flush())
            .map_err(|e| e.to_string())
    });
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            // The standard error write cannot be handled any further.
            let _ = writeln!(std::io::stderr(), "fixture_results: {e}");
            ExitCode::FAILURE
        }
    }
}
