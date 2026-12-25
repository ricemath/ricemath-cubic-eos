Start: fix XLL clang-tidy findings (cognitive complexity in xll.c e_envelope, energy_checks.h). Then run xll lint step only.
Fixed xll.c e_envelope and energy_checks.h lint (clang-tidy+cppcheck clean); now cross build + wine harness.
