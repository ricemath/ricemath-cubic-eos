This attempt addresses the reported Ada mixing and Rachford-Rice line budget.
I will inspect the existing packages and tests, then reduce duplication without changing behavior.
I will run the focused Ada checks and the configured project gate.
Baseline Ada AUnit suite passed all 12 tests; the line count includes the EOS dependency (about 1666 added lines).
Next: simplify shared validation and test assertions while retaining all fixture rows and properties.
Merged EOS fixture dispatch into the existing mixing/RR replay harness; retained fixture counts and property assertions.
The compiler required prior helper specs; restored them and corrected assertion refactoring before rerunning tests.
Combined EOS properties with the shared numeric harness; all prior assertion cases remain, and shared fraction/error checks replace duplication.
