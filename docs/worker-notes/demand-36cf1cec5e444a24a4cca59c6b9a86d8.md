Plan: change on: line in .github/workflows/ci.yml to branch-filtered text; grep tests/tools for old line; add CHANGELOG line under Unreleased; run focused checks only.
Edited ci.yml, test line 207, CHANGELOG. Running node test for gate-prerequisites.
node --test gate-prerequisites.mjs: 127 pass. Committing. Gate not run (session limit).
