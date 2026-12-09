# Worker notes: CUBICEOS-MUTANTS-10-FLOAT-RACHFORD-RICE-WILSON-FLASH-ROOTS

Plan: read the 6 source files at the listed mutant lines, write tests that kill the 19 missed mutants
(new file tests/mutants_10_float_rachford_rice.rs, plus #[cfg(test)] modules for private functions),
list equivalent mutants in docs/mutants/10-float-rachford-rice.md, run cargo mutants if present, then tools/gate.sh.

- start: reading AGENTS.md and the source lines.
- wrote tests/mutants_10_float_rachford_rice.rs (boundary tests) and docs/mutants/10-float-rachford-rice.md (19 equivalent); cargo mutants call refused; running gate next.
