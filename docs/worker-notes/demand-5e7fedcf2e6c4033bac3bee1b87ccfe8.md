Plan: batch API for m_factor, alpha, ln_phi_shift (pure arithmetic per element); scalar lane kernels call scalar code.
Tests in tests/batch.rs compare to_bits. Others left out: exp/log/search/work-slice functions.
- 2026-12-14T18:54:22Z launcher: no commit for 60 s; 275 s elapsed. Files changed so far: README.md, docs/c-api.md, docs/excel.md, docs/matlab.md, docs/pages/functions.md, docs/worker-notes/demand-5e7fedcf2e6c4033bac3bee1b87ccfe8.md, go/README.md, python/README.md, src/batch.rs, src/batch/kernel.rs, src/lib.rs, tests/batch.rs.
