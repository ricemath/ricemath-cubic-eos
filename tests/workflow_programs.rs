//! The release workflows must run to their end: each program a job calls is installed in that job
//! (or is part of the machine image), and each `LIB_` name that a step uses is defined.
//! The unpacked crate file has no `.github/`; then the checks print a message and pass.

use std::fs;
use std::path::PathBuf;

/// Workflow files as (name, text); `None` when the folder `.github/workflows` is not there.
fn workflows() -> Option<Vec<(String, String)>> {
    let dir: PathBuf = [env!("CARGO_MANIFEST_DIR"), ".github", "workflows"]
        .iter()
        .collect();
    if !dir.is_dir() {
        eprintln!("no .github/workflows here (unpacked crate); workflow checks skipped");
        return None;
    }
    let mut out = Vec::new();
    for entry in fs::read_dir(&dir).expect("read .github/workflows") {
        let path = entry.expect("entry").path();
        if path.extension().is_some_and(|e| e == "yml") {
            let name = path
                .file_name()
                .expect("name")
                .to_string_lossy()
                .into_owned();
            out.push((name, fs::read_to_string(&path).expect("read workflow")));
        }
    }
    out.sort();
    assert!(
        !out.is_empty(),
        "the folder .github/workflows has no .yml file"
    );
    Some(out)
}

/// Split the text into (job name, job lines).
fn jobs(text: &str) -> Vec<(String, Vec<&str>)> {
    let mut out: Vec<(String, Vec<&str>)> = Vec::new();
    let mut in_jobs = false;
    for line in text.lines() {
        if line.starts_with("jobs:") {
            in_jobs = true;
        } else if in_jobs && !line.starts_with(' ') && !line.is_empty() && !line.starts_with('#') {
            in_jobs = false;
        } else if in_jobs {
            let t = line.trim_end();
            let is_head = t.len() > 3
                && t.starts_with("  ")
                && !t.starts_with("   ")
                && t.ends_with(':')
                && !t.trim_start().starts_with('#');
            if is_head {
                out.push((t.trim().trim_end_matches(':').to_string(), Vec::new()));
                continue;
            }
        }
        if in_jobs {
            if let Some(last) = out.last_mut() {
                last.1.push(line);
            }
        }
    }
    out
}

fn is_comment(line: &str) -> bool {
    line.trim_start().starts_with('#')
}

fn calls(line: &str, program: &str) -> bool {
    let t = line.trim_start();
    !is_comment(line)
        && !t.starts_with("- name:")
        && !line.contains("pip install")
        && line.split_whitespace().any(|t| t == program)
}

fn first_call(lines: &[&str], program: &str) -> Option<usize> {
    lines.iter().position(|l| calls(l, program))
}

/// Every `LIB_` name used and not defined, as `name`.
fn undefined_lib_names(text: &str) -> Vec<String> {
    let mut used: Vec<String> = Vec::new();
    let mut defined: Vec<String> = Vec::new();
    for line in text.lines().filter(|l| !is_comment(l)) {
        let t = line.trim_start();
        if let Some(rest) = t.strip_prefix("LIB_") {
            if let Some((name, _)) = rest.split_once(':') {
                defined.push(format!("LIB_{name}"));
                continue;
            }
        }
        let b = line.as_bytes();
        let mut i = 0;
        while let Some(p) = line[i..].find("LIB_") {
            let s = i + p;
            let mut e = s + 4;
            while e < b.len()
                && (b[e].is_ascii_uppercase() || b[e].is_ascii_digit() || b[e] == b'_')
            {
                e += 1;
            }
            used.push(line[s..e].to_string());
            i = e;
        }
    }
    used.sort();
    used.dedup();
    used.retain(|n| !defined.contains(n));
    used
}

/// Faults of one job, each as a message.
fn job_faults(name: &str, lines: &[&str]) -> Vec<String> {
    let mut faults = Vec::new();
    if let Some(at) = first_call(lines, "cpanm") {
        let before = &lines[..at];
        let apt = before
            .iter()
            .any(|l| l.contains("apt-get install") && l.contains("cpanminus"));
        let lib = before.iter().any(|l| {
            l.contains("PERL5LIB=") && l.contains("perl5/lib/perl5") && l.contains("GITHUB_ENV")
        });
        if !apt {
            faults.push(format!(
                "job {name}: cpanm is called and no earlier step installs cpanminus"
            ));
        }
        if !lib {
            faults.push(format!(
                "job {name}: cpanm is called and no earlier step sets PERL5LIB in GITHUB_ENV"
            ));
        }
    }
    if let Some(at) = first_call(lines, "pytest").or_else(|| {
        lines
            .iter()
            .position(|l| !is_comment(l) && l.contains("-m pytest") && !l.contains("pip install"))
    }) {
        let ok = lines[..at].iter().any(|l| {
            !is_comment(l)
                && l.contains("pip install")
                && l.split_whitespace().any(|t| t == "pytest")
        });
        if !ok {
            faults.push(format!(
                "job {name}: pytest is called and no earlier step installs it"
            ));
        }
    }
    let java = ["javac", "java", "mvn"]
        .iter()
        .filter_map(|p| first_call(lines, p))
        .min();
    if let Some(at) = java {
        let ok = lines[..at]
            .iter()
            .any(|l| !is_comment(l) && l.contains("actions/setup-java@"));
        if !ok {
            faults.push(format!(
                "job {name}: javac, java or mvn is used and no earlier step is setup-java"
            ));
        }
    }
    faults
}

fn all_faults(file: &str, text: &str) -> Vec<String> {
    let mut faults: Vec<String> = undefined_lib_names(text)
        .into_iter()
        .map(|n| format!("{file}: {n} is used and not defined"))
        .collect();
    for (name, lines) in jobs(text) {
        faults.extend(
            job_faults(&name, &lines)
                .into_iter()
                .map(|f| format!("{file}: {f}")),
        );
    }
    faults
}

#[test]
fn every_workflow_installs_what_it_calls() {
    let Some(files) = workflows() else { return };
    let faults: Vec<String> = files.iter().flat_map(|(n, t)| all_faults(n, t)).collect();
    assert!(faults.is_empty(), "workflow faults:\n{}", faults.join("\n"));
}

#[test]
fn an_undefined_lib_name_fails_and_names_it() {
    let text =
        "env:\n  LIB_A: x\njobs:\n  one:\n    steps:\n      - run: echo \"$LIB_A $LIB_MISSING\"\n";
    assert_eq!(undefined_lib_names(text), vec!["LIB_MISSING".to_string()]);
    assert!(all_faults("f.yml", text)[0].contains("LIB_MISSING"));
}

#[test]
fn cpanm_without_install_or_perl5lib_fails() {
    let bad = "jobs:\n  t:\n    steps:\n      - run: cpanm --notest X\n";
    assert_eq!(all_faults("f.yml", bad).len(), 2);
    let good = "jobs:\n  t:\n    steps:\n      - run: |\n          sudo apt-get update && sudo apt-get install -y cpanminus\n          echo \"PERL5LIB=$HOME/perl5/lib/perl5\" >> \"$GITHUB_ENV\"\n      - run: cpanm --notest X\n";
    assert_eq!(all_faults("f.yml", good), Vec::<String>::new());
}

#[test]
fn pytest_and_java_need_an_earlier_install_step() {
    let bad =
        "jobs:\n  t:\n    steps:\n      - run: python -m pytest -q\n      - run: mvn package\n";
    assert_eq!(all_faults("f.yml", bad).len(), 2);
    let good = "jobs:\n  t:\n    steps:\n      - uses: actions/setup-java@abc # v5\n      - run: python -m pip install pytest\n      - run: python -m pytest -q\n      - run: mvn package\n";
    assert_eq!(all_faults("f.yml", good), Vec::<String>::new());
}
