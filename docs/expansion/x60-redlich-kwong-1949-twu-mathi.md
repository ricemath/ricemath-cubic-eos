# X60: Redlich-Kwong (1949), Twu, Mathias-Copeman alpha functions

Status on 2026-12-15: **left out**. Nothing is built. No other file is changed.

C and wasm/TypeScript: nothing is built in Rust for this part, so no C ABI (`capi/`) or wasm export is added (2026-12-16).

Go: nothing is built in Rust for this part, so no function is added to the Go module (`go/`) (2026-12-16).

Python (ctypes and pyo3): nothing is built in Rust for this part, so no Python binding is added (2026-12-16).

Ada and Perl: nothing is built in Rust for this part, so no Ada port and no Perl binding is added (2026-12-16).

MATLAB/Octave and Excel (Office.js and XLL): nothing is built in Rust for this part, so no MATLAB/Octave or Excel function is added (2026-12-16).

## Search

- `src/` has no Redlich-Kwong (1949) family, no Twu alpha and no Mathias-Copeman alpha. A name search for
  `twu`, `mathias`, `copeman`, `redlich` finds only the text "Soave-Redlich-Kwong" in `src/lib.rs` and `src/eos.rs`.
- `src/eos.rs` has the families `VanDerWaals`, `Srk`, `Pr`, `Pr78`, all with the one-parameter alpha
  `(1 + m (1 - sqrt(T/Tc)))^2`.

## Function list

| Function | State | Reason |
|---|---|---|
| Redlich-Kwong (1949) family | left out | Recorded decision (1). |
| Twu alpha function | left out | Recorded decision (1), reasons (2), (3). |
| Mathias-Copeman alpha function | left out | Recorded decision (1), reasons (2), (3). |

## Reasons

1. `PLAN.md`, "Scope cuts", item 5: "The Redlich-Kwong (1949) family, Twu or Mathias-Copeman alpha functions and
   other cubic forms are not" in release 0.1. `PLAN.md` "Later, not in 0.1" lists other alpha functions and families.
2. `AGENTS.md` section 2: a row may not change `tests/fixtures/`, `tools/` or `tests/common/`. `tools/oracle` has no
   case for these functions, so independent reference values cannot be made here. Hand-typed values break the fixture rule.
3. `AGENTS.md` section 4: no paper is available offline, so no equation or coefficient can be cited as read.
4. `AGENTS.md` section 3: a function row edits only its own module; a new family changes `Family` in `src/eos.rs`
   and the fixed contract in `spec/eos.yaml`. That needs an owner decision.

## What the owner must decide to start the work

- Lift scope cut 5 in `PLAN.md`.
- Allow `tools/oracle` to make reference cases for each function, and supply the source papers.
- Choose between new functions with a method abbreviation in the name and new `Family` variants.
