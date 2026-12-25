function test_energy()
    % TEST_ENERGY Check the PH and PS flash, critical point and envelope against the reference data.
    % Copyright (c) 2026 Kevin J. Rice
end

%!function rows = data_rows(name)
%!    text = fileread(fullfile('tests', 'data', name));
%!    lines = strsplit(text, "\n");
%!    rows = {};
%!    for k = 1:numel(lines)
%!        if ~isempty(lines{k}) && lines{k}(1) ~= '#'
%!            rows{end + 1} = strsplit(lines{k}, "\t");
%!        end
%!    end
%!endfunction

%!function [mix, z] = case_mixture(code, family, narrow)
%!    % The case file holds the test components; it is read in place.
%!    text = fileread(fullfile('tests', 'fixtures', 'cases.tsv'));
%!    lines = strsplit(text, "\n");
%!    mix.kij = [];
%!    for k = 1:numel(lines)
%!        f = strsplit(lines{k}, "\t");
%!        if numel(f) ~= 3 || ~strcmp(f{1}, sprintf('%d', code))
%!            continue
%!        end
%!        if strcmp(f{2}, 'tc'), mix.comps.tc = str2double(strsplit(f{3}, ','));
%!        elseif strcmp(f{2}, 'pc'), mix.comps.pc = str2double(strsplit(f{3}, ','));
%!        elseif strcmp(f{2}, 'omega'), mix.comps.omega = str2double(strsplit(f{3}, ','));
%!        elseif strcmp(f{2}, 'kij') && ~strcmp(f{3}, '-')
%!            mix.kij = str2double(strsplit(f{3}, ','));
%!        elseif strcmp(f{2}, 'x'), z = str2double(strsplit(f{3}, ','));
%!        end
%!    end
%!    mix.family = family;
%!    if narrow
%!        mix.comps.tc = single(mix.comps.tc); mix.comps.pc = single(mix.comps.pc);
%!        mix.comps.omega = single(mix.comps.omega); mix.kij = single(mix.kij);
%!        z = single(z);
%!    end
%!endfunction

%!function close_to(got, want, relative, absolute)
%!    assert(all(abs(double(got(:)) - want(:)) <= absolute + relative * abs(want(:))), ...
%!           'value differs from the reference data');
%!endfunction

%!function check_flash(file, relative, absolute, narrow)
%!    rows = data_rows(file);
%!    count = 0;
%!    for k = 2:numel(rows)
%!        f = rows{k};
%!        num = @(i) str2double(f{i});
%!        [mix, z] = case_mixture(num(3), num(2), narrow);
%!        n = numel(z);
%!        coeff = reshape([30 + 5 * (0:n - 1); 0.01 * ones(1, n); 0.00001 * ones(1, n)], 1, []);
%!        ref = reshape([300 * ones(1, n); 1e5 * ones(1, n); 100 * (0:n - 1); 0:n - 1], 1, []);
%!        args = {num(6), num(7), num(5) * 0.95, num(5) * 1.05};
%!        if narrow
%!            coeff = single(coeff); ref = single(ref);
%!            args = cellfun(@single, args, 'UniformOutput', false);
%!        end
%!        if strcmp(f{1}, 'ph_flash')
%!            r = ricemath.cubiceos.ph_flash(mix, z, coeff, ref, args{:});
%!        else
%!            r = ricemath.cubiceos.ps_flash(mix, z, coeff, ref, args{:});
%!        end
%!        close_to(r.t, num(5), relative, absolute);
%!        close_to(r.v, num(9), relative, absolute);
%!        close_to(r.z_liquid, num(10), relative, absolute);
%!        close_to(r.z_vapor, num(11), relative, absolute);
%!        close_to(r.x, str2double(strsplit(f{12}, '~')), relative, absolute);
%!        close_to(r.y, str2double(strsplit(f{13}, '~')), relative, absolute);
%!        count = count + 1;
%!    end
%!    assert(count, 64);
%!endfunction

%!test
%! % Given the f64 reference data, when ph_flash and ps_flash run, then they agree at 2e-8.
%! check_flash('flash_energy.tsv', 2e-8, 1e-8, false);

%!test
%! % Given the f32 reference data, when ph_flash and ps_flash run in single,
%! % then they agree at 3e-3.
%! check_flash('flash_energy_f32.tsv', 3e-3, 3e-4, true);

%!test
%! % Given the critical reference data, when critical_point and
%! % critical_point_from run, then they agree at 1e-5.
%! rows = data_rows('critical_replay.tsv');
%! count = 0;
%! for k = 1:numel(rows)
%!     f = rows{k};
%!     if ~any(strcmp(f{1}, {'critical_point', 'critical_point_from'}))
%!         continue
%!     end
%!     num = @(i) str2double(f{i});
%!     [mix, z] = case_mixture(num(3), num(2), false);
%!     if strcmp(f{1}, 'critical_point')
%!         r = ricemath.cubiceos.critical_point(mix, z);
%!     else
%!         r = ricemath.cubiceos.critical_point_from(mix, z, num(4) * 1.01, num(6) * 1.01);
%!     end
%!     close_to([r.t r.p r.v], [num(4) num(5) num(6)], 1e-5, 0);
%!     count = count + 1;
%! end
%! assert(count, 12);

%!test
%! % Given the envelope reference data, when phase_envelope and
%! % phase_envelope_with_options run, then they agree.
%! rows = data_rows('envelope.tsv');
%! checked = 0;
%! for k = 1:numel(rows)
%!     f = rows{k};
%!     if ~any(strcmp(f{1}, {'phase_envelope', 'phase_envelope_with_options'})) ...
%!             || ~strcmp(f{5}, '64')
%!         continue
%!     end
%!     branch = str2double(f{4});
%!     [mix, z] = case_mixture(2, str2double(f{2}), false);
%!     if strcmp(f{1}, 'phase_envelope')
%!         e = ricemath.cubiceos.phase_envelope(mix, z, 180, 8);
%!     else
%!         e = ricemath.cubiceos.phase_envelope_with_options(mix, z, 180, branch, 1 / 32, 8);
%!     end
%!     i = str2double(f{6}) + 1;
%!     want = str2double(strsplit(f{8}, ','));
%!     close_to([e.points(i, 1:2) e.incipient(i, :)], want, 32768 * eps, 0);
%!     checked = checked + 1;
%! end
%! assert(checked, 72);

%!test
%! % Given a joined envelope, when full_phase_envelope runs,
%! % then its critical point is the critical_point result.
%! [mix, z] = case_mixture(2, 2, false);
%! f = ricemath.cubiceos.full_phase_envelope(mix, z, 250, 1 / 32, 400);
%! c = ricemath.cubiceos.critical_point(mix, z);
%! close_to(f.critical, [c.t c.p c.v], 1e-5, 0);
%! assert(f.points(f.critical_index, 1), f.critical(1));
%! assert(f.max_temperature(1) >= max(f.points(:, 1)) - eps(f.max_temperature(1)));

%!test
%! % Given an invalid input, when a function is called,
%! % then the usual error is raised and Octave goes on.
%! [mix, z] = case_mixture(2, 2, false);
%! try
%!     ricemath.cubiceos.phase_envelope(mix, z, -1, 8);
%!     error('expected:failure', 'Invalid input was accepted');
%! catch err
%!     assert(err.identifier, 'ricemath:cubiceos:invalid_input');
%! end
%! [r, err] = ricemath.cubiceos.critical_point(mix, [0 0]);
%! assert(isempty(r));
%! assert(err.kind_name, 'invalid_input');
%! [r, err] = ricemath.cubiceos.ph_flash(mix, z, [30 0.01 1e-5], [300 1e5 0 0], 1e5, 1, 250, 400);
%! assert(isempty(r));
%! assert(err.kind_name, 'invalid_input');
%! try
%!     ricemath.cubiceos.phase_envelope(mix, z, 180, 0);
%!     error('expected:failure', 'Invalid input was accepted');
%! catch err
%!     assert(err.identifier, 'ricemath:cubiceos:invalid_input');
%! end
