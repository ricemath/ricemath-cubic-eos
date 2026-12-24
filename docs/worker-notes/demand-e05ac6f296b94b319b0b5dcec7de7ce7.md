Plan: extend the MEX generator (tools/matlab/gen_mex.py) and mex_core.c so scalar structs (value, std_dev) are accepted
through the C propagate calls (capi/include/ricemath_cubic_eos_uncertain.h). The plain path runs first, structs are inspected only after a non-number is found.
Then Octave tests, docs/matlab.md uncertainty section, a Rust test under tests/, and the gate.
- Done: generator emits ucall_* adapters and a uentries table; mex_core.c has uresult and the "u:" dispatch; new matlab/src/ricemath_cubiceos_uncertain.m; call.m hook.
- mex_core.c passes gcc -fsyntax-only with strict warnings. mkoctfile and the gate need approval here, so the MEX build and Octave tests are not run.
- Next: matlab/tests/test_uncertain.m, docs/matlab.md section, tests/matlab_uncertain.rs, CHANGELOG.
