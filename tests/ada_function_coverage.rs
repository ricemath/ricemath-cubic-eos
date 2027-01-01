//! Every plain C function of the header has an Ada subprogram, or a named reason below.

use std::fs;
use std::path::Path;

/// Functions the Ada port does not offer in the C form, each with the reason.
const EXCEPTIONS: [(&str, &str); 9] = [
    ("mix_params", "Ada name is Mixing.Mixture_Params"),
    ("reduced_values", "Ada name is Mixing.Reduced"),
    ("roots", "Ada name is Roots.Z_Roots"),
    ("mixture_check", "Ada checks in Mixing.New_Mixture"),
    (
        "phase_envelope_size",
        "Ada sizes Point_Array and Incipient from its own types; Envelope.Work_Size gives the work size",
    ),
    (
        "m_factor_batch",
        "Ada loops over Eos.M_Factor; no batch call",
    ),
    ("alpha_batch", "Ada loops over Eos.Alpha; no batch call"),
    (
        "ln_phi_shift_batch",
        "Ada loops over Residual; no batch call",
    ),
    (
        "force_scalar_kernel",
        "a C switch for SIMD kernels; Ada has one scalar kernel",
    ),
];

const OPEN: [&str; 0] = [];

fn camel(name: &str) -> String {
    name.split('_')
        .map(|w| {
            let mut c = w.chars();
            c.next()
                .map(|f| f.to_ascii_uppercase().to_string() + c.as_str())
                .unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join("_")
}

/// Plain (not f32, not uncertain) C names that no Ada spec declares.
fn missing(header: &str, specs: &str) -> Vec<String> {
    let specs = specs.to_ascii_lowercase();
    let mut out = Vec::new();
    for word in header.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_')) {
        let Some(name) = word.strip_prefix("rm_cubiceos_") else {
            continue;
        };
        // The forms of this language come with its own task; exempt known plain names only.
        let number_form = ["_ratio", "_i64"].iter().any(|suffix| {
            name.strip_suffix(suffix)
                .is_some_and(|base| header.contains(&format!("rm_cubiceos_{base}(")))
        });
        let skip = number_form
            || name.ends_with("_f32")
            || name.ends_with("_u")
            || name.ends_with("_propagate")
            || name.contains("_f32_")
            || name.starts_with("mixture_f32")
            || name.starts_with("component")
            || name.starts_with("error_")
            || name == "version"
            || name == "flash"
            || name == "mixture";
        if skip || out.contains(&name.to_string()) {
            continue;
        }
        let ada = camel(name).to_ascii_lowercase();
        let found = ["function ", "procedure "]
            .iter()
            .any(|k| specs.contains(&format!("{k}{ada}")) || specs.contains(&format!("{k}{ada} ")));
        if !found {
            out.push(name.to_string());
        }
    }
    out
}

fn read_specs(dir: &Path) -> String {
    let mut text = String::new();
    for entry in fs::read_dir(dir).expect("read ada/src") {
        let path = entry.expect("entry").path();
        if path.extension().is_some_and(|e| e == "ads") {
            text.push_str(&fs::read_to_string(path).expect("read spec"));
        }
    }
    text
}

fn unexplained(list: Vec<String>) -> Vec<String> {
    list.into_iter()
        .filter(|n| !EXCEPTIONS.iter().any(|(e, _)| e == n) && !OPEN.contains(&n.as_str()))
        .collect()
}

#[test]
fn every_c_function_is_in_ada() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("ada/src").is_dir() {
        println!(
            "Ada source tree absent from the packaged crate; coverage checked in the repository"
        );
        return;
    }
    let header = fs::read_to_string(root.join("capi/include/ricemath_cubiceos.h")).expect("header");
    let specs = read_specs(&root.join("ada/src"));
    let gone = unexplained(missing(&header, &specs));
    assert!(gone.is_empty(), "C functions with no Ada form: {gone:?}");
    // An OPEN name that Ada now has must leave the list.
    let still = missing(&header, &specs);
    let done: Vec<_> = OPEN
        .iter()
        .filter(|n| !still.iter().any(|s| s == *n))
        .collect();
    assert!(done.is_empty(), "remove from OPEN: {done:?}");
}

#[test]
fn a_folder_without_a_function_fails_and_names_it() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("ada/src").is_dir() {
        println!(
            "Ada source tree absent from the packaged crate; coverage checked in the repository"
        );
        return;
    }
    let header = fs::read_to_string(root.join("capi/include/ricemath_cubiceos.h")).expect("header");
    let specs = read_specs(&root.join("ada/src"));
    let cut = specs.replace("function Wilson_Flash", "function Wilson_Flesh");
    let gone = unexplained(missing(&header, &cut));
    assert_eq!(gone, vec!["wilson_flash".to_string()]);
}
