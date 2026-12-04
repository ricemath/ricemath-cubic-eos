function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Stage an Octave package outside the checkout with a prebuilt MEX file.
    % Usage: archive = build_pkg(out_dir, mex_file)
    % The archive is specific to the platform and Octave ABI of mex_file.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    out_dir = make_absolute_filename(out_dir);
    ancestor = out_dir;
    while ~exist(ancestor, 'dir')
        ancestor = fileparts(ancestor);
    end
    ancestor = canonicalize_file_name(ancestor);
    if strcmp(ancestor, root) || strncmp(ancestor, [root, filesep], length(root) + 1)
        error('ricemath:cubiceos:package', 'Package output must be outside the checkout');
    end
    if ~exist(out_dir, 'dir')
        mkdir(out_dir);
    end
    out_dir = canonicalize_file_name(out_dir);
    description = fileread(fullfile(root, 'matlab/pkg/DESCRIPTION'));
    version = regexp(description, 'Version: ([^\n]+)', 'tokens', 'once');
    manifest = fileread(fullfile(root, 'Cargo.toml'));
    cargo_version = regexp(manifest, 'version = "([^"]+)"', 'tokens', 'once');
    if ~strcmp(version{1}, cargo_version{1})
        error('ricemath:cubiceos:package', 'DESCRIPTION and Cargo.toml versions differ');
    end
    stage = tempname(out_dir);
    mkdir(stage);
    cleanup = onCleanup(@() rmdir(stage, 's'));
    name = ['ricemath-cubiceos-', version{1}];
    package = fullfile(stage, name);
    inst = fullfile(package, 'inst');
    mkdir(inst);
    copyfile(fullfile(root, 'matlab/src/*.m'), inst);
    copyfile(fullfile(root, 'matlab/generated/+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, fullfile(inst, ['ricemath_cubiceos_mex.', mexext()]));
    copyfile(fullfile(root, 'matlab/pkg/DESCRIPTION'), package);
    copyfile(fullfile(root, 'LICENSE-MIT'), package);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    copyfile(fullfile(root, 'LICENSE-APACHE'), package);
    original_dir = pwd();
    restore_dir = onCleanup(@() cd(original_dir));
    cd(root);
    [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
    if status ~= 0
        error('ricemath:cubiceos:package', 'Cannot list the generated interface');
    end
    index = fopen(fullfile(package, 'INDEX'), 'w');
    if index < 0
        error('ricemath:cubiceos:package', 'Cannot write package INDEX');
    end
    close_index = onCleanup(@() fclose(index));
    fprintf(index, 'ricemath-cubiceos >> Cubic equations of state\nThermodynamics\n');
    for function_name = strsplit(strtrim(names))
        fprintf(index, ' ricemath.cubiceos.%s\n', function_name{1});
    end
    clear close_index;
    archive = fullfile(out_dir, [name, '.tar.gz']);
    tar(archive, name, stage);
end
