function test_replay(mode)
    % TEST_REPLAY Replay native Rust fixture rows through public wrappers.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 0
        mode = 'all';
    end
    path = getenv('RICEMATH_CUBIC_EOS_RESULTS');
    assert(~isempty(path), 'RICEMATH_CUBIC_EOS_RESULTS must name fixture_results.tsv');
    names = {'omega_a', 'omega_b', 'm_factor', 'alpha', 'pure_a', 'pure_da_dt', ...
             'pure_b', 'mixture_params', 'mixture_d2a_dt2', 'rachford_rice', ...
             'phase_compositions', 'residual_enthalpy', 'residual_entropy', ...
             'residual_gibbs', 'z_roots', 'z_phase', 'pressure', 'translated_volume', ...
             'ln_phi_shift', 'wilson_k', 'wilson_ln_k', 'wilson_pressure', ...
             'wilson_bubble_pressure', 'wilson_dew_pressure', 'wilson_bubble_temperature', ...
             'wilson_dew_temperature', 'wilson_vapor_fraction', 'wilson_flash', ...
             'ln_phi', 'tangent_plane_distance', 'stability_test', 'saturation_pressure', ...
             'saturation_z', 'saturation_temperature', 'bubble_pressure', ...
             'dew_pressure', 'pt_flash', 'mixture_check', 'reduced', 'pt_flash_stable'};
    skipped = {'version', 'functions', 'alpha_derivs', 'pure_a_derivs'};
    skipped = [skipped, {'pressure_alpha', 'z_alpha', 'ln_phi_alpha'}];
    skipped = [skipped, {'mixture_pressure_alpha', 'mixture_z_alpha'}];
    skipped = [skipped, {'mixture_ln_phi_alpha', 'ge_params', 'ge_ln_phi', 'kij_value'}];
    skipped = [skipped, {'ph_flash', 'ps_flash', 'critical_point', 'critical_point_from'}];
    skipped = [skipped, {'phase_envelope', 'phase_envelope_with_options', 'full_phase_envelope'}];
    bound = setdiff(ricemath.cubiceos.functions(), skipped);
    assert(sort(names), sort(bound), 'Replay catalog differs from bound functions');
    rows = replay_rows(path);
    seen = false(2, numel(names));
    kinds = false(2, 256);
    count = 0;
    differences = 0;
    ending = -1;
    for row = rows
        if strncmp(row{1}, 'END ', 4)
            assert(ending == -1, 'Duplicate END');
            ending = str2double(row{1}(5:end));
            continue
        end
        assert(ending == -1, 'Row after END');
        f = strsplit(row{1}, sprintf('\t'));
        assert(numel(f) == 8 && strcmp(f{1}, 'R'), 'Invalid R line');
        assert(any(strcmp(f{2}, {'f64', 'f32'})), 'Invalid precision');
        id = str2double(f{3});
        name = names{id + 1};
        narrow = strcmp(f{2}, 'f32');
        seen(1 + narrow, id + 1) = true;
        count = count + 1;
        code = str2double(f{7});
        kind = mod(code, 256);
        if strcmp(mode, 'errors')
            if code == 0 || kinds(1 + narrow, kind + 1)
                continue
            end
            kinds(1 + narrow, kind + 1) = true;
        end
        args = replay_args(id, unpack(f{5}, narrow));
        fun = ['ricemath.cubiceos.', name];
        try
            [r, err] = feval(fun, args{:});
            check_row(id, r, err, f, narrow);
            if strcmp(mode, 'errors')
                check_throw(fun, args, err);
            end
        catch failure
            differences = differences + 1;
            if differences <= 10
                fprintf('%s %s %s: %s\n', f{4}, f{2}, name, failure.message);
            end
        end
    end
    fprintf('MATLAB replay: %d R lines, %d differences (%s)\n', count, differences, mode);
    assert(count == ending, 'R count differs from END');
    seen(:, end) = stable_references();
    assert(all(seen(:)), 'Missing function or precision');
    assert(differences == 0, '%d fixture differences', differences);
end

function seen = stable_references()
    % STABLE_REFERENCES Cover the new wrapper using independent generated data.
    seen = false(2, 1);
    rows = strsplit(strtrim(fileread('tests/data/flash_stable.tsv')), '\n');
    for row = rows
        if ~strncmp(row{1}, sprintf('pt_flash_stable\t'), 16)
            continue
        end
        f = strsplit(row{1}, sprintf('\t'));
        narrow = strcmp(f{6}, '32');
        comps = struct('tc', stable_case(f{3}, 'tc', narrow), ...
                       'pc', stable_case(f{3}, 'pc', narrow), ...
                       'omega', stable_case(f{3}, 'omega', narrow));
        mix = struct('comps', comps, 'family', str2double(f{2}), ...
                     'kij', stable_case(f{3}, 'kij', narrow));
        feed = stable_case(f{3}, 'x', narrow);
        t = str2double(f{4});
        p = str2double(f{5});
        r = ricemath.cubiceos.pt_flash_stable(mix, feed, t, p);
        assert(double(r.out.phase), 2);
        actual = double([r.out.v; r.out.z_liquid; r.out.z_vapor; r.x; r.y]);
        epsilon = eps;
        if narrow
            epsilon = double(eps('single'));
            assert(isa(r.x, 'single'));
        end
        for column = [8, 9]
            expected = cellfun(@str2double, strsplit(f{column}, ','))';
            assert(numel(actual), numel(expected));
            assert(all(abs(actual - expected) <= ...
                       str2double(f{7}) * epsilon * abs(expected)));
        end
        [invalid, err] = ricemath.cubiceos.pt_flash_stable(mix, feed, 0, p);
        assert(isempty(invalid));
        assert(err.field, 't');
        seen(1 + narrow) = true;
    end
    assert(all(seen), 'Missing stable-flash precision');
end

function value = stable_case(id, field, narrow)
    % STABLE_CASE Read inputs in place; no property or reference values are copied.
    text = fileread('tests/fixtures/cases.tsv');
    pattern = ['(?m)^', id, '\t', field, '\t([^\n]+)'];
    match = regexp(text, pattern, 'tokens', 'once');
    assert(~isempty(match), 'Missing stable-flash case');
    value = [];
    if ~strcmp(match{1}, '-')
        value = cellfun(@str2double, strsplit(match{1}, ','))';
    end
    if narrow
        value = single(value);
    end
end

function rows = replay_rows(path)
    rows = strsplit(strtrim(fileread(path)), '\n');
    % The gate builds this producer; its extra mode covers C-only helper functions.
    [status, text] = system('target/debug/examples/fixture_results --matlab-extra');
    assert(status == 0, 'Native C helper reference producer failed');
    extra = strsplit(strtrim(text), '\n');
    assert(strcmp(extra{end}, 'END 4'), 'Wrong helper row count');
    count = str2double(rows{end}(5:end));
    rows = [rows(1:end - 1), extra(1:end - 1), {sprintf('END %d', count + 4)}];
end

function v = unpack(text, narrow)
    if strcmp(text, '-')
        v = [];
    else
        v = hex2num(char(strsplit(text, ',')));
    end
    if narrow
        v = single(v);
    end
end

function args = replay_args(id, v)
    if any(id == [9, 10, 17])
        n = double(v(1));
        args = [{v(2:n + 1), v(n + 2:2 * n + 1)}, num2cell(v(2 * n + 2:end)')];
    elseif any(id == [7, 8, 11:13, 16, 22:30, 34:37])
        args = mixture_args(id, v);
    elseif any(id == [4:6, 19:21, 31:33])
        offset = double(any(id == [4:6, 31:33]));
        c = struct('tc', v(1 + offset), 'pc', v(2 + offset), 'omega', v(3 + offset));
        args = [num2cell(v(1:offset)'), {c}, num2cell(v(4 + offset:end)')];
    elseif id == 38
        args = {struct('a', v(1), 'b', v(2), 'da_dt', v(3)), v(4), v(5)};
    else
        args = num2cell(v');
    end
end

function args = mixture_args(id, v)
    mixed = ~any(id == 22:27);
    start = 1 + mixed;
    n = double(v(start));
    c = reshape(v(start + 1:start + 3 * n), 3, n);
    comps = struct('tc', c(1, :)', 'pc', c(2, :)', 'omega', c(3, :)');
    next = start + 3 * n + 1;
    head = comps;
    if mixed
        count = double(v(next));
        head = struct('comps', comps, 'kij', v(next + 1:next + count), 'family', v(1));
        next = next + count + 1;
    end
    if id == 37
        args = {head};
        return
    end
    args = {head, v(next:next + n - 1)};
    next = next + n;
    if id == 29
        args{end + 1} = v(next:next + n - 1);
        next = next + n;
    end
    args = [args, num2cell(v(next:end)')];
end

function v = replay_values(id, r)
    switch id
        case 7
            v = [r.a; r.b; r.da_dt];
        case 10
            v = [r.x; r.y];
        case 38
            v = [r.a; r.b];
        case 14
            v = [r.count; r.z(:)];
        case 26
            v = r.out;
        case 27
            v = [r.out; r.x; r.y];
        case 30
            v = [r.tm; r.out];
        case 34
            v = [r.out; r.y];
        case 35
            v = [r.out; r.x];
        case 36
            s = r.out;
            v = [s.phase; s.v; s.z_liquid; s.z_vapor; s.iterations; r.x; r.y];
        otherwise
            v = r;
    end
end

function check_row(id, r, err, f, narrow)
    code = str2double(f{7});
    if code == 0
        assert(isempty(err), 'Unexpected C error');
        v = double(replay_values(id, r));
        want = unpack(f{6}, false);
        assert(typecast(v(:), 'uint64'), typecast(want(:), 'uint64'));
    else
        assert(isempty(r) && isstruct(err), 'Missing C error');
        % Numbered Rust calls omit C length arguments. Restore those positions exactly.
        position = floor(code / 256);
        positions = c_positions(id);
        if position > 0
            code = mod(code, 256) + 256 * positions(position);
        end
        assert(err.status, code);
        field = err.field;
        if isempty(field)
            field = '-';
        end
        assert(field, f{8});
        assert(~isempty(err.reason));
        assert(sort(fieldnames(err)), sort({'status'; 'kind_name'; 'field'; 'reason'; 'message'}));
        assert(isempty(unpack(f{6}, narrow)));
    end
end

function p = c_positions(id)
    if any(id == [9, 10, 17])
        p = [1, 3, 5, 6, 8];
    elseif any(id == 22:27)
        p = [1, 3, 5, 6, 7, 9, 11];
    elseif id == 29
        p = [1, 2, 4, 6, 7, 8];
    elseif any(id == [7, 8, 11:13, 16, 28, 30, 34:36])
        p = [1, 2, 4, 5, 6, 7, 9];
    else
        p = 1:8;
    end
end

function check_throw(fun, args, expected)
    try
        feval(fun, args{:});
        error('expected:failure', 'Missing throwing error');
    catch err
        assert(err.identifier, ['ricemath:cubiceos:', expected.kind_name]);
        assert(err.message, expected.message);
    end
end

%!test
%! % Given the results file, every R row must reproduce native bits and errors.
%! test_replay();
%!test
%! % Given no results path, replay must fail with the variable name.
%! saved = getenv('RICEMATH_CUBIC_EOS_RESULTS');
%! unwind_protect
%!     setenv('RICEMATH_CUBIC_EOS_RESULTS', '');
%!     fail('test_replay()', 'RICEMATH_CUBIC_EOS_RESULTS');
%! unwind_protect_cleanup
%!     setenv('RICEMATH_CUBIC_EOS_RESULTS', saved);
%! end_unwind_protect
