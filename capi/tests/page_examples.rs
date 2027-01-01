//! Given docs/c-api.md, when each C example block is compiled and run, then its output is the text block after it.
#![cfg(test)]

mod tool_present;

use std::fs;
use std::path::PathBuf;
use std::process::Command;

const PAGE: &str = include_str!("../../docs/c-api.md");
const SETUP_MARKER: &str = "<!-- shared setup of the examples -->\n```c\n";

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn target_dir() -> PathBuf {
    std::env::var_os("CARGO_TARGET_DIR").map_or_else(|| root().join("target"), PathBuf::from)
}

/// Returns the pairs of a C block and the text block that follows it.
fn pairs(text: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find("```c\n") {
        let after = &rest[start + 5..];
        let Some(end) = after.find("\n```\n") else {
            break;
        };
        let code = &after[..end];
        let tail = &after[end + 5..];
        if let Some(block) = tail.strip_prefix("\n```text\n") {
            let stop = block.find("\n```").expect("text block is closed");
            found.push((code.to_string(), block[..stop].to_string()));
        }
        rest = tail;
    }
    found
}

fn setup() -> String {
    let at = PAGE.find(SETUP_MARKER).expect("shared setup marker") + SETUP_MARKER.len();
    let end = PAGE[at..].find("\n```").expect("setup block is closed");
    PAGE[at..at + end].to_string()
}

fn indent(text: &str, by: &str) -> String {
    text.lines()
        .map(|line| {
            if line.is_empty() {
                String::new()
            } else {
                format!("{by}{line}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn program(code: &str, setup: &str) -> String {
    if code.starts_with("#include") {
        return format!("{code}\n");
    }
    format!(
        "#include \"ricemath_cubiceos.h\"\n#include <stdio.h>\n\nint main(void)\n{{\n{}\n    {{\n{}\n    }}\n    return 0;\n}}\n",
        indent(setup, "    "),
        indent(code, "        ")
    )
}

#[test]
fn every_example_prints_the_block_after_it() {
    // Given the C examples of docs/c-api.md, when each is built on the static library and run, then its output is the page text.
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let build = Command::new(cargo)
        .args([
            "build",
            "--offline",
            "--locked",
            "-p",
            "ricemath-cubic-eos-capi",
        ])
        .current_dir(root())
        .status()
        .expect("cargo runs");
    assert!(build.success(), "the C library builds");
    let library = target_dir().join("debug/libricemath_cubic_eos_capi.a");
    assert!(library.is_file(), "static library at {}", library.display());
    let work = target_dir().join("page-examples");
    fs::create_dir_all(&work).expect("work folder");
    let setup = setup();
    let found = pairs(PAGE);
    assert!(
        found.len() >= 40,
        "the page has an example for each function: {}",
        found.len()
    );
    if !tool_present::tool_present("cc", "--version") {
        return;
    }
    for (index, (code, expected)) in found.iter().enumerate() {
        let source = work.join(format!("example{index}.c"));
        let exe = work.join(format!("example{index}"));
        fs::write(&source, program(code, &setup)).expect("write source");
        let compile = Command::new("cc")
            .args([
                "-std=c99",
                "-Wall",
                "-Wno-unused-variable",
                "-pedantic",
                "-I",
            ])
            .arg(root().join("capi/include"))
            .arg(&source)
            .arg(&library)
            .args(["-ldl", "-lpthread", "-lm", "-o"])
            .arg(&exe)
            .output()
            .expect("cc runs");
        assert!(
            compile.status.success(),
            "example {index} builds:\n{code}\n{}",
            String::from_utf8_lossy(&compile.stderr)
        );
        let run = Command::new(&exe).output().expect("example runs");
        assert!(run.status.success(), "example {index} runs:\n{code}");
        let printed = String::from_utf8_lossy(&run.stdout);
        assert_eq!(
            printed.trim_end(),
            expected.trim_end(),
            "example {index}:\n{code}"
        );
    }
}

#[test]
fn every_function_of_the_header_has_a_section() {
    // Given the header, when its function names are listed, then the page has a section for each one.
    let header = include_str!("../include/ricemath_cubiceos.h");
    for line in header.lines().filter(|line| {
        line.starts_with("int32_t rm_cubiceos_") || line.starts_with("const char *rm_cubiceos_")
    }) {
        let name = line
            .split("rm_cubiceos_")
            .nth(1)
            .and_then(|rest| rest.split('(').next())
            .expect("name");
        // Number forms share the plain section and the Number types section.
        let number_form = ["_ratio", "_i64"].iter().any(|suffix| {
            name.strip_suffix(suffix)
                .is_some_and(|base| header.contains(&format!("rm_cubiceos_{base}(")))
        });
        if name.ends_with("_f32") || number_form {
            continue;
        }
        assert!(
            PAGE.contains(&format!("### `{name}`")),
            "section for {name}"
        );
    }
}
