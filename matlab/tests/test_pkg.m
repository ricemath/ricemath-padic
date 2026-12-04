function test_pkg(temporary, mex_file)
    % TEST_PKG Install in a child process so user package settings remain untouched.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        temporary = tempname();
        mkdir(temporary);
        cleanup = onCleanup(@() rmdir(temporary, 's'));
        expression = sprintf(["try; addpath('%s'); test_pkg('%s', '%s'); ", ...
                              "fprintf('PACKAGE TEST PASSED\\n'); ", ...
                              "catch failure; disp(failure.message); exit(1); end; exit(0);"], ...
                             escape_octave(fullfile(root, 'matlab', 'tests')), ...
                             escape_octave(temporary), escape_octave(which('ricemath_padic_mex')));
        command = ['octave --no-gui --no-window-system --norc --quiet --eval ', ...
                   shell_quote(expression)];
        [status, output] = system(command);
        assert(status == 0, output);
        assert(~isempty(strfind(output, 'PACKAGE TEST PASSED')), output);
        clear cleanup;
        assert(~isfolder(temporary));
        return
    end
    addpath(fullfile(root, 'matlab', 'pkg'));
    archive = build_pkg(fullfile(temporary, 'build'), mex_file);
    assert(exist(archive, 'file'), 2);
    assert(strncmp(archive, temporary, numel(temporary)));
    unpacked = fullfile(temporary, 'unpacked');
    untar(archive, unpacked);
    [~, name, extension] = fileparts(archive(1:end - 7));
    package = fullfile(unpacked, [name, extension]);
    for license = {'LICENSE-MIT', 'LICENSE-APACHE'}
        assert(fileread(fullfile(package, license{1})), fileread(fullfile(root, license{1})));
    end
    assert(fileread(fullfile(package, 'COPYING')), fileread(fullfile(root, 'LICENSE-MIT')));
    description = fileread(fullfile(package, 'DESCRIPTION'));
    copyright = regexp(fileread(fullfile(root, 'LICENSE-MIT')), ...
                       'Copyright[^\n]+', 'match', 'once');
    for field = {'Author: ', 'Maintainer: '}
        assert(~isempty(strfind(description, [field{1}, copyright])));
    end
    pkg('prefix', fullfile(temporary, 'install'), fullfile(temporary, 'arch'));
    pkg('local_list', fullfile(temporary, 'packages'));
    pkg('install', '-local', archive);
    pkg('load', 'ricemath-padic');
    assert(strncmp(which('ricemath_padic_mex'), temporary, numel(temporary)));
    assert(strncmp(which('ricemath_padic_call'), temporary, numel(temporary)));
    assert(strncmp(which('ricemath.padic.valuation'), temporary, numel(temporary)));
    assert(ricemath.padic.valuation(5, 125), 3);
    config = fileread(fullfile(root, 'Cargo.toml'));
    version = regexp(config, 'version = "([^"\n]+)"', 'tokens', 'once');
    assert(ricemath.padic.version(), version{1});
    installed = pkg('list', 'ricemath-padic');
    assert(installed{1}.version, version{1});
    assert(exist(fullfile(installed{1}.dir, 'packinfo', 'COPYING'), 'file'), 2);
    pkg('uninstall', '-local', 'ricemath-padic');
    assert(isempty(pkg('list', 'ricemath-padic')));
end

function escaped = escape_octave(text)
    % Quote a path inside an Octave character literal.
    escaped = strrep(text, "'", "''");
end

function quoted = shell_quote(text)
    % Keep the complete expression one literal POSIX shell argument.
    quote = char(39);
    replacement = [quote, char(34), quote, char(34), quote];
    quoted = [quote, strrep(text, quote, replacement), quote];
end

%!test
%! % Given a built MEX, when installed in isolation, then only installed calls work.
%! started = tic;
%! test_pkg();
%! assert(toc(started) < 60);

%!test
%! % Given a checkout output path, when building, then rejection creates no directory.
%! original_path = path();
%! cleanup = onCleanup(@() path(original_path));
%! addpath('matlab/pkg');
%! output = tempname(fullfile(pwd(), 'matlab', 'pkg'));
%! caught = false;
%! try
%!     build_pkg(output, which('ricemath_padic_mex'));
%! catch failure
%!     caught = true;
%!     assert(~isempty(strfind(failure.message, 'outside the checkout')));
%! end
%! assert(caught);
%! assert(~isfolder(output));
