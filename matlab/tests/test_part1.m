function test_part1()
    % TEST_PART1 Exercise the generated scalar interface and gateway checks.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given scalar calls from three modules, compare bits from one Rust fixture_results run.
%! rows = strsplit(strtrim(fileread(getenv('RICEMATH_CUBIC_EOS_RESULTS'))), '\n');
%! names = {'omega_a', 'z_phase', 'wilson_pressure'};
%! ids = [0, 15, 21];
%! for precision = {'f64', 'f32'}
%! for k = 1:numel(names)
%!     prefix = sprintf('R\t%s\t%d\t', precision{1}, ids(k));
%!     row = rows{find(cellfun(@(s) strncmp(s, prefix, length(prefix)), rows), 1)};
%!     cols = strsplit(row, sprintf('\t'));
%!     args = strsplit(cols{5}, ',');
%!     values = cellfun(@(s) hex2num(s), args);
%!     narrow = strcmp(precision{1}, 'f32');
%!     if narrow, values = single(values); end
%!     if k == 3
%!         comp = struct('tc', values(1), 'pc', values(2), 'omega', values(3));
%!         callargs = {comp, values(4)};
%!     else
%!         callargs = num2cell(values);
%!     end
%!     result = feval(['ricemath.cubiceos.', names{k}], callargs{:});
%!     expected = hex2num(cols{6});
%!     if narrow
%!         assert(isa(result, 'single'));
%!         assert(typecast(result, 'uint32'), typecast(single(expected), 'uint32'));
%!     else
%!         assert(isa(result, 'double'));
%!         assert(typecast(result, 'uint64'), typecast(expected, 'uint64'));
%!     end
%! end
%! end
%!test
%! y = ricemath.cubiceos.alpha(2, [0.1; 0.2], [0.8, 1, 1.2]);
%! assert(size(y), [2, 3]);
%! assert(y(2, 3), ricemath.cubiceos.alpha(2, 0.2, 1.2));
%! assert(isa(ricemath.cubiceos.alpha(2, single(0.1), 1), 'single'));
%! try
%!     ricemath.cubiceos.alpha(2, 0.1, -1);
%!     error('expected:failure', 'Invalid input was accepted');
%! catch err
%!     assert(err.identifier, 'ricemath:cubiceos:invalid_input');
%!     assert(~isempty(err.message));
%! end
%!test
%! manifest = fileread('Cargo.toml');
%! version = regexp(manifest, 'version = "([^"]+)"', 'tokens', 'once');
%! assert(ricemath.cubiceos.version(), version{1});
%! [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! names = strsplit(strtrim(names));
%! for name = names
%!     assert(exist(fullfile('matlab/generated/+ricemath/+cubiceos', ...
%!                           [name{1}, '.m']), 'file'), 2);
%! end
%! assert(sort(ricemath_cubiceos_mex('functions')), sort(names));
%!test
%! roots = ricemath.cubiceos.z_roots(2, single(0.2), single(0.03));
%! assert(sort(fieldnames(roots)), {'count'; 'z'});
%! assert(isa(roots.z, 'single'));
%! assert(roots.count >= 1 && roots.count <= 3);
%! assert(size(ricemath.cubiceos.omega_a(zeros(2, 1, 3))), [2, 1, 3]);
%! assert(size(ricemath.cubiceos.alpha(2, zeros(0, 3), 1)), [0, 3]);
%!test
%! direct = ricemath_cubiceos_mex('ln_phi_shift', -zeros(1), 300, 1e5);
%! wrapped = ricemath.cubiceos.ln_phi_shift(-zeros(1), 300, 1e5);
%! assert(typecast(wrapped, 'uint64'), typecast(direct{1}, 'uint64'));
%!test
%! % Given malformed arrays or enums, both entry paths report the C namespace identifier.
%! calls = {@() ricemath.cubiceos.alpha(2, zeros(2, 3), zeros(3, 2)), ...
%!          @() ricemath.cubiceos.omega_a(0.5), ...
%!          @() ricemath_cubiceos_mex('omega_a', sparse(2)), ...
%!          @() ricemath_cubiceos_mex('omega_a', 2 + 1i), ...
%!          @() ricemath_cubiceos_mex('omega_a'), ...
%!          @() ricemath_cubiceos_mex('unknown')};
%! for call = calls
%!     try
%!         call{1}();
%!         error('expected:failure', 'Invalid input was accepted');
%!     catch err
%!         assert(err.identifier, 'ricemath:cubiceos:invalid_input');
%!     end
%! end
