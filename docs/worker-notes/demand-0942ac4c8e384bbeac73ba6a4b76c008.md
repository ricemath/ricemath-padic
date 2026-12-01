Will inspect existing task guides and README groups, then add remaining pages and an index.
Will mirror each new Rust example in tests/doc_examples.rs using public exports.
Will check repository links and run the declared gate without changing library code.
Task packet and repository plan remain unchanged.
Found four existing pages and two missing README groups; added link and index coverage tests before writing pages. CodeGraph has no indexed files, so used repository files directly.
- 2026-12-01T18:50:38Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-0942ac4c8e384bbeac73ba6a4b76c008.md, tests/doc_examples.rs.
Added both remaining pages, six-page index and question/synonym map. New examples pass; fixed a directory link and preserved the README task heading for coverage checks.
Focused doc_examples tests pass (12 tests, 0.02 s); new pages exactly match runnable test bodies, all README/guide file links resolve, and all six README groups are indexed. Full gate is running; its lint checker reports a pre-existing tools/oracle/gen_hilbert.py noqa comment.
Complete: tools/gate.sh exited 0 with final line GATE GREEN, including default/no_std tests, docs and microcontroller build. Existing generator noqa diagnostic and validation example unfulfilled-expectation warning remain outside scope; no library, fixtures, tools or plan changed.
