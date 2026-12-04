function test_pkg(temporary, mex_file)
    % TEST_PKG Install in a child process so user package settings remain untouched.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        temporary = tempname();
        mkdir(temporary);
        cleanup = onCleanup(@() rmdir(temporary, 's'));
        expression = sprintf("addpath('%s'); test_pkg('%s', '%s');", ...
                             escape_octave(fullfile(root, 'matlab', 'tests')), ...
                             escape_octave(temporary), escape_octave(which('ricemath_padic_mex')));
        command = ['octave --no-gui --no-window-system --norc --quiet --eval ', ...
                   shell_quote(expression)];
        [status, output] = system(command);
        assert(status == 0, output);
        clear cleanup;
        assert(~isfolder(temporary));
        return
    end
    addpath(fullfile(root, 'matlab', 'pkg'));
    archive = build_pkg(fullfile(temporary, 'build'), mex_file);
    assert(exist(archive, 'file'), 2);
    assert(strncmp(archive, temporary, numel(temporary)));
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
