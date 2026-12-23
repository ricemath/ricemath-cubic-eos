function varargout = mixture_pressure_alpha(mixture, forms, x, t, v)
% MIXTURE_PRESSURE_ALPHA Call the C library mixture_pressure_alpha function.
% Usage: out = ricemath.cubiceos.mixture_pressure_alpha(mixture, forms, x, t, v)
% Inputs: real vectors and scalar state; single selects f32.
% Mixtures: comps.tc/pc/omega vectors, kij vector (empty means none), family.
% Multiple outputs: struct fields named as C arguments; buffers are column vectors.
% Units: t,tc (K); p,pc (Pa); omega,tr,a,b,family,phase (1); c (m^3/mol).
% Structs: comp.tc, pc, omega; params.a (Pa m^6/mol^2), b (m^3/mol), da_dt (a/K).
% Outputs: Pa; struct fields use the units of their C counterparts.
% z_roots: count, z; reduced: a, b (C struct field names).
% Errors: one output throws; [out, err] returns C status and set detail fields.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_cubiceos_call('mixture_pressure_alpha', {mixture.comps.tc, mixture.comps.pc, mixture.comps.omega, mixture.kij, mixture.family, forms, x, t, v}, true);
end
