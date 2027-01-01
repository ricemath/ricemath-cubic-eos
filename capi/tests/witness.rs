//! Given public C calls that end in `NoConvergence` or a malformed shape, the detail record holds the
//! documented kind, field and reason; the kind names of every code (panic and unknown included) are
//! the documented names.
#![cfg(test)]
use core::ffi::{CStr, c_char};
use core::ptr::null;
use ricemath_cubic_eos_capi as c;

type D = c::RmCubiceosErrorDetail;

fn dirty() -> D {
    // SAFETY: the struct holds only integers, floats and char arrays, so every byte pattern is valid.
    unsafe { core::mem::transmute::<[u8; size_of::<D>()], D>([0xA5; size_of::<D>()]) }
}
fn text(buf: &[c_char]) -> String {
    let end = buf.iter().position(|&b| b == 0).expect("terminated text");
    buf[..end]
        .iter()
        .map(|&b| char::from(b.to_ne_bytes()[0]))
        .collect()
}
fn kind_name(code: i32) -> String {
    // SAFETY: the function returns a static NUL-terminated string.
    unsafe { CStr::from_ptr(c::rm_cubiceos_error_kind_name(code)) }
        .to_str()
        .expect("ASCII")
        .to_owned()
}

/// One case of the generated `tests/fixtures/cases.tsv`: (field, values).
fn case(code: u32) -> Vec<(String, Vec<f64>)> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../tests/fixtures/cases.tsv");
    let text = std::fs::read_to_string(path).expect("cases.tsv");
    let want = code.to_string();
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .skip(1)
        .filter_map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            (f[0] == want).then(|| {
                let v = if f[2] == "-" {
                    Vec::new()
                } else {
                    f[2].split(',')
                        .map(|s| s.parse().expect("number"))
                        .collect()
                };
                (f[1].to_owned(), v)
            })
        })
        .collect()
}
fn field<'a>(c: &'a [(String, Vec<f64>)], name: &str) -> &'a [f64] {
    c.iter()
        .find(|(n, _)| n == name)
        .map_or(&[], |(_, v)| v.as_slice())
}
fn comps<T: From<f32>>(
    cs: &[(String, Vec<f64>)],
    cast: fn(f64) -> T,
) -> Vec<c::RmCubiceosComponent<T>> {
    let (tc, pc, om) = (field(cs, "tc"), field(cs, "pc"), field(cs, "omega"));
    (0..tc.len())
        .map(|i| c::RmCubiceosComponent {
            tc: cast(tc[i]),
            pc: cast(pc[i]),
            omega: cast(om[i]),
        })
        .collect()
}
fn mix<T>(comps: &[c::RmCubiceosComponent<T>]) -> c::RmCubiceosMixture<T> {
    c::RmCubiceosMixture {
        comps: comps.as_ptr(),
        comps_len: comps.len(),
        kij: null(),
        kij_len: 0,
        family: 2,
    }
}
/// The f32 suite reads the fixture decimal text into f32 (no lint exception needed).
fn to_f32(v: f64) -> f32 {
    v.to_string().parse().expect("f32 number")
}

/// Given the oscillating f32 trial of tests/stability.rs `convergence_limit` (case 3, PR, 120 K,
/// 9 `MPa`), when the C stability test runs, then code 3 and a `NoConvergence` detail come back and the
/// outputs keep their marker.
#[test]
fn no_convergence_detail_end_to_end() {
    let cs = case(3);
    let comps = comps(&cs, to_f32);
    let m = mix(&comps);
    let z: Vec<f32> = field(&cs, "x").iter().map(|&v| to_f32(v)).collect();
    let mut out = vec![7.0_f32; z.len()];
    let mut tm = 7.0_f32;
    let mut d = dirty();
    // SAFETY: pointers borrow live locals of the stated lengths.
    let r = unsafe {
        c::rm_cubiceos_stability_test_f32(
            &raw const m,
            z.as_ptr(),
            z.len(),
            120.0,
            9e6,
            out.as_mut_ptr(),
            out.len(),
            &raw mut tm,
            &raw mut d,
        )
    };
    assert_eq!(r, c::RM_CUBICEOS_NO_CONVERGENCE);
    assert_eq!((d.code, d.set), (3, 0));
    assert_eq!(kind_name(d.code), "no_convergence");
    assert_eq!(c::rm_cubiceos_error_kind(d.code), 3);
    assert_eq!(text(&d.field), "");
    assert_eq!(text(&d.reason), "stability trial exceeded 500 steps");
    assert_eq!(tm.to_bits(), 7.0_f32.to_bits(), "tm keeps its marker");
}

/// Given the panic and unknown codes, with and without an argument position, when the kind and
/// its name are asked, then they are the documented ones. (No public call can force a panic or an
/// unknown core error; the internal `panic_details` unit test of capi/src/lib.rs fills that record.)
#[test]
fn panic_and_unknown_kinds() {
    for (code, kind, name) in [
        (c::RM_CUBICEOS_PANIC, 5, "panic"),
        (c::RM_CUBICEOS_UNKNOWN_ERROR, 6, "unknown_error"),
        (c::RM_CUBICEOS_PANIC + 256 * 3, 5, "panic"),
        (c::RM_CUBICEOS_UNKNOWN_ERROR + 256, 6, "unknown_error"),
        (c::RM_CUBICEOS_NO_CONVERGENCE, 3, "no_convergence"),
        (7, 7, "unknown"),
    ] {
        assert_eq!(c::rm_cubiceos_error_kind(code), kind, "code {code}");
        assert_eq!(kind_name(code), name, "code {code}");
    }
}

/// Given malformed shapes (a feed shorter than the mixture, an output of the wrong length, a trial of
/// the wrong length), when the C functions run, then each returns `invalid_input` at the named argument.
#[test]
fn malformed_shapes() {
    let cs = case(3);
    let comps = comps(&cs, |v| v);
    let m = mix(&comps);
    let z = field(&cs, "x").to_vec();
    let n = z.len();
    let run = |zn: usize, outn: usize| {
        let (mut out, mut tm, mut d) = (vec![7.0; n], 7.0, dirty());
        // SAFETY: pointers borrow live locals of at least the stated lengths.
        let r = unsafe {
            c::rm_cubiceos_stability_test(
                &raw const m,
                z.as_ptr(),
                zn,
                300.0,
                1e6,
                out.as_mut_ptr(),
                outn,
                &raw mut tm,
                &raw mut d,
            )
        };
        assert_eq!(r, d.code);
        assert!(
            out.iter().all(|&v| v.to_bits() == 7.0_f64.to_bits())
                && tm.to_bits() == 7.0_f64.to_bits()
        );
        (r, text(&d.field))
    };
    let short_feed = run(n - 1, n);
    let short_out = run(n, n - 1);
    let (mut g, mut d) = (7.0, dirty());
    // SAFETY: pointers borrow live locals of at least the stated lengths.
    let r = unsafe {
        c::rm_cubiceos_tangent_plane_distance(
            &raw const m,
            z.as_ptr(),
            n,
            z.as_ptr(),
            n - 1,
            300.0,
            1e6,
            &raw mut g,
            &raw mut d,
        )
    };
    assert_eq!((r, g.to_bits()), (d.code, 7.0_f64.to_bits()));
    let short_trial = (r, text(&d.field));
    for (r, f) in [&short_feed, &short_out, &short_trial] {
        assert_eq!(
            c::rm_cubiceos_error_kind(*r),
            c::RM_CUBICEOS_INVALID_INPUT,
            "{f}"
        );
        assert_eq!(kind_name(*r), "invalid_input");
        assert!(!f.is_empty(), "the detail names the argument");
    }
    // Code = kind 1 + 256 * (1-based C parameter position).
    assert_eq!(short_feed, (1 + 256 * 2, "z".to_owned()));
    assert_eq!(short_out, (1 + 256 * 6, "out".to_owned()));
    assert_eq!(short_trial, (1 + 256 * 4, "w".to_owned()));
}

/// Given invalid protocol codes and kij shapes, C returns a named input error.
#[test]
fn invalid_codes_and_kij_shape() {
    let cs = case(2);
    let comps = comps(&cs, |v| v);
    let z = field(&cs, "x");
    let n = comps.len();
    let kij = [0.0; 1];
    for family in [-1, 4, i32::MAX] {
        let mut m = mix(&comps);
        m.family = family;
        let (mut out, mut d) = (7.0, dirty());
        // SAFETY: the mixture, input and output pointers borrow live arrays of stated lengths.
        let status = unsafe {
            c::rm_cubiceos_pressure(
                &raw const m,
                z.as_ptr(),
                n,
                300.0,
                0.01,
                &raw mut out,
                &raw mut d,
            )
        };
        assert_eq!(c::rm_cubiceos_error_kind(status), 1);
        assert_eq!(text(&d.field), "family");
        assert_eq!(out.to_bits(), 7.0_f64.to_bits());
    }
    let mut m = mix(&comps);
    m.kij = kij.as_ptr();
    m.kij_len = kij.len();
    let (mut out, mut d) = (7.0, dirty());
    // SAFETY: every pointer borrows a live array of its stated length.
    let status = unsafe {
        c::rm_cubiceos_pressure(
            &raw const m,
            z.as_ptr(),
            n,
            300.0,
            0.01,
            &raw mut out,
            &raw mut d,
        )
    };
    assert_eq!(c::rm_cubiceos_error_kind(status), 1);
    assert_eq!(text(&d.field), "kij");
    for phase in [-1, 3, i32::MAX] {
        // SAFETY: output and optional detail point to distinct live structs.
        let status =
            unsafe { c::rm_cubiceos_z_phase(2, 0.1, 0.01, phase, &raw mut out, &raw mut d) };
        assert_eq!(c::rm_cubiceos_error_kind(status), 1);
        assert_eq!(text(&d.field), "phase");
    }
}
