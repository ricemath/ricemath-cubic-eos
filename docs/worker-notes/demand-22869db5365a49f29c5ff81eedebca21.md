Review the three numerical modules and existing mutation coverage.
Add tests only within the assigned paths, using exact mathematics and existing fixtures.
Verify surviving mutations individually when cargo-mutants is unavailable.
Document equivalent mutations and run the project gate before handoff.
Baseline mutation run is active; added exact cubic Newton-step, double-root, binary-mixture and excluded-volume tests. CodeGraph index contains no symbols, so direct source reads are necessary.
Six initial tests pass in 0.01 seconds; checking floating-point clamp edges and wider binary-mixture inputs while the baseline mutation sweep continues.
Expanded exact binary-root tests across dyadic pole separations and feed scales; initial clippy check passed. Full mutation sweep has 28 completed cases and one expected max-filter survivor.
Found a floating-point acos-domain overflow at a rounded double root; added direct private-helper tests for both clamp signs, Cardano cancellation and the relative Newton stop rule.
Added flash regressions for opposing Wilson signs on zero-feed components and the trivial single-phase return. Corrected the exact dyadic encoding used by the clamp test.
All twelve new tests pass, including both flash regressions. Started a post-change sweep of all 334 mutations using the library and the four relevant integration suites.
Interrupted the initial baseline after 65 mutations to avoid duplicate full sweeps; the post-change full sweep remains active. Added a zero-residual/zero-derivative underflow case and a wider two-pole exact balance grid.
The wider exact-balance grid exposed normal solver rounding beyond four relative eps near small roots; adjusted its bound to include the absolute input scale and will use selected exact roots for bit-level checks.
The broad balance grid needs a cancellation-aware input scale near zero vapor fraction. A temporary, uncommitted numerical probe is selecting exact mathematical roots that distinguish iteration-control mutants by result bits.
- 2026-12-03T10:27:25Z launcher: no commit for 60 s; 605 s elapsed. Files changed so far: docs/mutants/2-eos-residual.md, docs/worker-notes/demand-22869db5365a49f29c5ff81eedebca21.md, src/roots.rs, tests/mutants_1_roots_rachford_rice.rs, tests/mutants_2_eos_residual.rs.
The numerical probe found exact binary roots that distinguish g>=0 and both inclusive Newton bracket guards by output bits; added those cases. All current broad-grid tests pass.
Added a non-power-of-two feed scale to the exact endpoint test; it distinguishes normalization division from multiplication without copying Newton formulas into tests.
Exact endpoint tests now cover four distinct Rachford-Rice mutants; checking fixture-backed bit comparisons for remaining stopping-rule mutations. The full sweep remains active.
Restarted the full sweep with --iterate and shared cargo target filters: prior caught mutants stay skipped, current tests are included, and unrelated integration binaries are no longer rebuilt for every mutant. Gate is running separately.
Found exact rational roots with an inert third component that distinguish the remaining step-addition and bracket-width division mutants; added bit-level tests using the independent linear balance.
The normalization mutant requires feed scale 7 rather than 3; corrected that case. Added an absent-component pole test to distinguish evaluating zero-feed terms from skipping them.
The first absent-pole candidate is observationally unchanged and needs a sharper iterate; fixed an ambiguous float type in that test. Root deflation sign mutants still survive and need fixture-bit checks or justified classification.
Added an admissibility boundary where the computed root rounds exactly to B; the strict Z>B filter must return NoValue. Searching exact zero-feed pole inputs separately.
Gate reached Go staticcheck but its default cache is read-only; the rerun will direct tool caches to target/. Rust, no_std, C, fixtures and lint checks passed to that point.
Fixture probing shows all three deflation sign changes alter the liquid root by one ulp; added an exact oracle-bit regression reading the generated fixture directly, without transcribing its value.
All three z_phase survivors are distinguishable near floating Gibbs ties: a probe found f32 cases for both constant shifts and tie comparison. These are not being mislabeled as equivalent.
Full mutation iteration finished: 235 cases plus 99 previously caught/unviable. It reports 21 survivors before the newest regressions; the final iteration will check these. Restarted the gate with writable caches.
Added f32 stable-phase ordering and first-on-rounded-tie cases, covering all three Gibbs mutations. Exact dyadic input states are encoded as bits; returned roots come from the public phase API.
- 2026-12-03T10:39:32Z launcher: no commit for 60 s; 1332 s elapsed. Files changed so far: docs/mutants/2-eos-residual.md, docs/worker-notes/demand-22869db5365a49f29c5ff81eedebca21.md, src/roots.rs, tests/mutants_1_roots_rachford_rice.rs, tests/mutants_2_eos_residual.rs.
- 2026-12-03T10:40:32Z launcher: no commit for 60 s; 1392 s elapsed. Files changed so far: docs/mutants/2-eos-residual.md, docs/worker-notes/demand-22869db5365a49f29c5ff81eedebca21.md, src/roots.rs, tests/mutants_1_roots_rachford_rice.rs, tests/mutants_2_eos_residual.rs.
Gate is green with writable caches. Probing the exact 1e-4 flash magnitude boundary using identical van der Waals EOS components with different Wilson omega inputs; this keeps the expected iteration/phase outcome observable through public APIs.
Removed redundant initial broad tests to stay within the 400-line cap. Replaced the division-sensitive Gibbs state with one whose liquid ordering also agrees with an 80-digit Decimal mathematical check.
- 2026-12-03T10:42:34Z launcher: no commit for 61 s; 1514 s elapsed. Files changed so far: docs/mutants/2-eos-residual.md, docs/worker-notes/demand-22869db5365a49f29c5ff81eedebca21.md, src/roots.rs, tests/mutants_1_roots_rachford_rice.rs, tests/mutants_2_eos_residual.rs.
- 2026-12-03T10:43:34Z launcher: no commit for 60 s; 1575 s elapsed. Files changed so far: docs/mutants/2-eos-residual.md, docs/worker-notes/demand-22869db5365a49f29c5ff81eedebca21.md, src/roots.rs, tests/mutants_1_roots_rachford_rice.rs, tests/mutants_2_eos_residual.rs.
Running the 21-survivor mutation iteration with the final oracle, endpoint and Gibbs tests. The exact flash magnitude threshold remains the only nontrivial boundary under investigation.
The final Gibbs division case now agrees with 75-digit mathematical ordering. Narrowed the flash search to two coupled parameters so the computed log-fugacity difference can reach exactly 1e-4 rather than skipping across it.
Latest survivor run confirms 29 of the supplied 39 are killed. Documented nine equivalent survivors and one explicitly unresolved exact flash-threshold boundary; continuing its targeted search.
Found the exact flash threshold: both updated ln K values equal the f32 1e-4 constant bit for bit. Added a test requiring Vapor on iteration 2 rather than an early Single return; final mutation verification follows.
All eighteen new tests pass in 0.06 seconds combined, production source matches the supplied merged head, and the change is below 400 lines including these notes. Final survivor verification and gate are running.
Final mutation iteration confirmed the exact cutoff test kills its mutant: 30 of 39 killed, nine documented equivalents, zero timeouts. Waiting only for the final gate to finish.
Finished: 30 mutants killed, nine equivalents documented, all eighteen new tests pass, final gate exits 0 with GATE GREEN, production source unchanged, and all changes stay below 400 lines.
