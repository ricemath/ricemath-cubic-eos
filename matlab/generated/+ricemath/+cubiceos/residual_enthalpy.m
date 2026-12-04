function varargout = residual_enthalpy(mixture, x, t, p, z)
% RESIDUAL_ENTHALPY Call the C library residual_enthalpy function.
% Usage: out = ricemath.cubiceos.residual_enthalpy(mixture, x, t, p, z)
% Inputs: real vectors and scalar state; single selects f32.
% Mixtures: comps.tc/pc/omega vectors, kij vector (empty means none), family.
% Multiple outputs: struct fields named as C arguments; buffers are column vectors.
% Units: t,tc (K); p,pc (Pa); omega,tr,a,b,family,phase (1); c (m^3/mol).
% Structs: comp.tc, pc, omega; params.a (Pa m^6/mol^2), b (m^3/mol), da_dt (a/K).
% Outputs: dimensionless; struct fields use the units of their C counterparts.
% z_roots: count, z; reduced: a, b (C struct field names).
% Errors: one output throws; [out, err] returns C status and set detail fields.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_cubiceos_call('residual_enthalpy', {mixture.comps.tc, mixture.comps.pc, mixture.comps.omega, mixture.kij, mixture.family, x, t, p, z}, true);
end
