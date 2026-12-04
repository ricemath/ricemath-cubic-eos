% EXAMPLE Typical calls through the MATLAB/Octave C gateway, in SI units.
% Copyright (c) 2026 Kevin J. Rice
comp = struct('tc', 190.564, 'pc', 4.5992e6, 'omega', 0.01142);
a = ricemath.cubiceos.pure_a(2, comp, 300);
fprintf('pure_a %.12g\n', a);
z = ricemath.cubiceos.z_phase(2, 0.2, 0.03, 1);
fprintf('z_phase %.12g\n', z);
k = ricemath.cubiceos.wilson_k(comp, 300, 1e6);
fprintf('wilson_k %.12g\n', k);
v = ricemath.cubiceos.rachford_rice([0.5, 0.5], [2, 0.5]);
fprintf('rachford_rice %.12g\n', v);
shift = ricemath.cubiceos.ln_phi_shift(single(1e-6), 300, 1e5);
fprintf('ln_phi_shift (single) %.12g\n', shift);
[result, err] = ricemath.cubiceos.alpha(2, 0.1, -1);
fprintf('alpha error %.12g %s %s\n', err.status, err.kind_name, err.field);
