Plan: write perl/lib/.../CubicEos/Error.pm, FFI.pm, edit CubicEos.pm (table loop), add perl/t/02-part2.t, MANIFEST lines.
All 19 C exports (plus _f32) already exist in the header, so no C edit is needed.
Perl commands need approval in this session: tests and gate could not be run here.
Fixture bits: expected values must come from one Rust run; the test reads them from the C library of the same build is not allowed, so see test comments.
- 2026-12-03T14:50:43Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-6a208c95400e45ae993eeb5a9efbb33a.md.
