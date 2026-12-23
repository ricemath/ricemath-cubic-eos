function varargout = pure_a_derivs(family, form, f1, f2, f3, comp, t)
% PURE_A_DERIVS Call the C library pure_a_derivs function.
% Usage: out = ricemath.cubiceos.pure_a_derivs(family, form, f1, f2, f3, comp, t)
% Inputs: real arrays, singleton dimensions broadcast; single selects f32.
% Units: t,tc (K); p,pc (Pa); omega,tr,a,b,family,phase (1); c (m^3/mol).
% Structs: comp.tc, pc, omega; params.a (Pa m^6/mol^2), b (m^3/mol), da_dt (a/K).
% Outputs: dimensionless; struct fields use the units of their C counterparts.
% z_roots: count, z; reduced: a, b (C struct field names).
% Errors: one output throws; [out, err] returns C status and set detail fields.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_cubiceos_call('pure_a_derivs', {family, form, f1, f2, f3, comp.tc, comp.pc, comp.omega, t});
end
