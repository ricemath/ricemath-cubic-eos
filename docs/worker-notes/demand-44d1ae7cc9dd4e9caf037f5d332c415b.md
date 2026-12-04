I will make the gate require its tools and Rust targets before builds.
I will add isolated Node regression tests for missing prerequisites and workflow action pins.
I will preserve repository-file guards and run the project gate to verify the change.
The regression suite failed against the original gate as expected; I am replacing optional tool branches with required checks.
The prerequisite and action-pin checks are implemented; I am checking the isolated regression suite and full gate.
All 46 isolated Node tests pass. The full gate correctly fails because this environment lacks thumbv7em-none-eabihf; no tools or targets will be downloaded.
Review restored required eslint execution and confirmed only five repository-file skips remain; edge cases cover malformed pins and missing modules/components.
Preserved repository-file guards: C lint v1, JavaScript lint v1, Excel functions.json, Excel manifest check, and Excel add-in build; required Excel tsc checks retain their existing inputs.
Finished: all 52 Node regression tests, bash syntax, and diff checks pass. Full tools/gate.sh was attempted and stops with the required error for missing thumbv7em-none-eabihf; only the host Rust target is installed, so GATE GREEN cannot be verified here.
