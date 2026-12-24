# Worker notes CUBICEOS-UNCERTAIN-08-EXCEL
- Plan: add _U functions as excel/src/uncertain.ts (over the wasm measured API), register.ts, functions.json via excel/tools/addin.mjs; XLL in C via capi uncertain header; tests; docs.
- Found: wasm/js/cubic-eos.js already has measured calls (value, stdDev records) for the 19 in-scope functions.
- Done: excel/src/uncertain.ts (19 _U functions), engine.ts errorCell + status 7/8/9 mapping, register.ts, functions.json regenerated, tsc ok, excel/tests/uncertain.test.ts passes (reference tsv).
- Done: XLL xll.c (uncertain(), QQQ.. shapes), udf_list.h 19 rows, harness 68, uncertain_checks.h, docs/excel-xll.md Uncertainty section.
- Next: build XLL (mingw) and run harness under wine; docs/excel.md Uncertainty section (+ out-of-scope list); fix excel tests; CHANGELOG; gate pieces (eslint/prettier, check_pages).
