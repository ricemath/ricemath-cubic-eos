# Batch benchmarks

Processor family: Intel Xeon E5 v4 (Broadwell), x86-64, AVX2.
Compiler: rustc 1.100.1 (20ddd0171 2026-11-25), release profile.
Measured on 2026-12-27 UTC (before table: 2026-12-15 UTC). The selected kernel was `scalar` (no AVX2 kernel is left).
These measurements do not measure NEON on ARM64.

Run from the repository root:

```sh
nice -n 10 cargo test --offline --locked -j 2 --release --features simd --bench batch -- --ignored --nocapture
```

This command uses Cargo's test harness as the benchmark program. It needs no new dependency.
On ARM64 it requires NEON and fails if the selected kernel is scalar. On x86-64 it runs with the scalar kernel.
To check the document and README without timing, run:

```sh
nice -n 10 cargo test --offline --locked -j 2 --bench batch
```

Each cell is the median of five samples, in nanoseconds per element.
Each sample processes 1,000,000 elements through repeated calls.
Input and output allocation is outside the timed loop.
Each loop writes the same result slice. Inputs and outputs pass through `black_box`.
The program checks all output bits against the scalar loop before each measurement.
It uses the PR78 family for `m_factor` and `alpha`.
Inputs are valid and vary over a repeating series of 101 values.
Omega ranges from -0.2 to below 1.2. Reduced temperature ranges from 0.3 to below 2.0.
Shift ranges from -0.0001 to below 0.0001 cubic metres per mole.
Temperature ranges from 100 to below 600 K. Pressure ranges from 10,000 to below 9,010,000 Pa.
The scalar batch column forces the scalar kernel in the same build.
The SIMD batch column enables processor selection again.

| Function | Type | Elements | Scalar loop ns/element | Scalar batch ns/element | SIMD batch ns/element |
|---|---|---:|---:|---:|---:|
| `m_factor` | f32 | 64 | 11.481 | 7.753 | 8.281 |
| `alpha` | f32 | 64 | 17.858 | 13.388 | 16.861 |
| `ln_phi_shift` | f32 | 64 | 8.527 | 11.770 | 11.252 |
| `m_factor` | f32 | 1000 | 9.265 | 12.607 | 9.843 |
| `alpha` | f32 | 1000 | 17.229 | 12.530 | 12.801 |
| `ln_phi_shift` | f32 | 1000 | 9.307 | 10.547 | 10.478 |
| `m_factor` | f32 | 100000 | 11.492 | 11.176 | 10.031 |
| `alpha` | f32 | 100000 | 15.330 | 14.198 | 19.436 |
| `ln_phi_shift` | f32 | 100000 | 13.215 | 13.905 | 12.819 |
| `m_factor` | f64 | 64 | 4.571 | 4.805 | 4.850 |
| `alpha` | f64 | 64 | 10.297 | 11.111 | 10.190 |
| `ln_phi_shift` | f64 | 64 | 9.195 | 8.912 | 9.071 |
| `m_factor` | f64 | 1000 | 4.418 | 5.324 | 4.819 |
| `alpha` | f64 | 1000 | 9.338 | 10.360 | 10.027 |
| `ln_phi_shift` | f64 | 1000 | 9.394 | 8.974 | 8.620 |
| `m_factor` | f64 | 100000 | 4.451 | 4.779 | 4.838 |
| `alpha` | f64 | 100000 | 9.349 | 7.581 | 6.393 |
| `ln_phi_shift` | f64 | 100000 | 6.650 | 6.311 | 5.713 |

After the repair the SIMD batch column and the scalar batch column run the same scalar kernel on x86-64.
Their differences are timing noise of the shared machine (about 10 to 30 per cent between runs).
Each cell is now the median of five full runs of the command above, run one after the other.

## Cause and repair

Before the repair, the AVX2 batch was slower than the plain loop in 14 of 18 rows.
The worst row was `ln_phi_shift` f32 at 64 elements: 2.6 times the time of the loop.
The cause is item c of the task: the arithmetic of one element is small (one to four
operations and one square root or division). Each chunk widened every element to `f64`,
ran the kernel, narrowed it again, and checked each lane in scalar code before it built
the `Result`. These steps cost more than the vector arithmetic saves.
A rewrite with one loop in a `#[target_feature(enable = "avx2")]` kernel cannot remove the
`Result` for each lane, so a second try was not made.

Times at 1000 elements, in ns per element, median of five runs. "Before" is the table of
2026-12-15 (AVX2 kernel); "After" is the table above (the scalar kernel):

| Function | Type | Loop before | SIMD before | Loop after | SIMD batch after |
|---|---|---:|---:|---:|---:|
| m_factor | f32 | 17.713 | 20.589 | 9.265 | 9.843 |
| alpha | f32 | 23.499 | 26.817 | 17.229 | 12.801 |
| ln_phi_shift | f32 | 11.974 | 20.109 | 9.307 | 10.478 |
| m_factor | f64 | 5.672 | 4.493 | 4.418 | 4.819 |
| alpha | f64 | 13.57 | 18.368 | 9.338 | 10.027 |
| ln_phi_shift | f64 | 13.968 | 23.984 | 9.394 | 8.620 |

Only `m_factor` f64 was faster with AVX2 before (4.493 against 5.672), and a repeat measure
did not keep that gain. In the final runs no AVX2 kernel was faster than the plain loop at 1000
elements, so none keeps an AVX2 path. All batch functions use the scalar kernel on x86-64,
`batch_kernel()` gives `"scalar"` there, and the public functions and the feature `simd` stay.
The NEON kernels for ARM64 are not changed and not measured here.
The feature preserves the scalar result bits for each element.

## Plain calls before uncertainty support

Run `nice -n 10 cargo bench --offline --locked -j 2 --bench plain_calls`.
These are the same three scalar entry points as the existing batch benchmark;
no usage telemetry is available to rank calls in downstream programs.
The release-profile benchmark takes the median of five samples of 1,000,000 calls.
Inputs, family selection and results pass through `black_box`. Timing includes
input construction, dispatch and validation. Omega varies from 0.1 to 1.1;
alpha uses tr=0.8 and PR78. Shift uses c=omega*1e-5, T=300 K and P=100 kPa.
Both precisions run separately. Numbers are observations, not performance limits.
Measured 2026-12-23 with the existing plain implementation; no uncertainty code is present.
Library source revision: `133bd98fb06e7e14146b2432e7f9f069eb32739d` (library sources unchanged during this task).

| Function | Type | Plain call ns/call |
|---|---|---:|
| m_factor | f64 | 10.756 |
| alpha | f64 | 19.148 |
| ln_phi_shift | f64 | 20.760 |
| m_factor | f32 | 34.045 |
| alpha | f32 | 37.545 |
| ln_phi_shift | f32 | 21.151 |
