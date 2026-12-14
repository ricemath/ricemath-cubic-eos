Plan: batch API for m_factor, alpha, ln_phi_shift (pure arithmetic per element); scalar lane kernels call scalar code.
Tests in tests/batch.rs compare to_bits. Others left out: exp/log/search/work-slice functions.
