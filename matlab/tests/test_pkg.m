function test_pkg()
    % TEST_PKG Install and load the package independently of checkout search paths.
    % Copyright (c) 2026 Kevin J. Rice
    original_path = path();
    original_prefix = pkg('prefix');
    original_list = pkg('local_list');
    folder = tempname();
    mkdir(folder);
    cleanup = onCleanup(@() restore_package(folder, original_path, original_prefix, original_list));
    addpath('matlab/pkg');
    mex_file = which('ricemath_cubiceos_mex');
    archive = build_pkg(fullfile(folder, 'build'), mex_file);
    pkg('prefix', fullfile(folder, 'prefix'), fullfile(folder, 'arch'));
    pkg('local_list', fullfile(folder, 'packages'));
    pkg('install', '-local', archive);
    rmpath('matlab/src', 'matlab/generated', 'target/matlab');
    clear ricemath_cubiceos_mex;
    pkg('load', 'ricemath-cubiceos');
    loaded = which('ricemath_cubiceos_mex');
    assert(strncmp(loaded, folder, length(folder)));
    assert(ricemath.cubiceos.alpha(2, 0.1, 1), 1);
    pkg('uninstall', '-local', 'ricemath-cubiceos');
end

function restore_package(folder, original_path, original_prefix, original_list)
    try
        pkg('unload', 'ricemath-cubiceos');
    catch
        % Installation can fail before the package is registered.
    end
    clear ricemath_cubiceos_mex;
    pkg('prefix', original_prefix);
    pkg('local_list', original_list);
    path(original_path);
    if exist(folder, 'dir')
        rmdir(folder, 's');
    end
end

%!test
%! % Given an isolated prefix, when built and installed, then the packaged call works.
%! test_pkg();
