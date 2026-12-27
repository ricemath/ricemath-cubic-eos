Start: read AGENTS.md, docs/benchmarks.md, src/simd; find cause of slow AVX2 batch, measure.
Cause c/b: widen to f64 arrays + Result per lane; run bench to measure.
Dropped x86 m_factor/shift/f32-alpha kernels; keep f64 alpha. Next: bench x3, docs.
