function test_pkg()
    % TEST_PKG Given an archive, install and call it without checkout paths.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    saved_path = path();
    saved_dir = pwd();
    [prefix, archprefix] = pkg('prefix');
    list = pkg('local_list');
    folder = tempname();
    mkdir(folder);
    cleanup = onCleanup(@() restore(folder, saved_path, saved_dir, prefix, archprefix, list));
    addpath(fullfile(root, 'matlab', 'pkg'));
    mex_file = which('ricemath_sky_mex');
    archive = build_pkg(fullfile(folder, 'build with spaces'), mex_file);
    assert(exist(archive, 'file'), 2);
    assert(strncmp(archive, folder, numel(folder)));
    pkg('prefix', fullfile(folder, 'installed'), fullfile(folder, 'arch'));
    pkg('local_list', fullfile(folder, 'packages'));
    pkg('install', '-local', archive);
    rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
            fileparts(mex_file));
    cd(folder);
    clear ricemath_sky_mex
    pkg('load', 'ricemath-sky');
    assert(strncmp(which('ricemath_sky_mex'), folder, numel(folder)));
    assert(strncmp(which('ricemath.sky.julian_day'), folder, numel(folder)));
    assert(ricemath.sky.julian_day(2000, 1, 1.5), 2451545);
    description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(description, 'Version: ([^\n]+)', 'tokens', 'once');
    assert(ricemath.sky.version(), version{1});
    manifest = fileread(fullfile(root, 'Cargo.toml'));
    cargo_version = regexp(manifest, 'version = "([^"]+)"', 'tokens', 'once');
    assert(version{1}, cargo_version{1});
    pkg('unload', 'ricemath-sky');
    pkg('uninstall', '-local', 'ricemath-sky');
end

function restore(folder, saved_path, saved_dir, prefix, archprefix, list)
    % RESTORE Keep package metadata, paths and all temporary artifacts isolated.
    % Copyright (c) 2026 Kevin J. Rice
    cd(saved_dir);
    clear ricemath_sky_mex
    pkg('prefix', prefix, archprefix);
    pkg('local_list', list);
    path(saved_path);
    if exist(folder, 'dir')
        rmdir(folder, 's');
    end
end

%!test
%! test_pkg();
