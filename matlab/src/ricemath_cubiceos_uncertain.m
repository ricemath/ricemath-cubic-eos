function [out, err] = ricemath_cubiceos_uncertain(name, args, outputs)
    % RICEMATH_CUBICEOS_UNCERTAIN Propagate scalar measured structs through the C library.
    % Usage: out = ricemath_cubiceos_uncertain(name, args, outputs)
    % Inputs: function name, a cell of numbers or structs with value and std_dev, output count.
    % Outputs: struct with value, std_dev, gradient, unavailable, note and inputs.
    % Errors: invalid_input for struct arrays, bad_std_dev for a bad deviation, C kinds otherwise.
    % Warnings: ricemath:cubiceos:near_limit with the input name.
    % Copyright (c) 2026 Kevin J. Rice
    count = numel(args);
    values = zeros(1, count);
    devs = zeros(1, count);
    narrow = false;
    for i = 1:count
        [values(i), devs(i), single_input] = split_measured(args{i});
        narrow = narrow || single_input;
    end
    if narrow
        values = single(values);
        devs = single(devs);
    end
    [out, err] = ricemath_cubiceos_mex(['u:', name], values, devs);
    if ~isempty(err)
        out = [];
        err = describe(err);
        if outputs < 2
            error(['ricemath:cubiceos:', err.kind_name], '%s', err.message);
        end
        return
    end
    warn_near_limit(out);
end

function [value, dev, narrow] = split_measured(arg)
    % Return the value and deviation of one plain number or measured struct.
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
    if ~is_real_scalar(dev) || ~isfinite(dev) || dev < 0
        error('ricemath:cubiceos:bad_std_dev', ...
              'std_dev must be a finite real scalar and not negative');
    end
    if ~is_real_scalar(arg)
        error('ricemath:cubiceos:invalid_input', ...
              'Measured calls need real scalar values, not arrays');
    end
    narrow = isa(arg, 'single') || isa(dev, 'single');
    value = double(arg);
    dev = double(dev);
end

function ok = is_real_scalar(x)
    ok = isnumeric(x) && isreal(x) && isscalar(x) && ~issparse(x);
end

function err = describe(err)
    % Name the extra uncertainty kinds and build the message of a C error.
    extra = {'bad_std_dev', 'bad_correlation', 'unavailable'};
    kind = mod(err.status, 256);
    if strcmp(err.kind_name, 'unknown') && kind >= 7 && kind <= 9
        err.kind_name = extra{kind - 6};
    end
    words = strrep(err.kind_name, '_', ' ');
    if strcmp(err.kind_name, 'invalid_input')
        words = [words, ' ', err.field];
    end
    err.message = [words, ': ', err.reason];
end

function warn_near_limit(out)
    % Issue one near_limit warning for each output that has the note.
    for j = 1:numel(out.note)
        if mod(out.note(j), 256) == 1
            position = floor(out.note(j) / 256);
            warning('ricemath:cubiceos:near_limit', ...
                    'near_limit: input %s is within two standard deviations of a limit', ...
                    out.inputs{position});
        end
    end
end
