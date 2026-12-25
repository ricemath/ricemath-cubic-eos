function varargout = phase_envelope_with_options(mixture, z, t, branch, step, npoints)
% PHASE_ENVELOPE_WITH_OPTIONS Call the C library phase_envelope_with_options function.
% Usage: out = ricemath.cubiceos.phase_envelope_with_options(mixture, z, t, branch, step, npoints)
% Inputs: real vectors and scalar state in SI units; single selects f32.
% Mixtures: comps.tc/pc/omega vectors, kij vector (empty means none), family.
% Outputs: a struct; envelope points are rows of t (K), p (Pa), z_liquid, z_vapor.
% Indices in the result start at 1 (the C library starts at 0).
% Errors: one output throws; [out, err] returns C status and set detail fields.
% Copyright (c) 2026 Kevin J. Rice
    [varargout{1:nargout}] = ricemath_cubiceos_call('phase_envelope_with_options', {mixture.comps.tc, mixture.comps.pc, mixture.comps.omega, mixture.kij, mixture.family, z, t, branch, step, npoints}, true);
end
