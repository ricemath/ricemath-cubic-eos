# X59: pt_flash using the stability test; GDEM/Newton acceleration; phase envelopes

Status on 2026-12-15: **left out**. Nothing is built. No other file is changed.

## Search

- `src/flash.rs:214` has `pt_flash`. It uses successive substitution only. Its module text (`src/flash.rs:55`) says
  "No stability test in release 0.1".
- `src/fugacity.rs` has `stability_test` and `tangent_plane_distance`. `pt_flash` does not call them.
- `src/` has no GDEM or dominant-eigenvalue acceleration, no Newton stage on the flash, and no phase envelope function.
  The only Newton code is in `roots.rs`, `rachford_rice.rs` and `wilson.rs` (other uses).

## Function list

| Function | State | Reason |
|---|---|---|
| pt_flash that calls the stability test | left out | Recorded decision, see below. |
| GDEM acceleration of the successive substitution | left out | Recorded decision, see below. |
| Newton stage for the flash | left out | Recorded decision, see below. |
| Phase envelope | left out | Recorded decision, see below. |

## Reasons

1. `PLAN.md`, "Scope cuts", item 1: `pt_flash` does not call the stability test.
2. `PLAN.md`, "Scope cuts", item 2: "The flash uses successive substitution only: no acceleration (GDEM, dominant
   eigenvalue) and no Newton stage."
3. `PLAN.md`, "Later, not in 0.1" (line 197) lists all four items as later work. The owner request names this line.
   The task text says to write the evidence and change nothing else when a recorded decision forbids the functions.
4. `AGENTS.md` section 2: a row may not change `tests/fixtures/`, `tools/` or `tests/common/`. The generator in
   `tools/oracle` has no case for these functions, so independent reference values cannot be made in this row.
   Hand-typed reference values would break the fixture rule.
5. A change of `pt_flash` also changes its fixed contract (`spec/flash.yaml` and the fixture replay in the other
   languages). That needs an owner decision.

## What the owner must decide to start the work

- Lift scope cuts 1 and 2 in `PLAN.md`.
- Allow `tools/oracle` to make reference cases for the stability-checked flash, the accelerated flash and the envelope.
- Choose whether a new function (with a method abbreviation in its name) is added or `pt_flash` changes.

## C and wasm/TypeScript part (X59-C)

Nothing is built in Rust for this row (see the function list above), so no C ABI (`capi/`) or wasm/TypeScript export is added for it.

## Python part (X59-PY)

Nothing is built in Rust for this row (see the function list above), so no Python (ctypes or pyo3) binding is added for it.

## Go part (X59-GO)

Nothing is built in Rust for this row (see the function list above), so no Go port is added in `go/` for it.

## MATLAB/Octave and Excel part (X59-MLXL)

Nothing is built in Rust for this row (see the function list above), so no MATLAB/Octave, Office.js or XLL support is added for it.

## Ada and Perl part (X59-ADAPL)

Nothing is built in Rust for this row (see the function list above), so no Ada port and no Perl binding is added for it.
