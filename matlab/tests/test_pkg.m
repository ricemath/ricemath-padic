function test_pkg()
    % TEST_PKG Install a binary package without using checkout paths or user settings.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    original_path = path();
    [prefix, archprefix] = pkg('prefix');
    local_list = pkg('local_list');
    temporary = tempname();
    mkdir(temporary);
    cleanup = onCleanup(@() restore_package(temporary, original_path, ...
                                            prefix, archprefix, local_list));
    addpath(fullfile(root, 'matlab', 'pkg'));
    archive = build_pkg(fullfile(temporary, 'build'), which('ricemath_padic_mex'));
    assert(exist(archive, 'file'), 2);
    assert(strncmp(archive, temporary, numel(temporary)));
    pkg('prefix', fullfile(temporary, 'install'), fullfile(temporary, 'arch'));
    pkg('local_list', fullfile(temporary, 'packages'));
    pkg('install', '-local', archive);
    rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
           fileparts(which('ricemath_padic_mex')));
    clear ricemath_padic_mex ricemath_padic_call;
    pkg('load', 'ricemath-padic');
    assert(strncmp(which('ricemath_padic_mex'), temporary, numel(temporary)));
    assert(strncmp(which('ricemath_padic_call'), temporary, numel(temporary)));
    assert(strncmp(which('ricemath.padic.valuation'), temporary, numel(temporary)));
    assert(ricemath.padic.valuation(5, 125), 3);
    assert(ricemath.padic.version(), '0.1.0');
    pkg('uninstall', '-local', 'ricemath-padic');
    clear cleanup;
    assert(~isfolder(temporary));
    assert(path(), original_path);
    assert(pkg('local_list'), local_list);
end

function restore_package(temporary, original_path, prefix, archprefix, local_list)
    % Restore process settings even when a package assertion fails.
    clear ricemath_padic_mex ricemath_padic_call;
    path(original_path);
    pkg('prefix', prefix, archprefix);
    pkg('local_list', local_list);
    if isfolder(temporary)
        rmdir(temporary, 's');
    end
end

%!test
%! % Given a built MEX, when installed in isolation, then only installed calls work.
%! started = tic;
%! test_pkg();
%! assert(toc(started) < 60);
