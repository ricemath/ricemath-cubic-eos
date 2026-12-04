function test_shapes()
    % TEST_SHAPES Check slice wrappers against one native Rust fixture_results run.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function args = shape_args(id, v)
%! if any(id == [9, 10, 17])
%!     n = double(v(1));
%!     args = {v(2:n + 1)', v(n + 2:2 * n + 1)};
%!     args = [args, num2cell(v(2 * n + 2:end)')];
%!     return
%! end
%! mixed = ~any(id == 22:27);
%! start = 1 + mixed;
%! n = double(v(start));
%! c = reshape(v(start + 1:start + 3 * n), 3, n);
%! comps = struct('tc', c(1, :), 'pc', c(2, :)', 'omega', c(3, :));
%! next = start + 3 * n + 1;
%! if mixed
%!     count = double(v(next));
%!     head = struct('comps', comps, 'kij', v(next + 1:next + count), 'family', v(1));
%!     next = next + count + 1;
%! else
%!     head = comps;
%! end
%! args = {head, v(next:next + n - 1)'};
%! next = next + n;
%! if id == 29
%!     args{end + 1} = v(next:next + n - 1);
%!     next = next + n;
%! end
%! args = [args, num2cell(v(next:end)')];
%!endfunction

%!function v = shape_values(id, r)
%! switch id
%!     case 7
%!         v = [r.a; r.b; r.da_dt];
%!     case 10
%!         v = [r.x; r.y];
%!     case 26
%!         v = r.out;
%!     case 27
%!         v = [r.out; r.x; r.y];
%!     case 30
%!         v = [r.tm; r.out];
%!     case 34
%!         v = [r.out; r.y];
%!     case 35
%!         v = [r.out; r.x];
%!     case 36
%!         f = r.out;
%!         v = [f.phase; f.v; f.z_liquid; f.z_vapor; f.iterations; r.x; r.y];
%!     otherwise
%!         v = r;
%! end
%!endfunction

%!test
%! % Given each slice wrapper, a valid call must reproduce native Rust result bits.
%! names = {'mixture_params', 'mixture_d2a_dt2', 'rachford_rice', ...
%!          'phase_compositions', 'residual_enthalpy', 'residual_entropy', ...
%!          'residual_gibbs', 'pressure', 'translated_volume', ...
%!          'wilson_bubble_pressure', 'wilson_dew_pressure', ...
%!          'wilson_bubble_temperature', 'wilson_dew_temperature', ...
%!          'wilson_vapor_fraction', 'wilson_flash', 'ln_phi', ...
%!          'tangent_plane_distance', 'stability_test', ...
%!          'bubble_pressure', 'dew_pressure', 'pt_flash'};
%! for name = names
%!     assert(exist(fullfile('matlab/generated/+ricemath/+cubiceos', ...
%!                           [name{1}, '.m']), 'file'), 2);
%! end
%! ids = [7, 8, 9, 10, 11, 12, 13, 16, 17, 22, 23, 24, 25, 26, 27, ...
%!        28, 29, 30, 34, 35, 36];
%! % Expected bits come from one Rust fixture_results run, produced by the gate.
%! rows = strsplit(strtrim(fileread(getenv('RICEMATH_CUBIC_EOS_RESULTS'))), '\n');
%! for precision = {'f64', 'f32'}
%! for j = 1:numel(ids)
%!     prefix = sprintf('R\t%s\t%d\t', precision{1}, ids(j));
%!     candidates = rows(cellfun(@(s) strncmp(s, prefix, length(prefix)), rows));
%!     found = false;
%!     for row = candidates
%!         cols = strsplit(row{1}, sprintf('\t'));
%!         if strcmp(cols{7}, '0'), found = true; break; end
%!     end
%!     assert(found);
%!     values = hex2num(char(strsplit(cols{5}, ',')));
%!     expected = hex2num(char(strsplit(cols{6}, ',')));
%!     narrow = strcmp(precision{1}, 'f32');
%!     if narrow, values = single(values); expected = single(expected); end
%!     args = shape_args(ids(j), values);
%!     result = feval(['ricemath.cubiceos.', names{j}], args{:});
%!     if any(ids(j) == [26, 27])
%!         c = args{1};
%!         c.tc = c.tc(:); c.pc = c.pc(:); c.omega = c.omega(:);
%!         k = ricemath.cubiceos.wilson_k(c, args{3}, args{4});
%!         assert(result.k, k);
%!     end
%!     actual = shape_values(ids(j), result);
%!     assert(class(actual), class(expected));
%!     if narrow, bits = 'uint32'; else, bits = 'uint64'; end
%!     assert(typecast(actual(:), bits), typecast(expected(:), bits));
%!     if isstruct(result)
%!         for field = fieldnames(result)'
%!             value = result.(field{1});
%!             if isnumeric(value), assert(columns(value), 1); end
%!         end
%!     else
%!         assert(columns(result), 1);
%!     end
%!     % Given a wrong feed length, every new wrapper reports the C identifier.
%!     bad = args;
%!     if any(ids(j) == [9, 10, 17]), feed = 1; else, feed = 2; end
%!     bad{feed} = [];
%!     try
%!         feval(['ricemath.cubiceos.', names{j}], bad{:});
%!         error('expected:failure', 'Invalid length was accepted');
%!     catch err
%!         assert(err.identifier, 'ricemath:cubiceos:invalid_input');
%!     end
%! end
%! end

%!test
%! % Given empty interactions, vector orientations do not change the C result bits.
%! comps = struct('tc', [190.6, 305.3], 'pc', [4.6e6; 4.88e6], 'omega', [0.011, 0.099]);
%! mixture = struct('comps', comps, 'kij', [], 'family', 2);
%! assert(isempty(ricemath.cubiceos.mixture_check(mixture)));
%! a = ricemath.cubiceos.mixture_params(mixture, [0.4, 0.6], 250);
%! b = ricemath.cubiceos.mixture_params(mixture, [0.4; 0.6], 250);
%! assert(a, b);
%! limit = mixture;
%! for field = {'tc', 'pc', 'omega'}
%!     limit.comps.(field{1}) = repmat(comps.(field{1})(1), 1, 64);
%! end
%! assert(isempty(ricemath.cubiceos.mixture_check(limit)));
%! oversized = limit;
%! oversized.comps.tc(end + 1) = comps.tc(1);
%! unequal = mixture;
%! unequal.comps.pc = comps.pc(1);
%! calls = {@() ricemath.cubiceos.mixture_check(oversized), ...
%!          @() ricemath.cubiceos.mixture_check(unequal), ...
%!          @() ricemath.cubiceos.rachford_rice(ones(2), ones(4, 1)), ...
%!          @() ricemath.cubiceos.translated_volume([], [], 1), ...
%!          @() ricemath.cubiceos.mixture_params(mixture, [0.4, 0.6], [250, 260]), ...
%!          @() ricemath_cubiceos_mex('rachford_rice', sparse([0.4, 0.6]), [2, 0.5]), ...
%!          @() ricemath_cubiceos_mex('rachford_rice', [0.4, 0.6], single([2, 0.5]))};
%! for call = calls
%!     try
%!         call{1}();
%!         error('expected:failure', 'Invalid input was accepted');
%!     catch err
%!         assert(err.identifier, 'ricemath:cubiceos:invalid_input');
%!     end
%! end
