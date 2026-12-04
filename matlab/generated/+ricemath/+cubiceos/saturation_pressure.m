function out = saturation_pressure(family, comp, t)
% SATURATION_PRESSURE Call the C library saturation_pressure function.
% Usage: out = ricemath.cubiceos.saturation_pressure(family, comp, t)
% Inputs: real arrays, singleton dimensions broadcast; single selects f32.
% SI units: t, tc in K; p, pc in Pa; v, b in m^3/mol; a in Pa m^6/mol^2.
% comp fields: tc, pc, omega; params fields: a, b, da_dt (Pa m^6/mol^2/K).
% family: 0 vdW, 1 SRK, 2 PR, 3 PR78; phase: 0 liquid, 1 vapor, 2 stable.
% Outputs: dimensionless unless pure_a, pure_b, pure_da_dt or pressure (SI).
% z_roots: count, z; reduced: a, b (C struct field names).
% Errors: ricemath:cubiceos:<C kind name>, with field and reason.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_cubiceos_call('saturation_pressure', {family, comp.tc, comp.pc, comp.omega, t});
end
