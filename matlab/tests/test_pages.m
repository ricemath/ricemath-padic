function test_pages()
    % TEST_PAGES Run each Example block of docs/matlab.md and compare with the text block after it.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    document = fileread(fullfile(root, 'docs', 'matlab.md'));
    pattern = '\*\*Example:\*\*\s+  ```matlab\n(.*?)  ```\s+  ```text\n(.*?)  ```';
    found = regexp(document, pattern, 'tokens');
    assert(numel(found) >= 5, 'Too few function examples');
    for k = 1:numel(found)
        code = regexprep(found{k}{1}, '(^|\n)  ', '$1');
        expected = strtrim(regexprep(found{k}{2}, '(^|\n)  ', '$1'));
        actual = strtrim(evalc(code));
        assert(strcmp(actual, expected), ...
               sprintf('Example %d differs: expected "%s", got "%s"', k, expected, actual));
    end
end

%!test
%! % Given the function examples of the page, when run, then each output equals the page.
%! test_pages();
