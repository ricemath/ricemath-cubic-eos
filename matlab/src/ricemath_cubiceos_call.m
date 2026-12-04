function out = ricemath_cubiceos_call(name, args)
    % RICEMATH_CUBICEOS_CALL Broadcast numeric inputs before entering the C gateway.
    % Usage: out = ricemath_cubiceos_call(name, args)
    % Inputs: function name and a cell of real numeric arrays in SI units.
    % Outputs: numeric array or struct array, with broadcast input shape.
    % Errors: ricemath:cubiceos:invalid_input for invalid arrays or incompatible shapes.
    % Copyright (c) 2026 Kevin J. Rice
    narrow = any(cellfun(@(x) isa(x, 'single'), args));
    shape = 0;
    for i = 1:numel(args)
        if ~isnumeric(args{i}) || ~isreal(args{i}) || issparse(args{i})
            error('ricemath:cubiceos:invalid_input', 'Expected full real numeric inputs');
        end
        if narrow
            args{i} = single(args{i});
        else
            args{i} = double(args{i});
        end
        try
            shape = bsxfun(@plus, shape, zeros(size(args{i})));
        catch
            error('ricemath:cubiceos:invalid_input', 'Incompatible broadcast shapes');
        end
    end
    for i = 1:numel(args)
        args{i} = bsxfun(@times, args{i}, ones(size(shape), class(args{i})));
    end
    cells = ricemath_cubiceos_mex(name, args{:});
    if isempty(cells)
        out = zeros(size(cells), class(args{1}));
    else
        out = cell2mat(cells);
    end
end
