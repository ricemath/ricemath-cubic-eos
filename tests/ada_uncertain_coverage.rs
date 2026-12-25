//! The Ada coverage checker `tools/check_ada_uncertain.py`, run on small fixture trees.

mod tool_present;

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

const HEADER: &str = "int32_t rm_cubiceos_foo_u(int32_t a, rm_measured x, rm_measured_out *out);\n\
int32_t rm_cubiceos_foo_f32_u(int32_t a, rm_measured_f32 x, rm_measured_out_f32 *out);\n\
int32_t rm_cubiceos_bar_propagate(const double *v, double *o);\n\
int32_t rm_cubiceos_bar_propagate_f32(const float *v, float *o);\n\
int32_t rm_cubiceos_plain(int32_t a);\n";

fn tree(name: &str, ada_spec: &str) -> (PathBuf, PathBuf) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join("ada_cov_fixture")
        .join(name);
    let inc = root.join("include");
    let src = root.join("ada").join("src");
    fs::create_dir_all(&inc).expect("mkdir include");
    fs::create_dir_all(&src).expect("mkdir src");
    fs::write(inc.join("h.h"), HEADER).expect("write header");
    fs::write(src.join("pkg-uncertain_x.ads"), ada_spec).expect("write spec");
    (inc, root.join("ada"))
}

fn check(inc: &Path, ada: &Path) -> (bool, String) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = Command::new("python3")
        .args(["-I", "tools/check_ada_uncertain.py"])
        .arg(inc)
        .arg(ada)
        .current_dir(root)
        .output()
        .expect("run python3");
    (
        out.status.success(),
        String::from_utf8(out.stdout).expect("utf8"),
    )
}

#[test]
fn given_a_complete_tree_when_checked_then_exit_zero() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let (inc, ada) = tree(
        "complete",
        "function Foo (X : Real) return R;\nfunction Bar (X : Real) return R;\n",
    );
    let (ok, out) = check(&inc, &ada);
    assert!(ok && out.is_empty(), "{out}");
}

#[test]
fn given_a_removed_form_when_checked_then_nonzero_and_name_printed() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let (inc, ada) = tree("removed", "function Foo (X : Real) return R;\n");
    let (ok, out) = check(&inc, &ada);
    assert!(!ok);
    assert_eq!(out.trim(), "bar");
}

#[test]
fn given_two_missing_forms_when_checked_then_names_are_in_order() {
    if !tool_present::tool_present("python3", "--version") {
        return;
    }
    let (inc, ada) = tree("both", "-- nothing\n");
    let (ok, out) = check(&inc, &ada);
    assert!(!ok);
    assert_eq!(out.lines().collect::<Vec<_>>(), ["bar", "foo"]);
}
