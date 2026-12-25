Start: fix XLL clang-tidy findings (cognitive complexity in xll.c e_envelope, energy_checks.h). Then run xll lint step only.
Fixed xll.c e_envelope and energy_checks.h lint (clang-tidy+cppcheck clean); now cross build + wine harness.
- 2026-12-25T23:44:08Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: docs/worker-notes/demand-cc5048adc02d41c4b0e507cb0f652a9b.md, excel-xll/src/xll.c, excel-xll/tests/energy_checks.h.
XLL lint clean, cross build -Werror ok, wine harness 0 failures. Committing; last line.
