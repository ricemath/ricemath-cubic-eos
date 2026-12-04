function out = translated_volume(x, c, v)
% TRANSLATED_VOLUME Call the C library translated_volume function.
% Usage: out = ricemath.cubiceos.translated_volume(x, c, v)
% Inputs: real vectors and scalar state; single selects f32.
% Units: t,tc (K); p,pc (Pa); omega,tr,a,b,family,phase (1); c (m^3/mol).
% Structs: comp.tc, pc, omega; params.a (Pa m^6/mol^2), b (m^3/mol), da_dt (a/K).
% Outputs: dimensionless; struct fields use the units of their C counterparts.
% z_roots: count, z; reduced: a, b (C struct field names).
% Errors: ricemath:cubiceos:<C kind name>, with field and reason.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_cubiceos_call('translated_volume', {x, c, v}, true);
end
