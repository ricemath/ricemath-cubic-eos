function test_docs(doc)
    % TEST_DOCS Keep the guide example and its output equal to the executable script.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin == 0
        doc = fileread('docs/matlab.md');
    end
    script = fileread('matlab/examples/example.m');
    code = regexp(doc, '```matlab\n([\s\S]*?)```', 'tokens', 'once');
    assert(~isempty(code), 'Missing MATLAB example block');
    assert(code{1}, script);
    marker = '<!-- expected output of matlab/examples/example.m -->';
    output = regexp(doc, [marker, '\s*```text\n([\s\S]*?)```'], 'tokens', 'once');
    assert(~isempty(output), 'Missing expected output block');
    actual = evalc(script);
    want = strsplit(output{1}, '\n');
    got = strsplit(actual, '\n');
    assert(numel(got), numel(want), 'Example output line count differs');
    for line = 1:numel(want)
        assert(strcmp(got{line}, want{line}), sprintf('Example output line %d differs', line));
    end
    check_function_examples(doc);
    [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
    assert(status, 0);
    for name = strsplit(strtrim(names))
        assert(~isempty(strfind(doc, ['ricemath.cubiceos.', name{1}, '('])), name{1});
    end
end

function check_function_examples(doc)
    % CHECK_FUNCTION_EXAMPLES Run each function example and compare its printed result.
    pattern = ['```matlab\n([^`]*?)```\s*Printed result:\s*', ...
               '```text\n([^`]*?)```'];
    pairs = regexp(doc, pattern, 'tokens');
    assert(numel(pairs) >= 5, 'Missing function examples');
    for item = 1:numel(pairs)
        code = regexprep(pairs{item}{1}, '(?m)^  ', '');
        assert(strcmp(evalc(code), regexprep(pairs{item}{2}, '(?m)^  ', '')), ...
               sprintf('Function example %d differs', item));
    end
end

%!test
%! % Given the guide, when the example runs, then code and every output line agree.
%! test_docs();

%!test
%! % Given one changed output line, when checked, then the failure names that line.
%! doc = fileread('docs/matlab.md');
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! doc = regexprep(doc, [marker, '(\s*```text\n)[^\n]*'], [marker, '$1changed']);
%! try
%!     test_docs(doc);
%!     error('expected:failure', 'Changed output was accepted');
%! catch err
%!     assert(~isempty(strfind(err.message, 'Example output line 1 differs')));
%! end
