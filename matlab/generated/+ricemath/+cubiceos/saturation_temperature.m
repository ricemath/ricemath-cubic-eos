function varargout = saturation_temperature(family, comp, p)
% SATURATION_TEMPERATURE Call the C library saturation_temperature function.
% Usage: out = ricemath.cubiceos.saturation_temperature(family, comp, p)
% Inputs: real arrays, singleton dimensions broadcast; single selects f32.
% Units: t,tc (K); p,pc (Pa); omega,tr,a,b,family,phase (1); c (m^3/mol).
% Structs: comp.tc, pc, omega; params.a (Pa m^6/mol^2), b (m^3/mol), da_dt (a/K).
% Outputs: K; struct fields use the units of their C counterparts.
% z_roots: count, z; reduced: a, b (C struct field names).
% Errors: one output throws; [out, err] returns C status and set detail fields.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_cubiceos_call('saturation_temperature', {family, comp.tc, comp.pc, comp.omega, p});
end
