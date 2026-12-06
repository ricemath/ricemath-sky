function test_docs()
    % TEST_DOCS Given the document, the example and every public call stay checked.
    % Copyright (c) 2026 Kevin J. Rice
    root = fileparts(fileparts(fileparts(mfilename('fullpath'))));
    document = fileread(fullfile(root, 'docs', 'matlab.md'));
    script = fileread(fullfile(root, 'matlab', 'examples', 'example.m'));
    block = regexp(document, '```matlab\n(% EXAMPLE[^`]+)```', 'tokens', 'once');
    assert(~isempty(block), 'Missing example MATLAB block');
    assert(strcmp(block{1}, script), 'Document MATLAB block differs from example.m');
    marker = '<!-- expected output of matlab/examples/example.m -->';
    expected = regexp(document, [marker '\s*```text\n([^`]+)```'], 'tokens', 'once');
    assert(~isempty(expected), 'Missing expected output block');
    actual = evalc(script);
    compare_lines(expected{1}, actual);
    altered = expected{1};
    altered(1) = char(double(altered(1)) + 1);
    caught = false;
    try
        compare_lines(altered, actual);
    catch exception
        caught = true;
        assert(~isempty(strfind(exception.message, 'output line 1')));
    end
    assert(caught, 'A changed document output must fail');
    [status, listed] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status, 0);
    names = strsplit(strtrim(listed), '\n');
    for index = 1:numel(names)
        assert(~isempty(strfind(document, ['ricemath.sky.' names{index} '('])), ...
               ['Undocumented function: ' names{index}]);
    end
end

function compare_lines(expected, actual)
    % COMPARE_LINES Report the first differing output line, including blank lines.
    % Copyright (c) 2026 Kevin J. Rice
    wanted = strsplit(expected, '\n', 'CollapseDelimiters', false);
    found = strsplit(actual, '\n', 'CollapseDelimiters', false);
    for index = 1:max(numel(wanted), numel(found))
        assert(index <= numel(wanted) && index <= numel(found), ...
               sprintf('Document output line %d: line count differs', index));
        assert(strcmp(wanted{index}, found{index}), ...
               sprintf('Document output line %d: expected "%s", found "%s"', ...
                       index, wanted{index}, found{index}));
    end
end

%!test
%! test_docs();
