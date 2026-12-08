KEY_TAIL: SVERIF-FIX-R4-1-FRESH-SATURATION-STABILITY-RR
TITLE: Fresh oracle rows for Rachford-Rice, saturation and stability
SIZE: m
DEPENDS_ON: none
TEXT:
F2 (D2.1 to D2.9, D2.12 to D2.15, D4.1 to D4.3). No ignored test to turn on. tests/sverif/generated/fresh_points.tsv has no row for rachford_rice, wilson_vapor_fraction, saturation_pressure, saturation_temperature, saturation_z, bubble_pressure, dew_pressure, tangent_plane_distance and stability_test. Extend tools/sverif/fresh_points.py to emit rows for these functions in f32 and f64, with O/S agreement checked before a row is written. Add a coverage test that each fresh function has rows on both sides of each spec range and for each vector element, and a both-type test for alpha = 1 at Tc, van der Waals da/dT = 0, the m and alpha monotonic groups and the b scaling with Tc/Pc. Keep the existing bounds; type no reference value.
Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given tools/sverif/fresh_points.py, when it runs with mpmath installed, then tests/sverif/generated/fresh_points.tsv has rows for rachford_rice, wilson_vapor_fraction, the three pure saturation functions, bubble_pressure, dew_pressure, tangent_plane_distance and stability_test in f32 and f64.
2. Given the generated rows, when tests/sverif.rs fresh_f64 and fresh_f32 run, then every output element agrees with its reference within the unchanged fixture bound.
3. Given the fresh rows of each function, when a tests/sverif.rs coverage test reads them, then each spec range end and each vector element has at least one row in each type.
4. Given pure parameters in f32 and f64, when a tests/sverif.rs test evaluates alpha, pure_da_dt, m_factor and pure_b, then alpha = 1 at Tc, van der Waals da/dT = 0, m rises with omega, alpha falls with tr and b scales with Tc/Pc.
5. Given the new tests, when `cargo test --offline --test sverif` runs, then each test finishes in under 5 seconds.
KEY_TAIL: SVERIF-FIX-R4-2-GO-REPLAY-AND-MALFORMED-SHAPES
TITLE: Go pure extended replay and malformed shapes in each binding
SIZE: m
DEPENDS_ON: none
TEXT:
F2 (D5.6, D5.11). No ignored test to turn on. The Go pure binding has no full f32 and f64 fixture replay of SaturationPressure, SaturationZ, SaturationTemperature, BubblePressure, DewPressure, TangentPlaneDistance and StabilityTest. Add that replay, and malformed-shape tests (wrong slice lengths, wrong kij size, bad family or phase code) in the C API, Go and Python bindings where they are not yet covered. Exclude absent or unfinished binding APIs.
Files it may change: go/ test files, capi/tests/, python/tests/.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the Go pure binding, when its tests run, then the extended saturation and stability functions replay the fixtures in f32 and f64 within the fixture bounds.
2. Given a malformed shape, when each present binding is called, then it returns its documented protocol error and does not panic.
3. Given family and phase codes, component fields and the precision choice, when they round-trip through each present binding, then they agree with the core values.
4. Given the new tests, when the gate runs them, then each test finishes in under 5 seconds.
KEY_TAIL: SVERIF-FIX-R4-3-BINDING-DOCS-AND-TOLERANCE-AUDIT
TITLE: Binding documentation, examples and tolerance audit
SIZE: m
DEPENDS_ON: none
TEXT:
F2 (D6.1, D6.2, D6.5, D7.2). No ignored test to turn on. tests/sverif.rs public_core_docs_have_units_range_errors_and_example audits only the core functions. Add an audit test for the public items of the C header, the wasm .d.ts, the Go packages and the Python .pyi: units, valid range, reachable errors and an example for each item, or an explicit not-applicable. Add a test that reads the bound of each numeric comparison in the named spec tests and checks that none exceeds its spec or generated per-type bound and that zero references use exact-zero replay. If an audit finds a gap, mark the test #[ignore] with the finding and do not fix the documentation in this row.
Files it may change: tests/sverif.rs.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given each public binding item, when a tests/sverif.rs test reads its documentation, then units, valid range, errors and an example are present or marked not applicable.
2. Given an incomplete binding doc comment, when the audit reads it, then the audit reports the gap.
3. Given each numeric comparison in the spec tests, when a tests/sverif.rs test reads its tolerance, then none exceeds the spec or generated per-type bound and zero references use exact-zero replay.
4. Given the new tests, when `cargo test --offline --test sverif` runs, then each test finishes in under 5 seconds.
