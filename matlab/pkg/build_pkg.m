function archive = build_pkg(out_dir, mex_file)
    % BUILD_PKG Stage a platform-specific Octave tarball entirely under out_dir.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    description = fileread(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'));
    version = regexp(description, 'Version: ([^\n]+)', 'tokens', 'once');
    name = ['ricemath-padic-', strtrim(version{1})];
    assert(exist(mex_file, 'file') == 3 || exist(mex_file, 'file') == 2, ...
           'mex_file must name a built MEX gateway');
    check_output(out_dir, root);
    [created, message] = mkdir(out_dir);
    assert(created, message);
    out_dir = canonicalize_file_name(out_dir);
    staging = tempname(out_dir);
    mkdir(staging);
    cleanup = onCleanup(@() rmdir(staging, 's'));
    package = fullfile(staging, name);
    mkdir(package);
    inst = fullfile(package, 'inst');
    copyfile(fullfile(root, 'matlab', 'src'), inst);
    copyfile(fullfile(root, 'matlab', 'generated', '+ricemath'), fullfile(inst, '+ricemath'));
    copyfile(mex_file, fullfile(inst, ['ricemath_padic_mex.', mexext()]));
    copyfile(fullfile(root, 'matlab', 'pkg', 'DESCRIPTION'), package);
    for license = {'LICENSE-MIT', 'LICENSE-APACHE'}
        copyfile(fullfile(root, license{1}), package);
    end
    copyfile(fullfile(root, 'LICENSE-MIT'), fullfile(package, 'COPYING'));
    generator = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    [status, names] = system(['python3 -I "', generator, '" --list']);
    assert(status == 0, 'Cannot list the generated API');
    write_index(fullfile(package, 'INDEX'), strsplit(strtrim(names)));
    archive = fullfile(out_dir, [name, '.tar.gz']);
    tar(archive, name, staging);
end

function check_output(out_dir, root)
    % Resolve the nearest existing ancestor before creating any directory.
    ancestor = make_absolute_filename(out_dir);
    while ~isfolder(ancestor)
        parent = fileparts(ancestor);
        assert(~strcmp(parent, ancestor), 'Cannot resolve output directory');
        ancestor = parent;
    end
    ancestor = canonicalize_file_name(ancestor);
    assert(~strcmp(ancestor, root) && ...
           ~strncmp(ancestor, [root, filesep], numel(root) + 1), ...
           'Package output must be outside the checkout');
end

function write_index(filename, names)
    % Derive the package index from the same export list as the wrappers.
    file = fopen(filename, 'w');
    assert(file >= 0, 'Cannot write package INDEX');
    cleanup = onCleanup(@() fclose(file));
    fprintf(file, 'ricemath-padic >> Exact p-adic arithmetic\nAPI\n');
    for name = names
        fprintf(file, ' ricemath.padic.%s\n', name{1});
    end
end
