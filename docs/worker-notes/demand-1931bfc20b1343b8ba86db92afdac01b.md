Plan: put gate-bin on PATH in gate.sh, red on non-zero gnatcheck, fix 7 cyclomatic findings by helpers.
Done: gate.sh step rewritten; rules file now +RGoto_Statements. gnatcheck needs absolute paths (rules read relative to ada/).
Next: refactor critical:172, flash:428, fugacity:452/737, uncertain_alpha:222, uncertain_eos:181, wilson:121.
flash.adb refactored into helpers; critical.adb Symmetrize; now build
fugacity helpers done, builds; remaining: uncertain_alpha, uncertain_eos, wilson (check gnatcheck)
all 7 split; running gnatcheck, gnatformat, AUnit tests
