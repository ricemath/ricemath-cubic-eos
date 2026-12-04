function out = version()
% VERSION Query the C MEX gateway.
% Usage: out = ricemath.cubiceos.version()
% Outputs: version string or function names.
% Copyright (c) 2026 Kevin J. Rice
    out = ricemath_cubiceos_mex('version');
end
