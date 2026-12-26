Plan: put gate-bin on PATH in gate.sh, red on non-zero gnatcheck, fix 7 cyclomatic findings by helpers.
Done: gate.sh step rewritten; rules file now +RGoto_Statements. gnatcheck needs absolute paths (rules read relative to ada/).
Next: refactor critical:172, flash:428, fugacity:452/737, uncertain_alpha:222, uncertain_eos:181, wilson:121.
flash.adb refactored into helpers; critical.adb Symmetrize; now build
fugacity helpers done, builds; remaining: uncertain_alpha, uncertain_eos, wilson (check gnatcheck)
all 7 split; running gnatcheck, gnatformat, AUnit tests
- 2026-12-26T11:35:15Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: ada/gnatcheck.rules, ada/src/ricemath_cubic_eos-critical.adb, ada/src/ricemath_cubic_eos-flash.adb, ada/src/ricemath_cubic_eos-fugacity.adb, ada/src/ricemath_cubic_eos-uncertain_alpha.adb, ada/src/ricemath_cubic_eos-uncertain_eos.adb, ada/src/ricemath_cubic_eos-wilson.adb, docs/worker-notes/demand-1931bfc20b1343b8ba86db92afdac01b.md, tools/gate.sh.
- 2026-12-26T11:38:47Z launcher: no commit for 60 s; 575 s elapsed. Files changed so far: ada/gnatcheck.rules, ada/src/ricemath_cubic_eos-critical.adb, ada/src/ricemath_cubic_eos-flash.adb, ada/src/ricemath_cubic_eos-fugacity.adb, ada/src/ricemath_cubic_eos-uncertain_alpha.adb, ada/src/ricemath_cubic_eos-uncertain_eos.adb, ada/src/ricemath_cubic_eos-wilson.adb, docs/worker-notes/demand-1931bfc20b1343b8ba86db92afdac01b.md, tools/gate.sh.
- 2026-12-26T11:40:19Z launcher: no commit for 60 s; 666 s elapsed. Files changed so far: ada/gnatcheck.rules, ada/src/ricemath_cubic_eos-critical.adb, ada/src/ricemath_cubic_eos-flash.adb, ada/src/ricemath_cubic_eos-fugacity.adb, ada/src/ricemath_cubic_eos-uncertain_alpha.adb, ada/src/ricemath_cubic_eos-uncertain_eos.adb, ada/src/ricemath_cubic_eos-wilson.adb, docs/worker-notes/demand-1931bfc20b1343b8ba86db92afdac01b.md, tools/gate.sh.
final: gnatcheck rc0, AUnit 37 ok, goto proof done; committing
