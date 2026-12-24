Plan: add an uncertain-input path to the R binding for the 19 in-scope functions that have a C _propagate form.
The plain path stays untouched; the uncertain path runs only when a scalar argument has class with nominal/std_dev accessors.
Port the Python _uncertain.py design: a C glue call to rm_cubiceos_*_propagate, then R builds results from value + grad * (x - nominal).
Generated files come from r/tools/gen_wrappers.py, so I change the generator and rerun it.
Tests: R testthat with S3 doubles, plus a Rust/gate check as the repository allows.
