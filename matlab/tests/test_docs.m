function test_docs()
    % TEST_DOCS Keep the guide example and its output equal to the executable script.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given the guide, when the example runs, then code and every output line agree.
%! doc = fileread('docs/matlab.md');
%! script = fileread('matlab/examples/example.m');
%! code = regexp(doc, '```matlab\n([\s\S]*?)```', 'tokens', 'once');
%! assert(code{1}, script);
%! marker = '<!-- expected output of matlab/examples/example.m -->';
%! output = regexp(doc, [marker, '\s*```text\n([\s\S]*?)```'], 'tokens', 'once');
%! actual = evalc("run('matlab/examples/example.m')");
%! want = strsplit(output{1}, '\n');
%! got = strsplit(actual, '\n');
%! assert(numel(got), numel(want), 'Example output line count differs');
%! for line = 1:numel(want)
%!     assert(strcmp(got{line}, want{line}), sprintf('Example output line %d differs', line));
%! end
%! [status, names] = system('python3 -I tools/matlab/gen_mex.py --list');
%! assert(status, 0);
%! for name = strsplit(strtrim(names))
%!     assert(~isempty(strfind(doc, ['`rm_cubiceos_', name{1}, '`'])), name{1});
%! end
