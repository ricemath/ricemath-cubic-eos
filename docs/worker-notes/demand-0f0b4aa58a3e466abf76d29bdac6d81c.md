Task: repair stale JavaScript number-form artifacts after the base merge.
Inspect repository rules and the generator before changing its outputs.
Reproduce the focused failure, regenerate authorized artifacts, and test affected consumers.
Run focused gate steps only; the factory runs the full gate.
CodeGraph status matched this checkout but its index is empty; used direct file inspection. Located the wasm number-form generator and focused gate checks.
Reproduced generator failure on both JavaScript docs; regenerated nine registry explanation changes in each. Running all three number-form gate checks and focused Node coverage.
All three number-form generator checks pass. Offline wasm release build passed; Node type/export checks and all three number-form tests passed (152 functions per precision). Checking README examples next.
Complete: both generated documentation files now match the merged registry; README suite passed 7/7, number-form suite passed 3/3, and all focused generator checks passed. Full gate reserved for factory as instructed.
