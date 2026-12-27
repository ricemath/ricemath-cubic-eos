//! Each wheel step of `.github/workflows/wheels.yml` stages the licence files first and checks
//! its wheels before the upload. Reads the workflow file, so this test is excluded from the package.

use std::path::Path;

const STAGE: &str = "tools/python/stage_licences.sh";
const CHECK: &str = "tools/python/check_wheel_licences.py";
const BUILD: &str = "pip wheel";
const UPLOAD: &str = "upload-artifact";

fn workflow_text() -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(".github/workflows/wheels.yml");
    std::fs::read_to_string(path).expect("read .github/workflows/wheels.yml")
}

/// The text of the job `wheels`: from its header to the header of the next job.
fn wheels_job(text: &str) -> &str {
    let start = text
        .find("\n  wheels:\n")
        .expect("the workflow has a wheels job");
    let rest = &text[start + 1..];
    let end = rest.find("\n  sdist:\n").unwrap_or(rest.len());
    &rest[..end]
}

/// Split a job into its steps: a step starts at a line with six spaces, then `- `.
fn steps(job: &str) -> Vec<Vec<&str>> {
    let mut out: Vec<Vec<&str>> = Vec::new();
    for line in job.lines() {
        if line.starts_with("      - ") || out.is_empty() {
            out.push(Vec::new());
        }
        if let Some(step) = out.last_mut() {
            step.push(line);
        }
    }
    out
}

/// Return one message per build step that does not stage before and check after its build,
/// and one message when the check does not come before the upload.
fn licence_errors(text: &str) -> Vec<String> {
    let job = wheels_job(text);
    let mut errors = Vec::new();
    let mut check_line = None;
    let mut upload_line = None;
    for (index, line) in job.lines().enumerate() {
        if line.contains(CHECK) && check_line.is_none() {
            check_line = Some(index);
        }
        if line.contains(UPLOAD) && upload_line.is_none() {
            upload_line = Some(index);
        }
    }
    match (check_line, upload_line) {
        (Some(check), Some(upload)) if check < upload => {}
        _ => errors.push("the wheels job must check its wheels before the upload".to_owned()),
    }
    for step in steps(job) {
        let Some(build) = step.iter().position(|line| line.contains(BUILD)) else {
            continue;
        };
        let name = step.first().copied().unwrap_or("").trim().to_owned();
        let staged = step.iter().position(|line| line.contains(STAGE));
        if !staged.is_some_and(|stage| stage < build) {
            errors.push(format!(
                "build step `{name}` must call {STAGE} before its build"
            ));
        }
        if !step.iter().skip(build).any(|line| line.contains(CHECK)) {
            errors.push(format!(
                "build step `{name}` must call {CHECK} after its build"
            ));
        }
    }
    errors
}

#[test]
fn every_wheel_build_step_stages_and_checks_its_licences() {
    let errors = licence_errors(&workflow_text());
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn source_package_job_does_not_call_the_stage_script() {
    let text = workflow_text();
    let start = text
        .find("\n  sdist:\n")
        .expect("the workflow has an sdist job");
    assert!(!text[start..].contains(STAGE));
}

#[test]
fn a_build_step_without_the_stage_call_is_refused() {
    let changed = workflow_text().replacen(&format!("bash {STAGE}"), "echo skipped", 1);
    assert_ne!(changed, workflow_text());
    let errors = licence_errors(&changed);
    assert!(
        errors.iter().any(|error| error.contains("must call")),
        "{errors:?}"
    );
}

#[test]
fn a_build_step_without_the_check_call_is_refused() {
    let changed = workflow_text().replacen(&format!("python3 -I {CHECK} wheelhouse"), "true", 1);
    assert_ne!(changed, workflow_text());
    let errors = licence_errors(&changed);
    assert!(!errors.is_empty(), "{errors:?}");
}

#[test]
fn a_check_after_the_upload_is_refused() {
    let text = workflow_text();
    let check_line = text
        .lines()
        .find(|line| line.contains(CHECK))
        .expect("a check call");
    let without = text.replace(&format!("{check_line}\n"), "");
    let marker = "\n  # The artifacts";
    let at = without
        .find(marker)
        .expect("the sdist comment after the wheels job");
    let changed = format!("{}\n{}{}", &without[..at], check_line, &without[at..]);
    let errors = licence_errors(&changed);
    assert!(
        errors
            .iter()
            .any(|error| error.contains("before the upload")),
        "{errors:?}"
    );
}
