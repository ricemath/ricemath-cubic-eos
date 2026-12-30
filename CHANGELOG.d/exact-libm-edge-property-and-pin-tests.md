# Exact libm, edge, property and name tests

- The version of libm is exact: `=0.2.16`. No result changes.
- New tests: `tests/edge_inputs.rs` (NaN, infinity, -0.0, smallest and largest numbers in each argument of each plain function; no panic, no NaN accepted), `tests/properties.rs` (laws with a fixed seed) and `tests/api_names.rs` (each plain function is in the pins, the edge test and the validation report).
- New file `docs/validation-gaps.tsv` lists the functions that have no rows in the validation report, with the reason.
- No fault was found: no input gave a panic or a NaN with no error. The NaN vapor fraction of a single-phase flash is documented and stays.
