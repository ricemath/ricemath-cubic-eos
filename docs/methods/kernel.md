# Methods of `src/batch/kernel.rs`

What each function calculates and what the code does. The sources are in `docs/bibliography/`.

## batch_kernel

Returns the name of the lane kernel in use: `"neon"` when the feature `simd` is on and the target is aarch64 (`crate::simd::active()`), otherwise `"scalar"`. x86-64 has no AVX2 kernel: each one was slower than the plain loop (`docs/benchmarks.md`). It calculates nothing; it reads a compile-time feature and one run-time check. No range, no errors.

## force_scalar_kernel

Exists with the feature `simd` only. Stores `on` in a process-wide atomic flag (`crate::simd::force_scalar`). While the flag is set, `batch_kernel` reports `"scalar"` and the batch functions use the scalar lanes. It is a test hook; it calculates nothing, has no range and no errors.
