# Notes: CUBICEOS-FINISH-RELEASE-FAULTS

- Plan: move Perl $VERSION, Perl tests/Changes and current-version README lines from 0.1.1 to 0.1.2; keep dated history.
- Why: the task says 0.1.2 is the released version. First find which checks force Cargo.toml and other packages to agree.
- perl/t/00-dist.t ties Perl to Cargo.toml, and other checks tie the other packages to it, so all moved to 0.1.2 (as release commit 46be2be6 did). Dated history kept.
- Next: commit, then run tools/gate.sh.
