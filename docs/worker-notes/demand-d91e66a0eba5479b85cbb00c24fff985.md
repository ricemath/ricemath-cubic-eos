Plan: add 12 missing UDFs to excel-xll (udf_list.h, xll.c dispatch), harness tests, docs, changelog.
Design: ids 37-48 added in xll.c via extended(); packed ranges; harness reads tests/data/alpha.tsv
XLL built with -Werror, harness compiled; wine run denied by sandbox, so harness not run. Docs and changelog written. Other languages (Go, Ada) not touched.
