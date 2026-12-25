//! Says if this processor has an x86-64 level: `cpu <level>` exits 0 when it has it, 1 when it
//! has not, 2 for an unknown level. A level `baseline` is always present.

#[cfg(target_arch = "x86_64")]
fn has(level: &str) -> Option<bool> {
    let v3 = is_x86_feature_detected!("avx")
        && is_x86_feature_detected!("avx2")
        && is_x86_feature_detected!("bmi1")
        && is_x86_feature_detected!("bmi2")
        && is_x86_feature_detected!("f16c")
        && is_x86_feature_detected!("fma")
        && is_x86_feature_detected!("lzcnt")
        && is_x86_feature_detected!("movbe");
    match level {
        "baseline" => Some(true),
        "x86-64-v3" => Some(v3),
        "x86-64-v4" => Some(
            v3 && is_x86_feature_detected!("avx512f")
                && is_x86_feature_detected!("avx512bw")
                && is_x86_feature_detected!("avx512cd")
                && is_x86_feature_detected!("avx512dq")
                && is_x86_feature_detected!("avx512vl"),
        ),
        _ => None,
    }
}

#[cfg(not(target_arch = "x86_64"))]
fn has(level: &str) -> Option<bool> {
    (level == "baseline").then_some(true)
}

fn main() {
    let level = std::env::args().nth(1).unwrap_or_default();
    match has(&level) {
        Some(true) => println!("{level}: yes"),
        Some(false) => {
            println!("{level}: no");
            std::process::exit(1);
        }
        None => {
            eprintln!("unknown level {level}");
            std::process::exit(2);
        }
    }
}
