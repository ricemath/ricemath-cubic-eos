function out = functions()
% FUNCTIONS Query the C MEX gateway.
% Usage: out = ricemath.cubiceos.functions()
% Outputs: version string or function names.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_cubiceos_mex('functions');
end
