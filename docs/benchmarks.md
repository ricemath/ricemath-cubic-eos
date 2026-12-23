# Batch benchmarks

Processor family: Intel Xeon E5 v4 (Broadwell), x86-64, AVX2.
Compiler: rustc 1.100.1 (20ddd0171 2026-11-25), release profile.
Measured on 2026-12-15 UTC. The selected kernel was `avx2`.
These measurements do not measure NEON on ARM64.

Run from the repository root:

```sh
nice -n 10 cargo test --offline --locked -j 2 --release --features simd --bench batch -- --ignored --nocapture
```

This command uses Cargo's test harness as the benchmark program. It needs no new dependency.
It requires a processor with AVX2 or NEON support. It fails if the selected kernel is scalar.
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
| `m_factor` | f32 | 64 | 19.299 | 20.532 | 20.422 |
| `alpha` | f32 | 64 | 23.280 | 28.521 | 27.151 |
| `ln_phi_shift` | f32 | 64 | 12.293 | 13.453 | 28.531 |
| `m_factor` | f32 | 1000 | 17.713 | 18.521 | 20.589 |
| `alpha` | f32 | 1000 | 23.499 | 27.915 | 26.817 |
| `ln_phi_shift` | f32 | 1000 | 11.974 | 41.683 | 20.109 |
| `m_factor` | f32 | 100000 | 32.989 | 24.828 | 25.819 |
| `alpha` | f32 | 100000 | 31.142 | 35.518 | 25.533 |
| `ln_phi_shift` | f32 | 100000 | 16.791 | 17.606 | 29.192 |
| `m_factor` | f64 | 64 | 4.379 | 8.492 | 8.811 |
| `alpha` | f64 | 64 | 25.685 | 10.712 | 16.972 |
| `ln_phi_shift` | f64 | 64 | 10.689 | 7.534 | 19.408 |
| `m_factor` | f64 | 1000 | 5.672 | 4.364 | 4.493 |
| `alpha` | f64 | 1000 | 13.570 | 16.332 | 18.368 |
| `ln_phi_shift` | f64 | 1000 | 13.968 | 17.726 | 23.984 |
| `m_factor` | f64 | 100000 | 3.443 | 5.823 | 5.131 |
| `alpha` | f64 | 100000 | 8.502 | 15.667 | 19.217 |
| `ln_phi_shift` | f64 | 100000 | 13.795 | 13.463 | 22.673 |

The gain is smaller than expected. SIMD is slower than the scalar loop in most rows.
For `alpha` with 100,000 f32 elements, SIMD takes 25.533 ns per element.
The scalar loop takes 31.142 ns per element in that row.
For `ln_phi_shift`, SIMD is slower than the scalar loop in every row.
These short samples show substantial timing variation. They are observations, not speed guarantees.
Processor load, clock changes, compiler choices and memory access can change the results.
Measure your workload before you enable this feature for speed.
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
