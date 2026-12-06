I will inspect the current lint refactor and the reported function budget overrun.
I will preserve the task plan, public APIs, arithmetic order, and fixture bytes.
I will reduce the function count within the authorized files and run focused checks.
I will finish by running the configured project gate and record its outcome.
The nine focused tests passed before editing; the existing lint fixes are present. Removed the single-use Report::counts helper and read its three fields at the call site, cutting the added function count by one without changing arithmetic.
