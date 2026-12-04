function test_pkg(folder, mex_file)
    % TEST_PKG Install and load the package independently of checkout search paths.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 0
        folder = tempname();
        mkdir(folder);
        cleanup = onCleanup(@() rmdir(folder, 's'));
        root = pwd();
        mex_file = which('ricemath_cubiceos_mex');
        code = sprintf('addpath(''%s''); test_pkg(''%s'', ''%s'')', ...
                       strrep(fullfile(root, 'matlab/tests'), '''', ''''''), ...
                       strrep(folder, '''', ''''''), strrep(mex_file, '''', ''''''));
        command = sprintf(['XDG_CONFIG_HOME=%s octave --no-gui --no-window-system ', ...
                           '--norc --quiet --eval %s'], shell_quote(folder), shell_quote(code));
        [status, output] = system(command);
        assert(status == 0, output);
        return
    end
    addpath(fullfile(pwd(), 'matlab/pkg'));
    archive = build_pkg(fullfile(folder, 'build'), mex_file);
    pkg('prefix', fullfile(folder, 'prefix'), fullfile(folder, 'arch'));
    pkg('local_list', fullfile(folder, 'packages'));
    pkg('install', '-local', archive);
    pkg('load', 'ricemath-cubiceos');
    loaded = which('ricemath_cubiceos_mex');
    assert(strncmp(loaded, folder, length(folder)));
    assert(ricemath.cubiceos.alpha(2, 0.1, 1), 1);
    pkg('uninstall', '-local', 'ricemath-cubiceos');
end

function quoted = shell_quote(value)
    quoted = ['''', strrep(value, '''', '''"''"'''), ''''];
end

%!test
%! % Given an isolated prefix, when built and installed, then the packaged call works.
%! test_pkg();
