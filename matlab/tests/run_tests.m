function failures = run_tests()
    % RUN_TESTS Run each Octave test file and return its failure count.
    % Copyright (c) 2026 Kevin J. Rice
    files = dir(fullfile(fileparts(mfilename('fullpath')), 'test_*.m'));
    failures = 0;
    for file = files'
        [passed, total] = test(fullfile(file.folder, file.name), 'quiet');
        failures = failures + total - passed + (total == 0);
        fprintf('%s: %d/%d tests passed\n', file.name, passed, total);
    end
end
