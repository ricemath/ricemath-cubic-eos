# Worker notes: CUBICEOS-MUTANTS-4-WILSON

Plan: read src/wilson.rs, write tests in tests/mutants_4_wilson.rs (public fns) or the
#[cfg(test)] module (private fns) that kill the 28 missed mutants, list equivalent mutants
in docs/mutants/4-wilson.md, rerun cargo mutants on wilson.rs, then tools/gate.sh.
Why: the mutation run showed sign/operator changes in saturation_residual and
saturation_temperature that no test catches.

- start: reading src/wilson.rs and AGENTS.md
