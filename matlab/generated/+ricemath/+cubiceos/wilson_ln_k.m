function out = wilson_ln_k(comp, t, p)
% WILSON_LN_K Call the C library wilson_ln_k function.
% Usage: out = ricemath.cubiceos.wilson_ln_k(comp, t, p)
% Inputs: real arrays, singleton dimensions broadcast; single selects f32.
% Units: t, tc (K); p, pc (Pa); omega, tr, a, b inputs (dimensionless); c (m^3/mol).
% Structs: comp.tc, pc, omega; params.a (Pa m^6/mol^2), b (m^3/mol), da_dt (a/K).
% family: 0 vdW, 1 SRK, 2 PR, 3 PR78; phase: 0 liquid, 1 vapor, 2 stable.
% Outputs: dimensionless; struct fields use the units of their C counterparts.
% z_roots: count, z; reduced: a, b (C struct field names).
% Errors: ricemath:cubiceos:<C kind name>, with field and reason.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_cubiceos_call('wilson_ln_k', {comp.tc, comp.pc, comp.omega, t, p});
end
