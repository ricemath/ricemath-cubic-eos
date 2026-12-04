I will make the gate require its tools and Rust targets before builds.
I will add isolated Node regression tests for missing prerequisites and workflow action pins.
I will preserve repository-file guards and run the project gate to verify the change.
The regression suite failed against the original gate as expected; I am replacing optional tool branches with required checks.
