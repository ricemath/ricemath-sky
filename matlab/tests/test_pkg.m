function test_pkg(folder, mex_file)
    % TEST_PKG Given an archive, install and call it without checkout paths.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        folder = tempname();
        mkdir(folder);
        cleanup = onCleanup(@() rmdir(folder, 's'));
        mex_file = which('ricemath_sky_mex');
        quote = char(39);
        expression = sprintf(['addpath(''%s''); try; test_pkg(''%s'', ''%s''); ' ...
                              'catch caught; disp(caught.message); exit(1); end; exit(0);'], ...
                             strrep(fullfile(root, 'matlab', 'tests'), quote, [quote quote]), ...
                             strrep(folder, quote, [quote quote]), ...
                             strrep(mex_file, quote, [quote quote]));
        escaped = strrep(expression, quote, [quote char(34) quote char(34) quote]);
        command = ['octave --no-gui --no-window-system --norc --quiet --eval ' ...
                   quote escaped quote];
        [status, output] = system(command);
        assert(status == 0, output);
        return
    end
    addpath(fullfile(root, 'matlab', 'pkg'));
    caught = false;
    try
        build_pkg(fullfile(root, 'matlab', 'forbidden-package-output'), mex_file);
    catch exception
        caught = true;
        assert(~isempty(strfind(exception.message, 'outside the checkout')));
    end
    assert(caught && ~exist(fullfile(root, 'matlab', 'forbidden-package-output'), 'dir'));
    archive = build_pkg(fullfile(folder, 'build with spaces'), mex_file);
    assert(exist(archive, 'file'), 2);
    assert(strncmp(archive, folder, numel(folder)));
    pkg('prefix', fullfile(folder, 'installed'), fullfile(folder, 'arch'));
    pkg('local_list', fullfile(folder, 'packages'));
    pkg('install', '-local', archive);
    cd(folder);
    clear ricemath_sky_mex;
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
    installed = pkg('list', 'ricemath-sky');
    package_dir = installed{1}.dir;
    assert(strcmp(fileread(fullfile(package_dir, 'packinfo', 'LICENSE-MIT')), ...
                  fileread(fullfile(root, 'LICENSE-MIT'))));
    assert(strcmp(fileread(fullfile(package_dir, 'packinfo', 'LICENSE-APACHE')), ...
                  fileread(fullfile(root, 'LICENSE-APACHE'))));
    pkg('unload', 'ricemath-sky');
    pkg('uninstall', '-local', 'ricemath-sky');
end

%!test
%! test_pkg();
