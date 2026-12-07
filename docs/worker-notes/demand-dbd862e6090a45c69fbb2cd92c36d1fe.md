# demand-dbd862e6 notes
Fix pyright reportArgumentType at tools/sverif/fresh_points.py:231 (object passed to d2a_scale(case: dict)).
Plan: narrow type of the value, run pyright and gate.
