I will fix the reported generator type-check error in the existing implementation.
I will read the repository rules and inspect the failing call before editing.
I will check header generation and run the project gate, preserving the task scope.
Replaced variable-length regex-group unpacking with explicit argument access; header check, Ruff and Pyright pass. Running the full project gate next.
Finished: Pyright reports zero errors, Ruff passes, header --check passes, and the full gate exits 0 with GATE GREEN, including C99/C++11, 57 symbols and the ARM no_std static library. No further changes needed.
