function out = saturation_temperature(family, comp, p)
% SATURATION_TEMPERATURE Call the C library saturation_temperature function.
% Usage: out = ricemath.cubiceos.saturation_temperature(family, comp, p)
% Inputs: real arrays, singleton dimensions broadcast; single selects f32.
% SI units: t, tc in K; p, pc in Pa; v, b in m^3/mol; a in Pa m^6/mol^2.
% comp fields: tc, pc, omega; params fields: a, b, da_dt (Pa m^6/mol^2/K).
% family: 0 vdW, 1 SRK, 2 PR, 3 PR78; phase: 0 liquid, 1 vapor, 2 stable.
% Outputs: real values; reduced and z_roots retain the C struct field names.
% Errors: ricemath:cubiceos:<C kind name>, with field and reason.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_cubiceos_call('saturation_temperature', {family, comp.tc, comp.pc, comp.omega, p});
end
