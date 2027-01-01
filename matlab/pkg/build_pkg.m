function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Stage an ABI-specific Octave archive outside the checkout.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    out_dir = make_absolute_filename(out_dir);
    [parent, leaf] = fileparts(out_dir);
    parent = canonicalize_file_name(parent);
    assert(~isempty(parent), 'The output parent directory must exist');
    out_dir = fullfile(parent, leaf);
    if exist(out_dir, 'dir')
        out_dir = canonicalize_file_name(out_dir);
    end
    assert(~strcmp(out_dir, root) && ~strncmp(out_dir, [root filesep], numel(root) + 1), ...
           'The package output must be outside the checkout');
    assert(exist(mex_file, 'file') ~= 0, 'The prebuilt MEX file must exist');
    description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(description, 'Version: ([^\n]+)', 'tokens', 'once');
    name = ['ricemath-sky-' version{1}];
    if ~exist(out_dir, 'dir')
        mkdir(out_dir);
    end
    staging = tempname(out_dir);
    mkdir(staging);
    cleanup = onCleanup(@() rmdir(staging, 's'));
    package = fullfile(staging, name);
    mkdir(package);
    inst = fullfile(package, 'inst');
    mkdir(inst);
    mkdir(fullfile(package, 'doc'));
    copyfile(fullfile(root, 'matlab', 'src'), fullfile(package, 'doc', 'gateway'));
    copyfile(fullfile(root, 'matlab', 'src', '*.m'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), inst);
    copyfile(fullfile(root, 'matlab', 'src', '+ricemath', '+sky', '*.m'), ...
             fullfile(inst, '+ricemath', '+sky'));
    copyfile(mex_file, inst);
    copyfile(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'), package);
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    copyfile(fullfile(root, 'LICENSE-MIT'), package);
    copyfile(fullfile(root, 'LICENSE-APACHE'), package);
    write_index(root, package);
    archive = fullfile(out_dir, [name '.tar.gz']);
    command = ['tar -czf ' shell_quote(archive) ' -C ' shell_quote(staging) ' ' name];
    [status, output] = system(command);
    assert(status == 0, output);
end

function write_index(root, package)
    % WRITE_INDEX List every generated public wrapper in the Octave package index.
    % Copyright (c) 2026 Kevin J. Rice
    saved_dir = pwd();
    cleanup_dir = onCleanup(@() cd(saved_dir));
    cd(root);
    [status, listed] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status == 0, listed);
    names = [strsplit(strtrim(listed), '\n') {'sun_times'}];
    file = fopen(fullfile(package, 'INDEX'), 'w');
    assert(file >= 0, 'Cannot write package INDEX');
    cleanup_file = onCleanup(@() fclose(file));
    fprintf(file, 'ricemath-sky >> Sun and Moon astronomy\nAstronomy\n');
    for index = 1:numel(names)
        fprintf(file, ' ricemath.sky.%s\n', names{index});
    end
end

function quoted = shell_quote(value)
    % SHELL_QUOTE Preserve spaces and apostrophes in tar path arguments.
    % Copyright (c) 2026 Kevin J. Rice
    quote = char(39);
    quoted = [quote strrep(value, quote, [quote char(34) quote char(34) quote]) quote];
end
