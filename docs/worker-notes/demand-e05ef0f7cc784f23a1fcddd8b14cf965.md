# Notes: CUBICEOS-FINISH-RELEASE-FAULTS

- Plan: move Perl $VERSION, Perl tests/Changes and current-version README lines from 0.1.1 to 0.1.2; keep dated history.
- Why: the task says 0.1.2 is the released version. First find which checks force Cargo.toml and other packages to agree.
- perl/t/00-dist.t ties Perl to Cargo.toml, and other checks tie the other packages to it, so all moved to 0.1.2 (as release commit 46be2be6 did). Dated history kept.
- Next: commit, then run tools/gate.sh.
- 2026-12-17T15:15:15Z launcher: no commit for 60 s; 182 s elapsed. Files changed so far: CITATION.cff, Cargo.lock, Cargo.toml, README.md, ada/alire.toml, ada/src/ricemath_cubic_eos.ads, capi/Cargo.toml, docs/c-api.md, docs/matlab.md, docs/worker-notes/demand-e05ef0f7cc784f23a1fcddd8b14cf965.md, excel/manifest.xml, excel/package.json.
- 2026-12-17T15:16:16Z launcher: no commit for 60 s; 243 s elapsed. Files changed so far: CITATION.cff, Cargo.lock, Cargo.toml, README.md, ada/alire.toml, ada/src/ricemath_cubic_eos.ads, capi/Cargo.toml, docs/c-api.md, docs/matlab.md, docs/worker-notes/demand-e05ef0f7cc784f23a1fcddd8b14cf965.md, excel/manifest.xml, excel/package.json.
- 2026-12-17T15:17:18Z launcher: no commit for 61 s; 304 s elapsed. Files changed so far: CITATION.cff, Cargo.lock, Cargo.toml, README.md, ada/alire.toml, ada/src/ricemath_cubic_eos.ads, capi/Cargo.toml, docs/c-api.md, docs/matlab.md, docs/worker-notes/demand-e05ef0f7cc784f23a1fcddd8b14cf965.md, excel/manifest.xml, excel/package.json.
- 2026-12-17T15:18:18Z launcher: no commit for 60 s; 365 s elapsed. Files changed so far: CITATION.cff, Cargo.lock, Cargo.toml, README.md, ada/alire.toml, ada/src/ricemath_cubic_eos.ads, capi/Cargo.toml, docs/c-api.md, docs/matlab.md, docs/worker-notes/demand-e05ef0f7cc784f23a1fcddd8b14cf965.md, excel/manifest.xml, excel/package.json.
- 2026-12-17T15:19:19Z launcher: no commit for 60 s; 426 s elapsed. Files changed so far: CITATION.cff, Cargo.lock, Cargo.toml, README.md, ada/alire.toml, ada/src/ricemath_cubic_eos.ads, capi/Cargo.toml, docs/c-api.md, docs/matlab.md, docs/worker-notes/demand-e05ef0f7cc784f23a1fcddd8b14cf965.md, excel/manifest.xml, excel/package.json.
