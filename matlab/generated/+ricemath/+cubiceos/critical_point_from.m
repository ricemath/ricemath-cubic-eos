function varargout = critical_point_from(mixture, z, t_guess, v_guess)
% CRITICAL_POINT_FROM Call the C library critical_point_from function.
% Usage: out = ricemath.cubiceos.critical_point_from(mixture, z, t_guess, v_guess)
% Inputs: real vectors and scalar state; single selects f32.
% Mixtures: comps.tc/pc/omega vectors, kij vector (empty means none), family.
% Multiple outputs: struct fields named as C arguments; buffers are column vectors.
% Units: t,tc (K); p,pc (Pa); omega,tr,a,b,family,phase (1); c (m^3/mol).
% Structs: comp.tc, pc, omega; params.a (Pa m^6/mol^2), b (m^3/mol), da_dt (a/K).
% Outputs: dimensionless; struct fields use the units of their C counterparts.
% z_roots: count, z; reduced: a, b (C struct field names).
% Errors: one output throws; [out, err] returns C status and set detail fields.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_cubiceos_call('critical_point_from', {mixture.comps.tc, mixture.comps.pc, mixture.comps.omega, mixture.kij, mixture.family, z, t_guess, v_guess}, true);
end
