function out = pure_da_dt(family, comp, t)
% PURE_DA_DT Call the C library pure_da_dt function.
% Usage: out = ricemath.cubiceos.pure_da_dt(family, comp, t)
% Inputs: real arrays, singleton dimensions broadcast; single selects f32.
% SI units: t, tc in K; p, pc in Pa; v, b in m^3/mol; a in Pa m^6/mol^2.
% comp fields: tc, pc, omega; params fields: a, b, da_dt (Pa m^6/mol^2/K).
% family: 0 vdW, 1 SRK, 2 PR, 3 PR78; phase: 0 liquid, 1 vapor, 2 stable.
% Outputs: real values; reduced and z_roots retain the C struct field names.
% Errors: ricemath:cubiceos:<C kind name>, with field and reason.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_cubiceos_call('pure_da_dt', {family, comp.tc, comp.pc, comp.omega, t});
end
