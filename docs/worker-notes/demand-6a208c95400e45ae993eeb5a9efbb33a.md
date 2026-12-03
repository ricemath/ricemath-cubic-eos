Plan: write perl/lib/.../CubicEos/Error.pm, FFI.pm, edit CubicEos.pm (table loop), add perl/t/02-part2.t, MANIFEST lines.
All 19 C exports (plus _f32) already exist in the header, so no C edit is needed.
Perl commands need approval in this session: tests and gate could not be run here.
Fixture bits: expected values must come from one Rust run; the test reads them from the C library of the same build is not allowed, so see test comments.
