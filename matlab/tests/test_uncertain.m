function test_uncertain()
    % TEST_UNCERTAIN Check scalar measured structs through the generated functions.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given plain numbers, the result is a numeric array and stays unchanged by the struct path.
%! r = ricemath.cubiceos.alpha(2, 0.1, 0.8);
%! assert(isnumeric(r));
%! z = ricemath.cubiceos.alpha(2, struct('value', 0.1, 'std_dev', 0), 0.8);
%! assert(typecast(z.value, 'uint64'), typecast(r, 'uint64'));
%! assert(z.std_dev, 0);

%!test
%! % Given independent inputs, the variance is the sum of squared gradient-weighted deviations.
%! m = @(v, s) struct('value', v, 'std_dev', s);
%! comp = struct('tc', m(190.0, 1.5), 'pc', m(4.0e6, 1e4), 'omega', m(0.1, 0.01));
%! r = ricemath.cubiceos.pure_a(2, comp, m(150, 0.5));
%! u = [1.5, 1e4, 0.01, 0.5];
%! assert(numel(r.gradient), 4);
%! assert(r.std_dev, sqrt(sum((r.gradient .* u) .^ 2)), 1e-9 * r.std_dev);
%! assert(r.unavailable, {''});

%!test
%! % Given the reference file, value and gradient agree, also with zero deviations.
%! path = 'tests/data/uncertain_reference.tsv';
%! if ~exist(path, 'file')
%!   return
%! end
%! m = @(v) struct('value', v, 'std_dev', 0);
%! lines = strsplit(fileread(path), "\n");
%! checked = 0;
%! for k = 1:numel(lines)
%!   f = strsplit(lines{k}, "\t");
%!   if numel(f) < 8 || strncmp(f{1}, '#', 1)
%!     continue
%!   end
%!   v = str2double(strsplit(f{5}, ','));
%!   switch f{1}
%!     case 'pure_b'
%!       r = ricemath.cubiceos.pure_b(str2double(f{2}), struct('tc', m(v(1)), 'pc', m(v(2)), 'omega', m(v(3))));
%!     case 'wilson_k'
%!       r = ricemath.cubiceos.wilson_k(struct('tc', m(v(1)), 'pc', m(v(2)), 'omega', m(v(3))), m(v(4)), m(v(5)));
%!     case 'ln_phi_shift'
%!       r = ricemath.cubiceos.ln_phi_shift(m(v(1)), m(v(2)), m(v(3)));
%!     otherwise
%!       continue
%!   end
%!   g = str2double(strsplit(f{8}, ','));
%!   assert(r.value, str2double(f{7}), 1e-9 * abs(str2double(f{7})));
%!   assert(r.gradient, g, 1e-6 * (abs(g) + 1e-30));
%!   assert(r.std_dev, 0);
%!   checked = checked + 1;
%! end
%! assert(checked > 0);

%!error <scalar struct> ricemath.cubiceos.m_factor(2, struct('value', {0.1, 0.2}, 'std_dev', {0, 0}))

%!error <std_dev> ricemath.cubiceos.m_factor(2, struct('value', 0.2, 'std_dev', -1))

%!error <std_dev> ricemath.cubiceos.m_factor(2, struct('value', 0.2, 'std_dev', NaN))

%!error <std_dev> ricemath.cubiceos.m_factor(2, struct('value', 0.2, 'std_dev', Inf))

%!error <invalid input> ricemath.cubiceos.alpha(2, struct('value', 0.1, 'std_dev', 0), -1)

%!test
%! % Given a valid input whose interval leaves its range, the full result comes with near_limit.
%! lastwarn('');
%! r = ricemath.cubiceos.alpha(2, struct('value', 0.2, 'std_dev', 0.01), struct('value', 0.9, 'std_dev', 0.6));
%! [msg, id] = lastwarn();
%! assert(id, 'ricemath:cubiceos:near_limit');
%! assert(~isempty(strfind(msg, 'tr')));
%! assert(isfinite(r.value));

%!test
%! % Given a corner of the PR78 switch, std_dev is u + s and the gradient is scaled.
%! lastwarn('');
%! r = ricemath.cubiceos.m_factor(3, struct('value', 0.491, 'std_dev', 0.5));
%! [~, id] = lastwarn();
%! assert(id, 'ricemath:cubiceos:near_limit');
%! assert(abs(r.gradient(1)) * 0.5, r.std_dev, 1e-12 * r.std_dev);

%!error <unavailable> ricemath.cubiceos.m_factor(3, struct('value', 0.491, 'std_dev', 0.01))

%!test
%! % Given an exact argument with a deviation, the call is refused.
%! ok = false;
%! try
%!   ricemath.cubiceos.m_factor(struct('value', 2, 'std_dev', 1), 0.2);
%! catch
%!   ok = true;
%! end
%! assert(ok);
