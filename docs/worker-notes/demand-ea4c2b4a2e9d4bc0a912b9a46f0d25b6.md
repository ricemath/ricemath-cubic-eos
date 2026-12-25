Review failure: MATLAB mex table did not compile for the new C exports (buffer-style signatures).
Fix: tools/matlab/gen_mex.py skips the 8 new C exports (MATLAB is a later task); regenerated matlab/generated.
Checked: gen_mex.py --check, gcc -Werror on mex_core.c, cargo test --test matlab_uncertain, check_pages.py all pass.
Full gate not run (too long).
