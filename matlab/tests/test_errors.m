function test_errors()
    % TEST_ERRORS Check the public throwing and two-output error forms.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given invalid temperature, the two-output form returns the C status and detail.
%! [r, err] = ricemath.cubiceos.alpha(2, 0.1, -1);
%! assert(isempty(r));
%! assert(err.status, 769);
%! assert(err.kind_name, 'invalid_input');
%! assert(err.field, 'tr');
%! assert(err.reason, 'must be finite and greater than 0');
%! assert(err.message, 'invalid input tr: must be finite and greater than 0');

%!test
%! % Given invalid temperature, the single-output form throws the Rust Display text.
%! try
%!     r = ricemath.cubiceos.alpha(2, 0.1, -1);
%!     error('expected:failure', 'Invalid input was accepted');
%! catch err
%!     assert(err.identifier, 'ricemath:cubiceos:invalid_input');
%!     assert(err.message, 'invalid input tr: must be finite and greater than 0');
%! end

%!test
%! % Given success, the optional error is empty and broadcasting keeps its shape.
%! [r, err] = ricemath.cubiceos.alpha(2, 0.1, [1, 1]);
%! assert(r, [1, 1]);
%! assert(isempty(err));

%!test
%! % Given a later broadcast error, no partial result escapes.
%! [r, err] = ricemath.cubiceos.alpha(2, 0.1, [1, -1]);
%! assert(isempty(r));
%! assert(err.status, 769);
%! assert(~isfield(err, 'expected'));
%! assert(~isfield(err, 'found_value'));

%!test
%! % Given each fixture error kind in each precision, both forms preserve its details.
%! test_replay('errors');
