Implement the Excel metadata generator, manifest, shared runtime, and build within the named Excel paths.
Start with Node tests for metadata drift, manifest validation, and exact runtime registration.
Preserve existing project rules and generated fixtures; use the declared gate for final validation.
The launcher owns commits; this session changes working files only.
Tests added first; expected failures confirm the absent metadata, manifest, and registration implementation. Next: implement the named files.
