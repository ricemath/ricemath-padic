Fix the post-check line-budget finding in the existing MATLAB documentation/package work.
Inspect the current files and preserve package, documentation, and error-form behavior.
Reduce MATLAB/package lines below 400, run focused tests, then run tools/gate.sh.
Keep changes within the task files and this required progress record.
Shortened repeated documentation prose: task files now total 394 lines including the README bullet, down from 467; executable blocks and API rows are preserved. Focused Octave checks run; full gate next.
Both focused Octave test files passed. Further condensed the two-form example prose; task files total 389 lines including README. Full gate is progressing through existing language checks.
