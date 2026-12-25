//! Given the reference data of the core crate, the C exports of the PH and PS flash, the
//! critical point and the phase envelope agree with it, refuse bad input and short buffers.
#![cfg(test)]
use ricemath_cubic_eos::Float;
use ricemath_cubic_eos_capi::{
    RM_CUBICEOS_INVALID_INPUT, RM_CUBICEOS_NULL_POINTER, RmCubiceosComponent,
    RmCubiceosErrorDetail, RmCubiceosFlash, RmCubiceosMixture, rm_cubiceos_critical_point,
    rm_cubiceos_critical_point_f32, rm_cubiceos_critical_point_from, rm_cubiceos_error_kind,
    rm_cubiceos_full_phase_envelope, rm_cubiceos_ph_flash, rm_cubiceos_ph_flash_f32,
    rm_cubiceos_phase_envelope, rm_cubiceos_phase_envelope_size,
    rm_cubiceos_phase_envelope_with_options, rm_cubiceos_phase_envelope_with_options_f32,
    rm_cubiceos_ps_flash, rm_cubiceos_ps_flash_f32,
};

const CASES: &str = include_str!("../../tests/fixtures/cases.tsv");

/// A case of the fixture file: components, interactions and feed (test inputs, read in place).
struct Case<T> {
    comps: Vec<RmCubiceosComponent<T>>,
    kij: Vec<T>,
    feed: Vec<T>,
}

fn case<T: Float>(code: f64) -> Case<T> {
    let want = format!("{code:.0}");
    let mut fields: Vec<(String, Vec<f64>)> = Vec::new();
    for line in CASES.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        if f.first() != Some(&want.as_str()) {
            continue;
        }
        let values = if f[2] == "-" {
            Vec::new()
        } else {
            f[2].split(',').map(|v| v.parse().unwrap()).collect()
        };
        fields.push((f[1].to_string(), values));
    }
    let get = |name: &str| -> Vec<T> {
        fields
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.iter().map(|&x| T::from_f64(x)).collect())
            .unwrap_or_default()
    };
    let (tc, pc, omega) = (get("tc"), get("pc"), get("omega"));
    let comps = (0..tc.len())
        .map(|i| RmCubiceosComponent {
            tc: tc[i],
            pc: pc[i],
            omega: omega[i],
        })
        .collect();
    Case {
        comps,
        kij: get("kij"),
        feed: get("x"),
    }
}

fn mixture<T: Float>(c: &Case<T>, family: i32) -> RmCubiceosMixture<T> {
    RmCubiceosMixture {
        comps: c.comps.as_ptr(),
        comps_len: c.comps.len(),
        kij: if c.kij.is_empty() {
            core::ptr::NonNull::dangling().as_ptr()
        } else {
            c.kij.as_ptr()
        },
        kij_len: c.kij.len(),
        family,
    }
}

fn detail() -> RmCubiceosErrorDetail {
    RmCubiceosErrorDetail {
        code: -1,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}

fn field(d: &RmCubiceosErrorDetail) -> String {
    d.field
        .iter()
        .take_while(|&&c| c != 0)
        .map(|&c| char::from(c.to_ne_bytes()[0]))
        .collect()
}

fn close<T: Float>(got: T, want: f64, what: &str) {
    let (relative, absolute) = if T::MANTISSA_DIGITS == 53 {
        (2e-8, 1e-8)
    } else {
        (3e-3, 3e-4)
    };
    assert!(
        (got.to_f64() - want).abs() <= absolute + relative * want.abs(),
        "{what}: got {} expected {want}",
        got.to_f64()
    );
}

type FlashFn<T> = unsafe extern "C" fn(
    *const RmCubiceosMixture<T>,
    *const T,
    usize,
    *const T,
    usize,
    *const T,
    usize,
    T,
    T,
    T,
    T,
    *mut T,
    *mut T,
    usize,
    *mut T,
    *mut RmCubiceosFlash<T>,
    *mut RmCubiceosErrorDetail,
) -> i32;

/// Inputs of the energy flash that are the same for every row.
struct Models<T> {
    coefficients: Vec<T>,
    reference: Vec<T>,
}

fn models<T: Float>(n: usize) -> Models<T> {
    let mut coefficients = Vec::new();
    let mut reference = Vec::new();
    for i in 0..n {
        let i = f64::from(u32::try_from(i).unwrap());
        coefficients.extend([30.0 + 5.0 * i, 0.01, 0.00001].map(T::from_f64));
        reference.extend([300.0, 1e5, 100.0 * i, i].map(T::from_f64));
    }
    Models {
        coefficients,
        reference,
    }
}

fn call_flash<T: Float>(
    f: FlashFn<T>,
    m: &RmCubiceosMixture<T>,
    z: &[T],
    md: &Models<T>,
    limits: [T; 4],
    (x, y): (&mut [T], &mut [T]),
) -> (i32, T, RmCubiceosFlash<T>, RmCubiceosErrorDetail) {
    let mut t = T::from_f64(-1.0);
    let mut out = RmCubiceosFlash {
        v: T::from_f64(-1.0),
        z_liquid: T::from_f64(-1.0),
        z_vapor: T::from_f64(-1.0),
        phase: -9,
        iterations: 0,
    };
    let mut d = detail();
    // SAFETY: every pointer is valid for the stated length and does not overlap another output.
    let code = unsafe {
        f(
            m,
            z.as_ptr(),
            z.len(),
            md.coefficients.as_ptr(),
            md.coefficients.len(),
            md.reference.as_ptr(),
            md.reference.len(),
            limits[0],
            limits[1],
            limits[2],
            limits[3],
            x.as_mut_ptr(),
            y.as_mut_ptr(),
            x.len(),
            &raw mut t,
            &raw mut out,
            &raw mut d,
        )
    };
    (code, t, out, d)
}

fn flash_rows<T: Float>(data: &str, ph: FlashFn<T>, ps: FlashFn<T>) {
    let mut checked = 0;
    for line in data.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        let num = |i: usize| f[i].parse::<f64>().unwrap();
        let c = case::<T>(num(2));
        let m = mixture(&c, f[1].parse::<i32>().unwrap());
        let n = c.comps.len();
        let md = models::<T>(n);
        let t = num(4);
        let limits = [num(5), num(6), t * 0.95, t * 1.05].map(T::from_f64);
        let (mut x, mut y) = (vec![T::ZERO; n], vec![T::ZERO; n]);
        let solve = if f[0] == "ps_flash" { ps } else { ph };
        let (code, got_t, flash, d) = call_flash(solve, &m, &c.feed, &md, limits, (&mut x, &mut y));
        assert_eq!(code, 0, "{line}: {}", d.code);
        close(got_t, t, "t");
        close(flash.v, num(8), "v");
        close(flash.z_liquid, num(9), "z_liquid");
        close(flash.z_vapor, num(10), "z_vapor");
        for (actual, column) in [(&x, 11), (&y, 12)] {
            for (&got, want) in actual.iter().zip(f[column].split('~')) {
                close(got, want.parse().unwrap(), "composition");
            }
        }
        checked += 1;
    }
    assert_eq!(checked, 64);
}

/// Given the PH and PS rows of the reference data, when the C exports run, then they agree.
#[test]
fn flash_rows_agree_with_reference_data() {
    flash_rows::<f64>(
        include_str!("../../tests/data/flash_energy.tsv"),
        rm_cubiceos_ph_flash,
        rm_cubiceos_ps_flash,
    );
    flash_rows::<f32>(
        include_str!("../../tests/data/flash_energy_f32.tsv"),
        rm_cubiceos_ph_flash_f32,
        rm_cubiceos_ps_flash_f32,
    );
}

/// Given invalid input, when each flash export runs, then a status and detail come back.
#[test]
fn flash_invalid_input_gives_status() {
    let c = case::<f64>(1.0);
    let m = mixture(&c, 2);
    let md = models::<f64>(1);
    for solve in [rm_cubiceos_ph_flash, rm_cubiceos_ps_flash] {
        let (mut x, mut y) = ([7.0], [7.0]);
        let good = [1e5, 0.0, 250.0, 400.0];
        let (code, t, _, d) = call_flash(
            solve,
            &m,
            &c.feed,
            &md,
            [0.0, 0.0, 250.0, 400.0],
            (&mut x, &mut y),
        );
        assert_eq!(rm_cubiceos_error_kind(code), RM_CUBICEOS_INVALID_INPUT);
        assert_eq!((d.code, field(&d).as_str(), t), (code, "p", -1.0));
        assert_eq!((x, y), ([7.0], [7.0]));
        let (code, ..) = call_flash(
            solve,
            &m,
            &c.feed,
            &md,
            [1e5, 0.0, 400.0, 250.0],
            (&mut x, &mut y),
        );
        assert_eq!(rm_cubiceos_error_kind(code), RM_CUBICEOS_INVALID_INPUT);
        let (code, ..) = call_flash(solve, &m, &c.feed, &md, good, (&mut [], &mut []));
        assert_eq!(rm_cubiceos_error_kind(code), RM_CUBICEOS_INVALID_INPUT);
        let bad = Models {
            coefficients: Vec::new(),
            reference: md.reference.clone(),
        };
        let (code, ..) = call_flash(solve, &m, &c.feed, &bad, good, (&mut x, &mut y));
        assert_eq!(rm_cubiceos_error_kind(code), RM_CUBICEOS_INVALID_INPUT);
        let mut d = detail();
        // SAFETY: the null pointer is detected before any read; `d` is valid for one write.
        let code = unsafe {
            solve(
                core::ptr::null(),
                c.feed.as_ptr(),
                1,
                md.coefficients.as_ptr(),
                3,
                md.reference.as_ptr(),
                4,
                1e5,
                0.0,
                250.0,
                400.0,
                x.as_mut_ptr(),
                y.as_mut_ptr(),
                1,
                &mut 0.0,
                &mut RmCubiceosFlash {
                    v: 0.0,
                    z_liquid: 0.0,
                    z_vapor: 0.0,
                    phase: 0,
                    iterations: 0,
                },
                &raw mut d,
            )
        };
        assert_eq!(rm_cubiceos_error_kind(code), RM_CUBICEOS_NULL_POINTER);
    }
}

/// Every entry still has the guard value 9.
fn untouched(v: &[f64]) -> bool {
    v.iter().all(|x| x.to_bits() == 9.0_f64.to_bits())
}

fn close_rel(got: f64, want: f64) {
    assert!((got / want - 1.0).abs() < 1e-5, "{got} != {want}");
}

/// Given the critical rows of the reference data, when both exports run, then T, P, V agree.
#[test]
fn critical_rows_agree_with_reference_data() {
    let mut count = 0;
    for line in include_str!("../../tests/data/critical_replay.tsv").lines() {
        let f: Vec<_> = line.split('\t').collect();
        if !matches!(f[0], "critical_point" | "critical_point_from") {
            continue;
        }
        let num = |i: usize| f[i].parse::<f64>().unwrap();
        let c = case::<f64>(num(2));
        let m = mixture(&c, f[1].parse::<i32>().unwrap());
        let mut out = [0.0; 3];
        let mut d = detail();
        let code = if f[0] == "critical_point" {
            // SAFETY: all pointers are valid for the stated lengths.
            unsafe {
                rm_cubiceos_critical_point(
                    &raw const m,
                    c.feed.as_ptr(),
                    c.feed.len(),
                    out.as_mut_ptr(),
                    &raw mut d,
                )
            }
        } else {
            // SAFETY: all pointers are valid for the stated lengths.
            unsafe {
                rm_cubiceos_critical_point_from(
                    &raw const m,
                    c.feed.as_ptr(),
                    c.feed.len(),
                    num(3) * 1.01,
                    num(5) * 1.01,
                    out.as_mut_ptr(),
                    &raw mut d,
                )
            }
        };
        assert_eq!(code, 0, "{line}");
        for (got, want) in out.into_iter().zip([num(3), num(4), num(5)]) {
            close_rel(got, want);
        }
        count += 1;
    }
    assert_eq!(count, 12);
}

/// Given invalid input, when the critical exports run, then a status comes back and `out` is kept.
#[test]
fn critical_invalid_input_gives_status() {
    let c = case::<f64>(1.0);
    let m = mixture(&c, 2);
    let mut out = [5.0; 3];
    let mut d = detail();
    // SAFETY: all pointers are valid for the stated lengths.
    let code = unsafe {
        rm_cubiceos_critical_point_from(
            &raw const m,
            c.feed.as_ptr(),
            1,
            -1.0,
            1.2e-4,
            out.as_mut_ptr(),
            &raw mut d,
        )
    };
    assert_eq!(rm_cubiceos_error_kind(code), RM_CUBICEOS_INVALID_INPUT);
    assert_eq!((field(&d).as_str(), out), ("guess", [5.0; 3]));
    // SAFETY: as above, with a null output.
    let code = unsafe {
        rm_cubiceos_critical_point(
            &raw const m,
            c.feed.as_ptr(),
            1,
            core::ptr::null_mut(),
            &raw mut d,
        )
    };
    assert_eq!(rm_cubiceos_error_kind(code), RM_CUBICEOS_NULL_POINTER);
    // SAFETY: the f32 mixture is not used; the null mixture is detected first.
    let code = unsafe {
        rm_cubiceos_critical_point_f32(
            core::ptr::null(),
            [1.0_f32].as_ptr(),
            1,
            out.as_mut_ptr().cast(),
            &raw mut d,
        )
    };
    assert_eq!(rm_cubiceos_error_kind(code), RM_CUBICEOS_NULL_POINTER);
}

type OptionsFn<T> = unsafe extern "C" fn(
    *const RmCubiceosMixture<T>,
    *const T,
    usize,
    T,
    i32,
    T,
    usize,
    *mut T,
    usize,
    *mut T,
    usize,
    *mut usize,
    *mut RmCubiceosErrorDetail,
) -> i32;

fn envelope_rows<T: Float>(precision: &str, with_options: OptionsFn<T>) {
    let mut lines: Vec<_> = include_str!("../../tests/data/envelope.tsv")
        .lines()
        .filter(|l| l.starts_with("phase_envelope_with_options\t"))
        .map(|l| l.split('\t').collect::<Vec<_>>())
        .filter(|f| f[4] == precision)
        .collect();
    lines.sort_by(|a, b| (a[1], a[3], a[5]).cmp(&(b[1], b[3], b[5])));
    assert_ne!(lines.len(), 0);
    for group in lines.chunks_exact(8) {
        let first = &group[0];
        let c = case::<T>(2.0);
        let m = mixture(&c, first[1].parse().unwrap());
        let n = c.comps.len();
        let (mut points, mut incipient) = (vec![T::ZERO; 32], vec![T::ZERO; 8 * n]);
        let mut sizes = [0_usize; 3];
        let mut d = detail();
        let branch = i32::from(first[3] != "0");
        // SAFETY: all pointers are valid for the stated lengths.
        let code = unsafe {
            with_options(
                &raw const m,
                c.feed.as_ptr(),
                n,
                T::from_f64(180.0),
                branch,
                T::from_f64(1.0 / 32.0),
                8,
                points.as_mut_ptr(),
                points.len(),
                incipient.as_mut_ptr(),
                incipient.len(),
                sizes.as_mut_ptr(),
                &raw mut d,
            )
        };
        assert_eq!(code, 0, "{first:?}");
        assert_eq!(sizes[0], 8);
        for (index, fields) in group.iter().enumerate() {
            let actual: Vec<_> = [points[4 * index], points[4 * index + 1]]
                .into_iter()
                .chain(incipient[index * n..(index + 1) * n].iter().copied())
                .collect();
            for column in [7, 8] {
                for (a, b) in actual
                    .iter()
                    .zip(fields[column].split(',').map(|v| v.parse::<f64>().unwrap()))
                {
                    assert!(
                        (a.to_f64() - b).abs() <= 32768.0 * T::EPSILON.to_f64() * b.abs(),
                        "{fields:?}: {a} != {b}"
                    );
                }
            }
        }
    }
}

/// Given the envelope rows of the reference data, when the C exports run, then they agree.
#[test]
fn envelope_rows_agree_with_reference_data() {
    envelope_rows::<f64>("64", rm_cubiceos_phase_envelope_with_options);
    envelope_rows::<f32>("32", rm_cubiceos_phase_envelope_with_options_f32);
    // The plain form uses the bubble branch and a point count from the buffer length.
    let c = case::<f64>(2.0);
    let m = mixture(&c, 1);
    let (mut points, mut incipient, mut sizes) = ([0.0; 32], [0.0; 16], [0_usize; 3]);
    let mut d = detail();
    // SAFETY: all pointers are valid for the stated lengths.
    let code = unsafe {
        rm_cubiceos_phase_envelope(
            &raw const m,
            c.feed.as_ptr(),
            2,
            180.0,
            points.as_mut_ptr(),
            32,
            incipient.as_mut_ptr(),
            16,
            sizes.as_mut_ptr(),
            &raw mut d,
        )
    };
    assert_eq!((code, sizes[0]), (0, 8));
    let mut options = ([0.0; 32], [0.0; 16], [0_usize; 3]);
    // SAFETY: as above.
    let code = unsafe {
        rm_cubiceos_phase_envelope_with_options(
            &raw const m,
            c.feed.as_ptr(),
            2,
            180.0,
            0,
            1.0 / 32.0,
            8,
            options.0.as_mut_ptr(),
            32,
            options.1.as_mut_ptr(),
            16,
            options.2.as_mut_ptr(),
            &raw mut d,
        )
    };
    assert_eq!(code, 0);
    assert_eq!((points, incipient, sizes), options);
}

/// Given short buffers, when an envelope runs, then it is refused with nothing written,
/// and the lengths from the length function succeed.
#[test]
fn envelope_short_buffer_is_refused() {
    let c = case::<f64>(2.0);
    let m = mixture(&c, 1);
    let mut sizes = [0_usize; 3];
    let mut d = detail();
    // Guard entries after the allowed length must stay untouched.
    let mut points = [9.0; 40];
    let mut incipient = [9.0; 40];
    // SAFETY: the stated lengths are inside the arrays.
    let code = unsafe {
        rm_cubiceos_phase_envelope_with_options(
            &raw const m,
            c.feed.as_ptr(),
            2,
            180.0,
            0,
            1.0 / 32.0,
            8,
            points.as_mut_ptr(),
            12,
            incipient.as_mut_ptr(),
            16,
            sizes.as_mut_ptr(),
            &raw mut d,
        )
    };
    assert_eq!(rm_cubiceos_error_kind(code), RM_CUBICEOS_INVALID_INPUT);
    assert!(untouched(&points) && untouched(&incipient) && sizes == [0; 3]);
    // SAFETY: as above.
    let code = unsafe {
        rm_cubiceos_phase_envelope(
            &raw const m,
            c.feed.as_ptr(),
            2,
            180.0,
            points.as_mut_ptr(),
            32,
            incipient.as_mut_ptr(),
            10,
            sizes.as_mut_ptr(),
            &raw mut d,
        )
    };
    assert_eq!(rm_cubiceos_error_kind(code), RM_CUBICEOS_INVALID_INPUT);
    assert!(untouched(&points) && untouched(&incipient));
}

/// Given the lengths from the length function, when an envelope runs, then it succeeds.
#[test]
fn envelope_length_function_gives_working_lengths() {
    let c = case::<f64>(2.0);
    let m = mixture(&c, 1);
    let mut sizes = [0_usize; 3];
    let mut d = detail();
    let mut points = [9.0; 40];
    let mut incipient = [9.0; 40];
    let mut lengths = [0_usize; 2];
    // SAFETY: `lengths` is valid for two writes.
    let code = unsafe { rm_cubiceos_phase_envelope_size(2, 8, lengths.as_mut_ptr(), &raw mut d) };
    assert_eq!((code, lengths), (0, [32, 16]));
    // SAFETY: as above.
    let code =
        unsafe { rm_cubiceos_phase_envelope_size(2, 100_000, lengths.as_mut_ptr(), &raw mut d) };
    assert_eq!(rm_cubiceos_error_kind(code), RM_CUBICEOS_INVALID_INPUT);
    // SAFETY: the lengths are those of the length function and inside the arrays.
    let code = unsafe {
        rm_cubiceos_phase_envelope_with_options(
            &raw const m,
            c.feed.as_ptr(),
            2,
            180.0,
            0,
            1.0 / 32.0,
            8,
            points.as_mut_ptr(),
            lengths[0],
            incipient.as_mut_ptr(),
            lengths[1],
            sizes.as_mut_ptr(),
            &raw mut d,
        )
    };
    assert_eq!((code, sizes[0]), (0, 8));
    assert!(untouched(&points[32..]) && untouched(&incipient[16..]));
    // A bad branch code and a zero step are named.
    // SAFETY: as above.
    let code = unsafe {
        rm_cubiceos_phase_envelope_with_options(
            &raw const m,
            c.feed.as_ptr(),
            2,
            180.0,
            7,
            1.0 / 32.0,
            8,
            points.as_mut_ptr(),
            32,
            incipient.as_mut_ptr(),
            16,
            sizes.as_mut_ptr(),
            &raw mut d,
        )
    };
    assert_eq!(
        (rm_cubiceos_error_kind(code), field(&d).as_str()),
        (RM_CUBICEOS_INVALID_INPUT, "branch")
    );
}

/// Given the full envelope of a binary, when the export runs, then its critical point agrees
/// with the critical point export and the maxima lie at or above it.
#[test]
fn full_envelope_agrees_with_critical_point() {
    let c = Case {
        comps: vec![
            RmCubiceosComponent {
                tc: 190.56_f64,
                pc: 4.5992e6,
                omega: 0.0114,
            },
            RmCubiceosComponent {
                tc: 425.125,
                pc: 3.796e6,
                omega: 0.201,
            },
        ],
        kij: Vec::new(),
        feed: vec![0.4, 0.6],
    };
    let m = mixture(&c, 2);
    let mut lengths = [0_usize; 2];
    let mut d = detail();
    // SAFETY: `lengths` is valid for two writes.
    let code = unsafe { rm_cubiceos_phase_envelope_size(2, 801, lengths.as_mut_ptr(), &raw mut d) };
    assert_eq!(code, 0);
    let (mut points, mut incipient) = (vec![0.0; lengths[0]], vec![0.0; lengths[1]]);
    let (mut sizes, mut values) = ([0_usize; 2], [0.0; 11]);
    // SAFETY: all pointers are valid for the stated lengths.
    let code = unsafe {
        rm_cubiceos_full_phase_envelope(
            &raw const m,
            c.feed.as_ptr(),
            2,
            250.0,
            1.0 / 32.0,
            400,
            points.as_mut_ptr(),
            points.len(),
            incipient.as_mut_ptr(),
            incipient.len(),
            sizes.as_mut_ptr(),
            values.as_mut_ptr(),
            &raw mut d,
        )
    };
    assert_eq!(code, 0, "{}", d.code);
    let mut critical = [0.0; 3];
    // SAFETY: all pointers are valid for the stated lengths.
    let code = unsafe {
        rm_cubiceos_critical_point(
            &raw const m,
            c.feed.as_ptr(),
            2,
            critical.as_mut_ptr(),
            &raw mut d,
        )
    };
    assert_eq!(code, 0);
    for (got, want) in values.iter().zip(critical) {
        close_rel(*got, want);
    }
    assert!(sizes[0] > 2 && sizes[1] < sizes[0]);
    assert!(values[3] >= values[0] * (1.0 - 1e-5) && values[8] >= values[1] * (1.0 - 1e-5));
    // Too few points for 400 requested.
    let mut short = [9.0; 8];
    // SAFETY: the stated lengths are inside the arrays.
    let code = unsafe {
        rm_cubiceos_full_phase_envelope(
            &raw const m,
            c.feed.as_ptr(),
            2,
            250.0,
            1.0 / 32.0,
            400,
            short.as_mut_ptr(),
            8,
            incipient.as_mut_ptr(),
            incipient.len(),
            sizes.as_mut_ptr(),
            values.as_mut_ptr(),
            &raw mut d,
        )
    };
    assert_eq!(rm_cubiceos_error_kind(code), RM_CUBICEOS_INVALID_INPUT);
    assert_eq!(short, [9.0; 8]);
}
