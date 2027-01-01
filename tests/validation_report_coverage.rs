//! Every function with a section in `docs/pages/functions.md` is in the validation report or in
//! `NOT_IN_REPORT` with a reason. The report is `docs/validation-report.json`.

use std::collections::BTreeSet;

/// Functions that have a section on the function page and no reference rows. A function with
/// reference rows does not go here. A function that fails its reference rows goes here with
/// the words "open fault" and the numbers (none now).
const NOT_IN_REPORT: [(&str, &str); 66] = [
    (
        "abs",
        "method of the Float number type; checked by property tests, no reference rows",
    ),
    (
        "acos",
        "method of the Float number type; checked by property tests, no reference rows",
    ),
    (
        "alpha_batch",
        "batch wrapper of the function with the same name; no rows of its own",
    ),
    (
        "alpha_derivs_propagate",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "alpha_derivs_u",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "alpha_propagate",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "alpha_u",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "cbrt",
        "method of the Float number type; checked by property tests, no reference rows",
    ),
    (
        "components",
        "helper or accessor; checked by property tests, no reference rows",
    ),
    (
        "cos",
        "method of the Float number type; checked by property tests, no reference rows",
    ),
    (
        "count",
        "helper or accessor; checked by property tests, no reference rows",
    ),
    (
        "deltas",
        "helper or accessor; checked by property tests, no reference rows",
    ),
    (
        "exact",
        "helper or accessor; checked by property tests, no reference rows",
    ),
    (
        "exp",
        "method of the Float number type; checked by property tests, no reference rows",
    ),
    (
        "family",
        "helper or accessor; checked by property tests, no reference rows",
    ),
    (
        "force_scalar_kernel",
        "helper or accessor; checked by property tests, no reference rows",
    ),
    (
        "from_f64",
        "method of the Float number type; checked by property tests, no reference rows",
    ),
    (
        "is_finite",
        "method of the Float number type; checked by property tests, no reference rows",
    ),
    (
        "kij",
        "helper or accessor; checked by property tests, no reference rows",
    ),
    (
        "ln",
        "method of the Float number type; checked by property tests, no reference rows",
    ),
    (
        "ln_1p",
        "method of the Float number type; checked by property tests, no reference rows",
    ),
    (
        "ln_phi_alpha_propagate",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "ln_phi_alpha_u",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "ln_phi_shift_batch",
        "batch wrapper of the function with the same name; no rows of its own",
    ),
    (
        "ln_phi_shift_propagate",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "ln_phi_shift_u",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "pressure_u",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "residual_enthalpy_u",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "residual_entropy_u",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "residual_gibbs_u",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "mixture_d2a_dt2_u",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "wilson_bubble_pressure_u",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "wilson_dew_pressure_u",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "wilson_bubble_temperature_u",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "wilson_dew_temperature_u",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "bubble_pressure_u",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "dew_pressure_u",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "ln_z_minus_b",
        "helper or accessor; checked by property tests, no reference rows",
    ),
    (
        "log_term",
        "helper or accessor; checked by property tests, no reference rows",
    ),
    (
        "m_factor_batch",
        "batch wrapper of the function with the same name; no rows of its own",
    ),
    (
        "m_factor_propagate",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "m_factor_u",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "mul_add",
        "method of the Float number type; checked by property tests, no reference rows",
    ),
    (
        "new",
        "helper or accessor; checked by property tests, no reference rows",
    ),
    (
        "pressure_alpha_propagate",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "pressure_alpha_u",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "pure_a_derivs_propagate",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "pure_a_derivs_u",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "pure_a_propagate",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "pure_a_u",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "pure_b_propagate",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "pure_b_u",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "pure_da_dt_propagate",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "pure_da_dt_u",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "reduced",
        "helper or accessor; checked by property tests, no reference rows",
    ),
    (
        "saturation_pressure_propagate",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "saturation_pressure_u",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "saturation_temperature_propagate",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "saturation_temperature_u",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "saturation_z_propagate",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "saturation_z_u",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "sqrt",
        "method of the Float number type; checked by property tests, no reference rows",
    ),
    (
        "std_dev",
        "helper or accessor; checked by property tests, no reference rows",
    ),
    (
        "to_f64",
        "method of the Float number type; checked by property tests, no reference rows",
    ),
    (
        "value",
        "helper or accessor; checked by property tests, no reference rows",
    ),
    (
        "wilson_k_propagate",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "wilson_k_u",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "wilson_ln_k_propagate",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "wilson_ln_k_u",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "wilson_pressure_propagate",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "wilson_pressure_u",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "z_alpha_propagate",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "z_alpha_u",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "z_phase_propagate",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "z_phase_u",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "z_roots_propagate",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
    (
        "z_roots_u",
        "uncertainty form: its value and gradient rows are checked by the uncertain tests, not by this report",
    ),
];

/// The solver functions with reference rows for `f64` only: `critical_point`,
/// `critical_point_from` and `full_phase_envelope`. Their `f32` error is about 2e-4 of the
/// value, the bound of their reference test is 1e-5, and that test has no `f32` rows.
const F64_ONLY: [&str; 3] = [
    "critical_point",
    "critical_point_from",
    "full_phase_envelope",
];

fn report_names() -> BTreeSet<String> {
    let text = include_str!("../docs/validation-report.json");
    text.lines()
        .filter_map(|l| l.split("\"function\":\"").nth(1))
        .filter_map(|l| l.split('"').next())
        .map(str::to_string)
        .collect()
}

fn section_names() -> BTreeSet<String> {
    include_str!("../docs/pages/functions.md")
        .lines()
        .filter_map(|l| l.strip_prefix("### "))
        .map(|l| l.trim().to_string())
        .collect()
}

/// Given the function page, when each section is looked up, then it is in the report or in the list.
#[test]
fn given_a_documented_function_when_checked_then_it_is_in_the_report_or_listed() {
    let report = report_names();
    let listed: BTreeSet<&str> = NOT_IN_REPORT.iter().map(|e| e.0).collect();
    let missing: Vec<String> = section_names()
        .into_iter()
        .filter(|n| !report.contains(n) && !listed.contains(n.as_str()))
        .collect();
    assert!(
        missing.is_empty(),
        "not in the report and not listed: {missing:?}"
    );
}

/// Given the list, when a name is in the report too, then the test fails.
#[test]
fn given_a_listed_name_when_it_is_in_the_report_then_it_is_an_error() {
    let report = report_names();
    let both: Vec<&str> = NOT_IN_REPORT
        .iter()
        .map(|e| e.0)
        .filter(|n| report.contains(*n))
        .collect();
    assert!(both.is_empty(), "in the report and in the list: {both:?}");
    assert!(NOT_IN_REPORT.iter().all(|e| e.1.len() > 10));
}

/// Given the list, when a name has no section on the page, then it is an error.
#[test]
fn given_a_listed_name_when_it_has_no_section_then_it_is_an_error() {
    let sections = section_names();
    let stale: Vec<&str> = NOT_IN_REPORT
        .iter()
        .map(|e| e.0)
        .filter(|n| !sections.contains(*n))
        .collect();
    assert!(stale.is_empty(), "listed without a section: {stale:?}");
}

/// Given the report, when read, then each function has an f64 line and an f32 line, except the
/// f64-only solvers, and the lines of one function are next to each other.
#[test]
fn given_the_report_when_read_then_each_function_has_its_type_lines() {
    let text = include_str!("../docs/validation-report.json");
    let lines: Vec<&str> = text
        .lines()
        .filter(|l| l.contains("\"function\""))
        .collect();
    let mut f64_only = Vec::new();
    for (i, l) in lines.iter().enumerate() {
        if !l.contains("\"type\":\"f64\"") {
            continue;
        }
        let name = l.split('"').nth(3).unwrap_or("");
        let next = lines.get(i + 1).copied().unwrap_or("");
        if !(next.contains(name) && next.contains("\"type\":\"f32\"")) {
            f64_only.push(name.to_string());
        }
    }
    assert_eq!(f64_only, F64_ONLY);
}

/// Given the README, when it names a number of report functions, then the number is true.
#[test]
fn given_the_readme_when_it_counts_report_functions_then_the_count_is_true() {
    let readme = include_str!("../README.md");
    let first_release = report_names().len() - 36;
    assert_eq!(first_release, 23);
    assert!(readme.contains("For the 23 core functions of the first release"));
    assert!(!readme.contains("lists 23 functions"));
}
