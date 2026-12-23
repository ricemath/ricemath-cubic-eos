//! Source signature inventory and observed plain-call bits (not a numerical oracle).
use core::fmt::Write as _;
use ricemath_cubic_eos::alpha::{self as forms, AlphaForm};
use ricemath_cubic_eos::fugacity::{saturation_pressure, saturation_temperature, saturation_z};
use ricemath_cubic_eos::mixing_ge::GeParams;
use ricemath_cubic_eos::{
    Component, Family, Float, MixParams, Phase, Reduced, alpha, m_factor, omega_a, omega_b, pure_a,
    pure_b, pure_da_dt, wilson_k, wilson_ln_k, wilson_pressure, z_phase, z_roots,
};
use std::collections::BTreeMap;
use std::fs;
use std::io;
use std::path::Path;

type Pins = BTreeMap<String, String>;

fn compact(text: &str) -> String {
    text.chars().filter(|c| !c.is_whitespace()).collect()
}

// Source lines are inspected outside comments; impl names disambiguate duplicate method names.
pub(crate) fn rust_signatures(module: &str, source: &str) -> Pins {
    let mut pins = Pins::new();
    let mut owner = String::new();
    let mut lines = source.lines().peekable();
    while let Some(line) = lines.next() {
        let line = line.trim();
        if line.starts_with("#[cfg(test)]") || line.starts_with("macro_rules!") {
            break;
        }
        if line.starts_with("impl") && line.ends_with('{') {
            let target = line
                .split_once("> ")
                .map_or(line.trim_start_matches("impl "), |(_, target)| target);
            target
                .split('<')
                .next()
                .unwrap_or("")
                .trim_end_matches('{')
                .trim()
                .clone_into(&mut owner);
        }
        let prefix = if module == "float" { "fn " } else { "pub fn " };
        let Some(rest) = line
            .strip_prefix(prefix)
            .or_else(|| line.strip_prefix("pub const fn "))
        else {
            continue;
        };
        let name: String = rest
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect();
        let mut signature = line.to_owned();
        while !signature.contains('{') && !signature.ends_with(';') {
            let Some(next) = lines.next() else { break };
            signature.push_str(next.trim());
        }
        let signature = signature
            .split('{')
            .next()
            .unwrap_or("")
            .trim_end_matches(';');
        let namespace = if module == "float" {
            "Float::".to_owned()
        } else if line.starts_with("pub")
            && source
                .lines()
                .any(|l| l.trim() == line && l.starts_with("    "))
        {
            format!("{owner}::")
        } else {
            String::new()
        };
        pins.insert(
            format!("rust::{module}::{namespace}{name}"),
            compact(signature),
        );
    }
    pins
}

pub(crate) fn signatures() -> io::Result<Pins> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let lib = fs::read_to_string(root.join("src/lib.rs"))?;
    let mut pins = Pins::new();
    for line in lib.lines().filter(|line| line.starts_with("pub mod ")) {
        let module = line.trim_start_matches("pub mod ").trim_end_matches(';');
        let source = fs::read_to_string(root.join(format!("src/{module}.rs")))?;
        pins.extend(rust_signatures(module, &source));
    }
    pins.extend(rust_signatures(
        "float",
        &fs::read_to_string(root.join("src/float.rs"))?,
    ));
    pins.extend(rust_signatures(
        "batch",
        &fs::read_to_string(root.join("src/batch/kernel.rs"))?,
    ));
    // Pin public module visibility and re-exports as well as the declaration signatures.
    for (module, source) in [
        ("lib", lib),
        ("batch", fs::read_to_string(root.join("src/batch.rs"))?),
    ] {
        let mut pending = String::new();
        for line in source.lines() {
            if line.starts_with("pub use ") || line.starts_with("pub mod ") || !pending.is_empty() {
                pending.push_str(line.trim());
                if pending.ends_with(';') {
                    let value = compact(&pending);
                    pins.insert(format!("export::{module}::{value}"), value);
                    pending.clear();
                }
            }
        }
    }
    let header = fs::read_to_string(root.join("capi/include/ricemath_cubiceos.h"))?;
    for line in header
        .lines()
        .filter(|line| line.contains("rm_cubiceos_") && line.contains('(') && line.ends_with(';'))
    {
        let declaration = line.split('(').next().unwrap_or("");
        let name = declaration
            .split_whitespace()
            .last()
            .unwrap_or("")
            .trim_start_matches('*');
        pins.insert(format!("c::{name}"), compact(line));
    }
    Ok(pins)
}

fn bits<T: Float>(value: T) -> String {
    if T::MANTISSA_DIGITS == 24 {
        format!("{:08x}", <f32 as Float>::from_f64(value.to_f64()).to_bits())
    } else {
        format!("{:016x}", value.to_f64().to_bits())
    }
}

fn record<T: Float>(pins: &mut Pins, name: &str, point: usize, values: &[T]) {
    let precision = if T::MANTISSA_DIGITS == 24 {
        "f32"
    } else {
        "f64"
    };
    let value = values
        .iter()
        .map(|x| bits(*x))
        .collect::<Vec<_>>()
        .join(",");
    let samples = pins
        .entry(format!("bits::{name}::{precision}"))
        .or_default();
    samples.push_str(&point.to_string());
    samples.push('=');
    samples.push_str(&value);
    samples.push(';');
}

fn scalar_bits<T: Float>(pins: &mut Pins) -> Result<(), Box<dyn core::error::Error>> {
    for (point, (temperature, omega)) in [(220.0, 0.011), (260.0, 0.25), (300.0, 0.7)]
        .into_iter()
        .enumerate()
    {
        let t = T::from_f64(temperature);
        let p = T::from_f64(1e5);
        let c = Component {
            tc: T::from_f64(400.0),
            pc: T::from_f64(4e6),
            omega: T::from_f64(omega),
        };
        let r = Reduced {
            a: T::from_f64(temperature / 2200.0),
            b: T::from_f64(temperature / 22000.0),
        };
        let z = T::from_f64(0.9);
        macro_rules! row {
            ($name:expr, $value:expr) => {
                record(pins, $name, point, &[$value]);
            };
        }
        family_bits(pins, point, &c, t, &r, z)?;
        row!("eos::Reduced::ln_z_minus_b", r.ln_z_minus_b(z));
        row!("wilson::wilson_k", wilson_k(&c, t, p)?);
        row!("wilson::wilson_ln_k", wilson_ln_k(&c, t, p)?);
        row!("wilson::wilson_pressure", wilson_pressure(&c, t)?);
        row!(
            "volume::ln_phi_shift",
            ricemath_cubic_eos::ln_phi_shift(T::from_f64(1e-5), t, p)?
        );
        let params = MixParams {
            a: T::from_f64(0.5),
            b: T::from_f64(4e-5),
            da_dt: T::from_f64(-0.001),
        };
        let reduced = params.reduced(t, p);
        record(
            pins,
            "mixing::MixParams::reduced",
            point,
            &[reduced.a, reduced.b],
        );
        let ge = GeParams {
            a: params.a,
            b: params.b,
        };
        let reduced = ge.reduced(t, p);
        record(
            pins,
            "mixing_ge::GeParams::reduced",
            point,
            &[reduced.a, reduced.b],
        );
        alpha_bits(pins, point, &c, t, p)?;
        // Subcritical, away from critical coalescence. Pin the inverse at a known saturation pressure.
        let ps = saturation_pressure(Family::Pr, &c, t)?;
        row!("fugacity::saturation_pressure", ps);
        row!(
            "fugacity::saturation_temperature",
            saturation_temperature(Family::Pr, &c, ps)?
        );
        record(
            pins,
            "fugacity::saturation_z",
            point,
            &saturation_z(Family::Pr, &c, t)?,
        );
        float_bits(pins, point, t / c.tc);
    }
    Ok(())
}

fn family_bits<T: Float>(
    pins: &mut Pins,
    point: usize,
    c: &Component<T>,
    t: T,
    r: &Reduced<T>,
    z: T,
) -> Result<(), Box<dyn core::error::Error>> {
    for family in [Family::VanDerWaals, Family::Srk, Family::Pr, Family::Pr78] {
        let label = format!("{family:?}");
        macro_rules! family_row {
            ($name:expr, $value:expr) => {
                record(pins, &format!("{}::{label}", $name), point, &[$value]);
            };
        }
        family_row!("eos::omega_a", omega_a::<T>(family));
        family_row!("eos::omega_b", omega_b::<T>(family));
        family_row!("eos::m_factor", m_factor(family, c.omega)?);
        family_row!("eos::alpha", alpha(family, c.omega, t / c.tc)?);
        family_row!("eos::pure_a", pure_a(family, c, t)?);
        family_row!("eos::pure_b", pure_b(family, c)?);
        family_row!("eos::pure_da_dt", pure_da_dt(family, c, t)?);
        family_row!("eos::Reduced::log_term", r.log_term(family, z));
        let (d1, d2) = family.deltas::<T>();
        record(
            pins,
            &format!("eos::Family::deltas::{label}"),
            point,
            &[d1, d2],
        );
        let roots = z_roots(family, r.a, r.b)?;
        record(pins, &format!("roots::z_roots::{label}"), point, &roots.z);
        pins.insert(
            format!("count::{label}::{}::{point}", T::MANTISSA_DIGITS),
            roots.count.to_string(),
        );
        for phase in [Phase::Liquid, Phase::Vapor, Phase::Stable] {
            family_row!(
                &format!("roots::z_phase::{phase:?}"),
                z_phase(family, r.a, r.b, phase)?
            );
        }
    }
    Ok(())
}

fn alpha_bits<T: Float>(
    pins: &mut Pins,
    point: usize,
    c: &Component<T>,
    t: T,
    p: T,
) -> Result<(), Box<dyn core::error::Error>> {
    for form in [
        AlphaForm::Rk1949,
        AlphaForm::Twu {
            l: T::from_f64(0.2),
            m: T::from_f64(0.9),
            n: T::from_f64(1.2),
        },
        AlphaForm::MathiasCopeman {
            c1: T::from_f64(0.7),
            c2: T::from_f64(0.2),
            c3: T::from_f64(0.1),
        },
    ] {
        let label = match form {
            AlphaForm::Rk1949 => "RK",
            AlphaForm::Twu { .. } => "Twu",
            AlphaForm::MathiasCopeman { .. } => "MC",
        };
        let d = forms::alpha_derivs(form, c.tc, t)?;
        record(
            pins,
            &format!("alpha::alpha_derivs::{label}"),
            point,
            &[d.value, d.d1, d.d2],
        );
        let d = forms::pure_a_derivs(Family::Pr, form, c, t)?;
        record(
            pins,
            &format!("alpha::pure_a_derivs::{label}"),
            point,
            &[d.value, d.d1, d.d2],
        );
        record(
            pins,
            &format!("alpha::pressure_alpha::{label}"),
            point,
            &[forms::pressure_alpha(
                Family::Pr,
                form,
                c,
                t,
                T::from_f64(0.01),
            )?],
        );
        for phase in [Phase::Liquid, Phase::Vapor, Phase::Stable] {
            record(
                pins,
                &format!("alpha::z_alpha::{label}::{phase:?}"),
                point,
                &[forms::z_alpha(Family::Pr, form, c, t, p, phase)?],
            );
            let (phi, z) = forms::ln_phi_alpha(Family::Pr, form, c, t, p, phase)?;
            record(
                pins,
                &format!("alpha::ln_phi_alpha::{label}::{phase:?}"),
                point,
                &[phi, z],
            );
        }
    }
    Ok(())
}

fn float_bits<T: Float>(pins: &mut Pins, point: usize, x: T) {
    for (name, value) in [
        ("from_f64", T::from_f64(x.to_f64())),
        ("abs", Float::abs(-x)),
        ("sqrt", Float::sqrt(x)),
        ("exp", Float::exp(x)),
        ("cbrt", Float::cbrt(x)),
        ("ln", Float::ln(x)),
        ("ln_1p", Float::ln_1p(x)),
        ("cos", Float::cos(x)),
        ("acos", Float::acos(x)),
        ("mul_add", Float::mul_add(x, T::TWO, T::ONE)),
    ] {
        record(pins, &format!("float::Float::{name}"), point, &[value]);
    }
    pins.insert(
        format!(
            "bits::float::Float::to_f64::{}::{point}",
            T::MANTISSA_DIGITS
        ),
        format!("{:016x}", x.to_f64().to_bits()),
    );
    pins.insert(
        format!(
            "flag::float::Float::is_finite::{}::{point}",
            T::MANTISSA_DIGITS
        ),
        Float::is_finite(x).to_string(),
    );
}

pub(crate) fn snapshot() -> Result<Pins, Box<dyn core::error::Error>> {
    let mut pins = signatures()?;
    scalar_bits::<f64>(&mut pins)?;
    scalar_bits::<f32>(&mut pins)?;
    Ok(pins)
}

pub(crate) fn serialize(pins: &Pins) -> Result<String, core::fmt::Error> {
    let mut text = String::from(
        "# Generated observed API baseline; not independent reference values.\n# Regenerate: nice -n 10 cargo bench --offline --locked -j 2 --bench plain_calls -- --generate\n# Hexadecimal IEEE bits; record fields are comma separated; points use point=fields; and are defined in tests/plain_support/mod.rs.\n",
    );
    for (name, value) in pins {
        writeln!(text, "{name}\t{value}")?;
    }
    Ok(text)
}
