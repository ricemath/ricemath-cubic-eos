# X58: PH flash and PS flash

Status on 2026-12-15: **left out**. Nothing is built. No other file is changed.

Go port (`go/`): nothing is built for PH flash or PS flash, because the Rust part lists nothing as built, so nothing is added there.

C ABI (`capi/`) and wasm/JavaScript/TypeScript (`wasm/`): nothing is built for PH flash or PS flash, so nothing is exported there.

Ada (`ada/`) and Perl (`perl/`): nothing is built for PH flash or PS flash, so no Ada port and no Perl binding is added.

Python (ctypes and pyo3): nothing is built for PH flash or PS flash, so no Python function is added.

MATLAB/Octave (`matlab/`) and Excel (Office.js `excel/` and XLL `excel-xll/`): nothing is built for PH flash or PS flash, so no function is added.

## Search

`src/` has `pt_flash` (`src/flash.rs:214`) and `wilson_flash` (`src/wilson.rs`). It has `residual_enthalpy`,
`residual_entropy` and `residual_gibbs` (`src/residual.rs`). It has no function for a PH flash or a PS flash.

## Function list

| Function | State | Reason |
|---|---|---|
| PH flash | left out | Recorded decision, see below. |
| PS flash | left out | Recorded decision, see below. |

## Reasons

1. `PLAN.md`, "Scope cuts", item 1: "The PH flash is deferred to a later release (seed brief)."
   `PLAN.md` also lists "The PH (and PS) flash" as not built in this release. The owner request names
   `cubic-eos/PLAN.md:44`, which is this same decision. The task text says to write the evidence and change nothing
   else when a recorded decision forbids the functions.
2. `AGENTS.md` section 2 says a row may not change `tests/fixtures/`, `tools/` or `tests/common/`.
   A PH or PS flash needs independent reference values made by `tools/oracle` (route O, S or X). That
   generator has no PH or PS case, and the task scope does not allow a change in `tools/`. A test with
   hand-typed reference values would break the fixture rule.
3. A PH or PS flash also needs an ideal-gas heat-capacity input, which the crate does not have. The crate
   has no data table, so the caller must give it. The signature is an owner decision.

## What the owner must decide to start the work

- Lift scope cut 1 in `PLAN.md`.
- Allow `tools/oracle` to make PH and PS reference cases (mpmath).
- Choose the ideal-gas heat-capacity input (for example polynomial coefficients as caller input).
- Then build the PH and PS flash after `pt_flash`, with a method abbreviation in each name if two
  published methods are used.
