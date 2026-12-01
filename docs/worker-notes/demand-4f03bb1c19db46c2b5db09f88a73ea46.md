# CUBICEOS-PRESSURE-AND-VOLUME-TRANSLATION

Will implement `pressure`, `translated_volume`, and `ln_phi_shift` in `src/volume.rs` from the module doc and `spec/volume.yaml`, matching the eos/mixing input-check and replay pattern.

Tests go in `tests/volume.rs` first (replay counts plus route P checks). Spec status becomes `implemented`. Only those three files change. Gate is `tools/gate.sh`.

Next: read AGENTS.md, PLAN.md, volume module doc, and the eos/mixing model.
