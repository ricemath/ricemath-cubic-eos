KEY_TAIL: SVERIF-FIX-1-COEFFICIENT-PRECISION
TITLE: Compute published coefficient formulas in f64 and document precision
SIZE: m
DEPENDS_ON: none
TEXT:
F1, F3. Turn on tests/sverif.rs::published_coefficients_round_once after correcting the D45 contract. Allowed: src/eos.rs, src/wilson.rs, affected module tests/specs, src/lib.rs documentation and PLAN.md scope wording with owner authorization. Preserve generic caller arithmetic for algorithms; document each numeric function's rule and resolve module-only exports versus the release wording. No unrelated API or model changes.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given published coefficient formulas and f32 inputs, when evaluated, then independent f64-polynomial results rounded once agree and tests/sverif.rs::published_coefficients_round_once runs without ignore.
2. Given core numeric function docs, when reviewed, then each declares its f32 computation rule and release scope wording agrees with present module exports; prove via Rust documentation tests.
KEY_TAIL: SVERIF-FIX-2-VALIDATION-COVERAGE
TITLE: Complete fresh range and binding verification
SIZE: m
DEPENDS_ON: none
TEXT:
F2. Limits: tests only. Allowed: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/, corresponding Rust/C/Go/Node/Python test files. Preserve independent references and existing tolerances. No ignored test to enable for this finding. Run the final gate where Wine can create its runtime socket; do not modify the gate to bypass it. Finish fresh references for the remaining 17 functions (constant-only input novelty is impossible and must be documented), every spec endpoint/regime side and each vector/root output in both types. Add all-position special-value/error-order tests and the explicit binding omissions named in report.md; exclude absent or unfinished binding APIs. Keep each test under 5 seconds. Stop at a useful boundary and request a dependent continuation if writing exceeds 40 minutes.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given all 37 spec functions, when generated fresh inputs are replayed, then both precisions and all output elements satisfy independent references at unchanged bounds, with explicit constant-input exceptions; tests/sverif.rs proves this.
2. Given spec range boundaries, special values and caller storage, when probed, then documented results/errors and order hold in both types; tests/sverif.rs proves the matrix and each test stays under 5 seconds.
3. Given present binding declarations, when replay and malformed-call tests run, then direct methods, NoConvergence details and protocol errors have named witnesses in capi/tests/, wasm/tests/, go/ and python/tests/.
KEY_TAIL: SVERIF-FIX-3-ORACLE-WRAPPER
TITLE: Restore reproducible fugacity oracle generation
SIZE: m
DEPENDS_ON: none
TEXT:
F4. Allowed: tools/oracle/formulas.py, generator sources, their generated artifacts and MANIFEST, and tests/sverif.rs, under the owner's fixture-regeneration authorization. Correct the stale vector_cached call shape; never change reference values by hand or widen tolerances. No ignored test to enable. Preserve independent O/S calculations and reject disagreement before emitting references.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given a valid off-root ln_phi input, when the original oracle routes execute, then vector_cached passes (t,p) as one tuple and both routes agree within 1e-40 relative; prove via a Rust integration test invoking the generator when packages are available.
2. Given regenerated references, when the fixture manifest and Rust replay run, then provenance hashes and independent numerical bounds pass without a hand-edited value.

FOLLOWUP F3 (from CUBICEOS-SVERIF-FIX-1-COEFFICIENT-PRECISION, 2026-12-07): deferred by the owner answer (Option 3).
F1 is fixed: src/eos.rs (m(omega) for SRK, PR and PR78) and src/wilson.rs (5.373 (1 + omega)) compute the published coefficient formulas in f64 and round once to T. Their module docs state the D45 rule. tests/sverif.rs::published_coefficients_round_once runs without ignore.
Open: src/lib.rs says "All release 0.1 functions are available at the crate root". The fugacity stability and saturation functions and the wilson bubble, dew and flash functions are exported only through their modules. The src/lib.rs docs and the PLAN.md scope wording stay unchanged until the owner classifies the release scope (root re-export or module-only).
