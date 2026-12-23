function test_alpha_ref()
    % TEST_ALPHA_REF Replay the alpha reference rows of tests/data/alpha.tsv for single components.
    % Copyright (c) 2026 Kevin J. Rice
    rows = strsplit(strtrim(fileread('tests/data/alpha.tsv')), "\n");
    forms = struct('rk', 0, 'twu', 1, 'mc', 2);
    families = struct('Srk', 1, 'Pr', 2);
    names = {'alpha_derivs', 'pure_a_derivs', 'pressure_alpha', 'z_alpha', 'ln_phi_alpha'};
    checked = 0;
    for row = rows
        if isempty(row{1}) || row{1}(1) == '#'
            continue
        end
        c = strsplit(row{1}, "\t");
        if numel(c) ~= 14 || ~any(strcmp(c{1}, names))
            continue
        end
        p = [str2double(c{4}), str2double(c{5}), str2double(c{6})];
        comp = cellfun(@str2double, strsplit(c{7}, ':'));
        t = str2double(c{10});
        arg = str2double(c{11});
        idx = str2double(c{13}) + 1;
        want = str2double(c{14});
        fam = families.(c{2});
        form = forms.(c{3});
        phase = double(strcmp(c{12}, 'Vapor'));
        switch c{1}
            case 'alpha_derivs'
                out = ricemath.cubiceos.alpha_derivs(form, p(1), p(2), p(3), comp(1), t);
            case 'pure_a_derivs'
                out = ricemath.cubiceos.pure_a_derivs(fam, form, p(1), p(2), p(3), comp(1), comp(2), comp(3), t);
            case 'pressure_alpha'
                out = ricemath.cubiceos.pressure_alpha(fam, form, p(1), p(2), p(3), comp(1), comp(2), comp(3), t, arg);
            case 'z_alpha'
                out = ricemath.cubiceos.z_alpha(fam, form, p(1), p(2), p(3), comp(1), comp(2), comp(3), t, arg, phase);
            otherwise
                out = ricemath.cubiceos.ln_phi_alpha(fam, form, p(1), p(2), p(3), comp(1), comp(2), comp(3), t, arg, phase);
        end
        got = out(min(idx, numel(out)));
        assert(abs(got - want) <= 1e-9 * max(abs(want), 1e-3), sprintf('%s row differs', c{1}));
        checked = checked + 1;
    end
    assert(checked > 50, 'Too few alpha rows replayed');
    % Given an invalid temperature, when called with two outputs, then the error names t.
    [r, err] = ricemath.cubiceos.alpha_derivs(0, 0, 0, 0, 190.6, 0);
    assert(isempty(r));
    assert(err.field, 't');
end

%!test
%! % Given the alpha reference rows, when replayed, then values agree and an invalid input is named.
%! test_alpha_ref();
