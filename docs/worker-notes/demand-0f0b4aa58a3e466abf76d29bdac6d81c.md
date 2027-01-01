Task: repair stale JavaScript number-form artifacts after the base merge.
Inspect repository rules and the generator before changing its outputs.
Reproduce the focused failure, regenerate authorized artifacts, and test affected consumers.
Run focused gate steps only; the factory runs the full gate.
CodeGraph status matched this checkout but its index is empty; used direct file inspection. Located the wasm number-form generator and focused gate checks.
Reproduced generator failure on both JavaScript docs; regenerated nine registry explanation changes in each. Running all three number-form gate checks and focused Node coverage.
