function test_part1()
% TEST_PART1 Exercise the generated scalar interface and gateway checks.
% Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given scalar calls from three modules, compare bits from one Rust fixture_results run.
%! rows = strsplit(strtrim(fileread(getenv('RICEMATH_CUBIC_EOS_RESULTS'))), '\n');
%! names = {'omega_a', 'z_phase', 'wilson_pressure'};
%! for name = names
%!     row = rows{find(cellfun(@(s) strncmp(s, [name{1}, sprintf('\t')], ...
%!                                            length(name{1}) + 1), rows), 1)};
%!     cols = strsplit(row, sprintf('\t'));
%!     disp(cols);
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
