//! Gate test: the real C header and the real `ada/` tree. Every function with an uncertainty form
//! in the header has a same-name Ada form, or is in `EXCEPTIONS` with a real reason.

mod tool_present;

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Functions that cannot have an Ada uncertainty form: (name, reason). "Not written yet" is no reason.
const EXCEPTIONS: &[(&str, &str)] = &[
    (
        "ln_phi_alpha",
        "the plain function is not in Ada, so a same-name overload has nothing to overload",
    ),
    (
        "pressure_alpha",
        "the plain function is not in Ada, so a same-name overload has nothing to overload",
    ),
    (
        "saturation_pressure",
        "the plain function is not in Ada, so a same-name overload has nothing to overload",
    ),
    (
        "saturation_temperature",
        "the plain function is not in Ada, so a same-name overload has nothing to overload",
    ),
    (
        "saturation_z",
        "the plain function is not in Ada, so a same-name overload has nothing to overload",
    ),
    (
        "z_alpha",
        "the plain function is not in Ada, so a same-name overload has nothing to overload",
    ),
];

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
}

fn run(args: &[&Path]) -> (bool, String) {
    let out = Command::new("python3")
        .args(["-I", "tools/check_ada_uncertain.py"])
        .args(args)
        .current_dir(root())
        .output()
        .expect("run python3");
    (
        out.status.success(),
        String::from_utf8(out.stdout).expect("utf8"),
    )
}

fn names(inc: &Path, ada: &Path) -> (BTreeSet<String>, BTreeSet<String>) {
    let out = Command::new("python3")
        .args(["-I", "tools/check_ada_uncertain.py", "--list"])
        .arg(inc)
        .arg(ada)
        .current_dir(root())
        .output()
        .expect("run python3");
    let text = String::from_utf8(out.stdout).expect("utf8");
    let (mut h, mut a) = (BTreeSet::new(), BTreeSet::new());
    for line in text.lines() {
        match line.split_once(' ') {
            Some(("H", n)) => h.insert(n.to_string()),
            Some(("A", n)) => a.insert(n.to_string()),
            _ => false,
        };
    }
    (h, a)
}

/// Names of invalid entries: empty reason, "Not written yet", not in the header, or already in Ada.
fn invalid(
    list: &[(&str, &str)],
    header: &BTreeSet<String>,
    ada: &BTreeSet<String>,
) -> Vec<String> {
    let mut bad = Vec::new();
    for (name, reason) in list {
        let r = reason.trim().trim_end_matches('.').to_lowercase();
        if r.is_empty() || r == "not written yet" || !header.contains(*name) || ada.contains(*name)
        {
            bad.push((*name).to_string());
        }
    }
    bad
}

fn copy_dir(from: &Path, to: &Path) {
    fs::create_dir_all(to).expect("mkdir");
    for e in fs::read_dir(from).expect("read_dir") {
        let e = e.expect("entry");
        let dst = to.join(e.file_name());
        if e.file_type().expect("type").is_dir() {
            copy_dir(&e.path(), &dst);
        } else {
            fs::copy(e.path(), dst).expect("copy");
        }
    }
}

#[test]
fn real_tree_is_complete() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let inc = root().join("capi/include");
    let ada = root().join("ada");
    let (_, missing) = run(&[&inc, &ada]);
    let (h, a) = names(&inc, &ada);
    let listed: BTreeSet<&str> = EXCEPTIONS.iter().map(|e| e.0).collect();
    let bad: Vec<&str> = missing.lines().filter(|n| !listed.contains(n)).collect();
    assert!(bad.is_empty(), "Ada uncertainty forms missing: {bad:?}");
    assert!(!h.is_empty() && !a.is_empty(), "header or Ada names empty");
}

#[test]
fn removed_form_in_a_copy_fails_and_names_it() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let inc = root().join("capi/include");
    let (_, a) = names(&inc, &root().join("ada"));
    let victim = a.iter().next().expect("one Ada form").clone();
    let tmp: PathBuf = std::env::temp_dir().join(format!("ada_gate_copy_{}", std::process::id()));
    copy_dir(&root().join("ada"), &tmp);
    for f in fs::read_dir(tmp.join("src")).expect("src") {
        let p = f.expect("entry").path();
        if p.extension().is_some_and(|x| x == "ads") && p.to_string_lossy().contains("uncertain") {
            let text = fs::read_to_string(&p).expect("read");
            let cut: Vec<String> = text
                .lines()
                .map(|l| {
                    let t = l.trim_start().to_lowercase();
                    if t.starts_with("function ") && t[9..].starts_with(&victim) {
                        l.replacen("unction", "unction_removed", 1)
                    } else {
                        l.to_string()
                    }
                })
                .collect();
            fs::write(&p, cut.join("\n")).expect("write");
        }
    }
    let (ok, out) = run(&[&inc, &tmp]);
    let _ = fs::remove_dir_all(&tmp);
    assert!(!ok, "check passed on a copy with {victim} removed");
    assert!(
        out.lines().any(|l| l == victim),
        "{victim} not named in {out:?}"
    );
}

#[test]
fn invalid_exception_entries_fail_and_are_named() {
    let h: BTreeSet<String> = ["foo", "bar"].iter().map(ToString::to_string).collect();
    let a: BTreeSet<String> = ["bar"].iter().map(ToString::to_string).collect();
    assert_eq!(invalid(&[("foo", "")], &h, &a), ["foo"]);
    assert_eq!(invalid(&[("foo", "Not written yet")], &h, &a), ["foo"]);
    assert_eq!(invalid(&[("zzz", "has a reason")], &h, &a), ["zzz"]);
    assert_eq!(invalid(&[("bar", "has a reason")], &h, &a), ["bar"]);
    assert_eq!(
        invalid(&[("foo", "takes no Measured input")], &h, &a),
        Vec::<String>::new()
    );
}

#[test]
fn real_exception_list_is_valid() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let (h, a) = names(&root().join("capi/include"), &root().join("ada"));
    assert_eq!(invalid(EXCEPTIONS, &h, &a), Vec::<String>::new());
}

#[test]
fn user_page_names_the_existing_forms_and_both_examples() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let page = fs::read_to_string(root().join("docs/ada.md")).expect("docs/ada.md");
    let (_, a) = names(&root().join("capi/include"), &root().join("ada"));
    for n in &a {
        let pascal: Vec<String> = n
            .split('_')
            .map(|w| w[..1].to_uppercase() + &w[1..])
            .collect();
        assert!(page.contains(&pascal.join("_")), "docs/ada.md lacks {n}");
    }
    assert!(page.contains("Plain : constant Float_64.Scalar_Result"));
    assert!(page.contains("Meas  : constant Result"));
}
