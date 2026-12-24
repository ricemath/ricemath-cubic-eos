function [out, err] = ricemath_cubiceos_uncertain(name, args)
    % RICEMATH_CUBICEOS_UNCERTAIN Propagate scalar measured structs through the C library.
    % Usage: out = ricemath_cubiceos_uncertain(name, args)
    % Inputs: function name and a cell of plain numbers or structs with value and std_dev.
    % Outputs: struct with value, std_dev, gradient, unavailable, note and inputs.
    % Errors: invalid_input for struct arrays, bad_std_dev for a bad deviation, C kinds otherwise.
    % Warnings: ricemath:cubiceos:near_limit with the input name.
    % Copyright (c) 2026 Kevin J. Rice
    count = numel(args);
    values = zeros(1, count);
    devs = zeros(1, count);
    narrow = false;
    for i = 1:count
        arg = args{i};
        dev = 0;
        if isstruct(arg)
            if ~isscalar(arg)
                error('ricemath:cubiceos:invalid_input', ...
                      'A measured input must be a scalar struct, not a struct array');
            end
            if ~isfield(arg, 'value') || ~isfield(arg, 'std_dev')
                error('ricemath:cubiceos:invalid_input', ...
                      'A measured input needs the fields value and std_dev');
            end
            dev = arg.std_dev;
            arg = arg.value;
        end
        if ~isnumeric(dev) || ~isreal(dev) || ~isscalar(dev) || issparse(dev)
            error('ricemath:cubiceos:bad_std_dev', 'std_dev must be a real scalar number');
        end
        if ~isnumeric(arg) || ~isreal(arg) || ~isscalar(arg) || issparse(arg)
            error('ricemath:cubiceos:invalid_input', ...
                  'Measured calls need real scalar values, not arrays');
        end
        if ~isfinite(dev) || dev < 0
            error('ricemath:cubiceos:bad_std_dev', 'std_dev must be finite and not negative');
        end
        narrow = narrow || isa(arg, 'single') || isa(dev, 'single');
        values(i) = double(arg);
        devs(i) = double(dev);
    end
    if narrow
        values = single(values);
        devs = single(devs);
    end
    [out, err] = ricemath_cubiceos_mex(['u:', name], values, devs);
    if ~isempty(err)
        out = [];
        extra = {'bad_std_dev', 'bad_correlation', 'unavailable'};
        if strcmp(err.kind_name, 'unknown') && any(mod(err.status, 256) == 7:9)
            err.kind_name = extra{mod(err.status, 256) - 6};
        end
        words = strrep(err.kind_name, '_', ' ');
        if strcmp(err.kind_name, 'invalid_input')
            words = [words, ' ', err.field];
        end
        err.message = [words, ': ', err.reason];
        if nargout < 2
            error(['ricemath:cubiceos:', err.kind_name], '%s', err.message);
        end
        return
    end
    for j = 1:numel(out.note)
        if mod(out.note(j), 256) == 1
            position = floor(out.note(j) / 256);
            warning('ricemath:cubiceos:near_limit', ...
                    'near_limit: input %s is within two standard deviations of a limit', ...
                    out.inputs{position});
        end
    end
end
