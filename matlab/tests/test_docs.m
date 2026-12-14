function test_docs(document)
    % TEST_DOCS Keep the documented script and output equal to the executable example.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    if nargin == 0
        document = fileread(fullfile(root, 'docs', 'matlab.md'));
    end
    script = fileread(fullfile(root, 'matlab', 'examples', 'example.m'));
    pattern = ['```matlab\n([^`]*)```\s+', ...
               '<!-- expected output of matlab/examples/example.m -->'];
    example = regexp(document, pattern, 'tokens', 'once');
    assert(~isempty(example), 'Missing documented example');
    assert(strcmp(example{1}, script), 'Documented MATLAB block differs from example.m');
    marker = '<!-- expected output of matlab/examples/example.m -->';
    block = regexp(document, [marker, '\s+```text\n(.*?)```'], 'tokens', 'once');
    assert(~isempty(block), 'Missing documented output');
    actual = example_output(script);
    expected = strsplit(block{1}, '\n', 'collapsedelimiters', false);
    lines = strsplit(actual, '\n', 'collapsedelimiters', false);
    for line = 1:max(numel(lines), numel(expected))
        assert(line <= numel(lines) && line <= numel(expected), ...
               sprintf('Example output line %d: missing or extra line', line));
        assert(strcmp(lines{line}, expected{line}), ...
               sprintf('Example output line %d differs: expected "%s", got "%s"', ...
                       line, expected{line}, lines{line}));
    end
    generator = fullfile(root, 'tools', 'matlab', 'gen_mex.py');
    [status, names] = system(['python3 -I "', generator, '" --list']);
    assert(status, 0);
    for name = strsplit(strtrim(names))
        assert(~isempty(strfind(document, ['`rm_padic_', name{1}, '`'])), ...
               ['Undocumented C function: ', name{1}]);
        assert(~isempty(strfind(document, ['ricemath.padic.', name{1}, '('])), ...
               ['Undocumented MATLAB function: ', name{1}]);
    end
end

function output = example_output(script)
    % Keep example variables separate from the document check's workspace.
    output = evalc(script);
end

%!test
%! % Given the document, when the example runs, then code, output and API agree.
%! test_docs();

%!test
%! % Given a changed output line, when checked, then the diagnostic names that line.
%! document = fileread('docs/matlab.md');
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! changed = strrep(document, [marker, sprintf('\n```text\n')], ...
%!                  [marker, sprintf('\n```text\nchanged ')]);
%! caught = false;
%! try
%!     test_docs(changed);
%! catch failure
%!     caught = true;
%!     assert(~isempty(strfind(failure.message, 'Example output line 1 differs')));
%! end
%! assert(caught);
