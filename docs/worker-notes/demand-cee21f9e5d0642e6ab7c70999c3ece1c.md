This attempt addresses the reported Ada mixing and Rachford-Rice line budget.
I will inspect the existing packages and tests, then reduce duplication without changing behavior.
I will run the focused Ada checks and the configured project gate.
Baseline Ada AUnit suite passed all 12 tests; the line count includes the EOS dependency (about 1666 added lines).
Next: simplify shared validation and test assertions while retaining all fixture rows and properties.
