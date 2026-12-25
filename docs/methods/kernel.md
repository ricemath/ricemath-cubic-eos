# Methods of `src/batch/kernel.rs`

What each function calculates and what the code does. The sources are in `docs/bibliography/`.

## batch_kernel

Returns the name of the lane kernel in use: `"avx2"` or `"neon"` when the feature `simd` is on and the processor has it (`crate::simd::active()`; `"neon"` on aarch64, else `"avx2"`), otherwise `"scalar"`. It calculates nothing; it reads a compile-time feature and one run-time check. No range, no errors.
