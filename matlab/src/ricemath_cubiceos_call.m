function [out, err] = ricemath_cubiceos_call(name, args, sliced)
    % RICEMATH_CUBICEOS_CALL Broadcast numeric inputs before entering the C gateway.
    % Usage: out = ricemath_cubiceos_call(name, args)
    % Inputs: function name and a cell of real numeric arrays in SI units.
    % Outputs: result with broadcast input shape; optional err holds C status and details.
    % Errors: ricemath:cubiceos:invalid_input for invalid arrays or incompatible shapes.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin < 3
        sliced = false;
    end
    narrow = any(cellfun(@(x) isa(x, 'single'), args));
    shape = 0;
    original = args;
    for i = 1:numel(args)
        if ~full_real(args{i})
            if has_measured(original, sliced)
                [out, err] = ricemath_cubiceos_uncertain(name, original, nargout);
                return
            end
            error('ricemath:cubiceos:invalid_input', 'Expected full real numeric inputs');
        end
        if narrow
            args{i} = single(args{i});
        else
            args{i} = double(args{i});
        end
        if sliced
            continue
        end
        try
            shape = bsxfun(@plus, shape, zeros(size(args{i})));
        catch
            error('ricemath:cubiceos:invalid_input', 'Incompatible broadcast shapes');
        end
    end
    if sliced
        [out, err] = ricemath_cubiceos_mex(name, args{:});
    else
        for i = 1:numel(args)
            args{i} = bsxfun(@times, args{i}, ones(size(shape), class(args{i})));
        end
        [cells, err] = ricemath_cubiceos_mex(name, args{:});
        if ~isempty(err)
            out = [];
        elseif isempty(cells)
            out = zeros(size(cells), class(args{1}));
        else
            out = cell2mat(cells);
        end
    end
    if ~isempty(err)
        err.message = error_message(err);
        if nargout < 2
            error(['ricemath:cubiceos:', err.kind_name], '%s', err.message);
        end
    end
end

function ok = full_real(x)
    ok = isnumeric(x) && isreal(x) && ~issparse(x);
end

function found = has_measured(args, sliced)
    % Look for a struct only after the plain path found a value that is not a number.
    found = ~sliced && any(cellfun(@isstruct, args));
end

function message = error_message(err)
    words = strrep(err.kind_name, '_', ' ');
    if strcmp(err.kind_name, 'invalid_input')
        words = [words, ' ', err.field];
    end
    message = [words, ': ', err.reason];
end
