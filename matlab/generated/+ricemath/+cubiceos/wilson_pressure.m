function varargout = wilson_pressure(comp, t)
% WILSON_PRESSURE Call the C library wilson_pressure function.
% Usage: out = ricemath.cubiceos.wilson_pressure(comp, t)
% Inputs: real arrays, singleton dimensions broadcast; single selects f32.
% Units: t,tc (K); p,pc (Pa); omega,tr,a,b,family,phase (1); c (m^3/mol).
% Structs: comp.tc, pc, omega; params.a (Pa m^6/mol^2), b (m^3/mol), da_dt (a/K).
% Outputs: Pa; struct fields use the units of their C counterparts.
% z_roots: count, z; reduced: a, b (C struct field names).
% Errors: one output throws; [out, err] returns C status and set detail fields.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_cubiceos_call('wilson_pressure', {comp.tc, comp.pc, comp.omega, t});
end
