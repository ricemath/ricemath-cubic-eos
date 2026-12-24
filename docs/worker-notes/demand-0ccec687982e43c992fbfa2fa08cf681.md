# Worker notes CUBICEOS-UNCERTAIN-08-EXCEL
- Plan: add _U functions as excel/src/uncertain.ts (over the wasm measured API), register.ts, functions.json via excel/tools/addin.mjs; XLL in C via capi uncertain header; tests; docs.
- Found: wasm/js/cubic-eos.js already has measured calls (value, stdDev records) for the 19 in-scope functions.
- Done: excel/src/uncertain.ts (19 _U functions), engine.ts errorCell + status 7/8/9 mapping, register.ts, functions.json regenerated, tsc ok.
- Next: wasm build, excel/tests/uncertain.test.ts (reference tsv), fix count 49->68 and docs test, docs/excel.md section, then XLL (xll.c + harness), docs/excel-xll.md, CHANGELOG.
