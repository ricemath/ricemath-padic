# PADIC-REFACTORY-8-LINT-STANDARD

Clear 2 `dead_code` lint-standard v1 findings in `tests/lint_standard.rs` only. Behaviour, public API, and arithmetic stay unchanged. Baseline counts may only fall.

Will run clippy on this test, name the two sites, remove the unused items or reference them so the lint goes away, then drop any matching `#[expect]` and lower `tools/lint/baseline.txt` if this file is listed.

Next: clippy `--test lint_standard` and read the warning spans.
Clippy `--test lint_standard -- -D warnings` is clean. `check_lints.py` is ok (1 baseline exception, not this file). `common::common_helpers_are_used` is compiled in. Next: workspace `--all-targets` clippy, filter `dead_code` and `lint_standard`.
Workspace `cargo clippy --all-targets -- -D warnings` finished clean (49 targets). `attributes()` on this file returns 0. Baseline has no `tests/lint_standard.rs` line (only `excel-xll/tests/harness.c 1`). The two `dead_code` sites are already gone; step 3 says skip sites the base fixed. The `#[expect(dead_code` texts are Python samples inside a raw string, which the checker masks.
Next: lock that with a test in `tests/lint_standard.rs`, then run that test and the gate.
Added `this_file_has_no_counted_dead_code_expect`. `cargo fmt --check` passed. `cargo test --test lint_standard` passed 3 tests in 0.43s. Clippy `--test lint_standard -- -D warnings` is clean.
`tools/gate.sh` passed through validation report, no_std tests, fmt, clippy, lint standard v1, and `cargo test` (lint_standard 3 ok). The run was killed during `cargo doc`. Next: continue the gate from cargo doc.
Continuation passed cargo doc, no_std thumb build, C smoke (125 checks), and Go tests. It stopped at `gnatprove` with `failed to create semaphore: Permission denied` (sandbox, not this test file). About 5 minutes left: record that and stop. No product code, no baseline edit, no arithmetic change.
- 2026-12-17T04:21:23Z launcher: no commit for 60 s; 150 s elapsed. Files changed so far: docs/worker-notes/demand-bd65c2bc1f0e41eda5b559b8c9de578d.md.
- 2026-12-17T04:22:26Z launcher: no commit for 62 s; 214 s elapsed. Files changed so far: docs/worker-notes/demand-bd65c2bc1f0e41eda5b559b8c9de578d.md.
- 2026-12-17T04:24:35Z launcher: no commit for 60 s; 343 s elapsed. Files changed so far: docs/worker-notes/demand-bd65c2bc1f0e41eda5b559b8c9de578d.md.
- 2026-12-17T04:25:39Z launcher: no commit for 61 s; 406 s elapsed. Files changed so far: docs/worker-notes/demand-bd65c2bc1f0e41eda5b559b8c9de578d.md.
- 2026-12-17T04:29:24Z launcher: no commit for 60 s; 631 s elapsed. Files changed so far: docs/worker-notes/demand-bd65c2bc1f0e41eda5b559b8c9de578d.md, tests/lint_standard.rs.
- 2026-12-17T04:30:27Z launcher: no commit for 61 s; 694 s elapsed. Files changed so far: docs/worker-notes/demand-bd65c2bc1f0e41eda5b559b8c9de578d.md, tests/lint_standard.rs.
- 2026-12-17T04:31:35Z launcher: no commit for 62 s; 763 s elapsed. Files changed so far: docs/worker-notes/demand-bd65c2bc1f0e41eda5b559b8c9de578d.md, tests/lint_standard.rs.
- 2026-12-17T04:32:40Z launcher: no commit for 61 s; 827 s elapsed. Files changed so far: docs/worker-notes/demand-bd65c2bc1f0e41eda5b559b8c9de578d.md, tests/lint_standard.rs.
- 2026-12-17T04:33:44Z launcher: no commit for 60 s; 892 s elapsed. Files changed so far: docs/worker-notes/demand-bd65c2bc1f0e41eda5b559b8c9de578d.md, tests/lint_standard.rs.
- 2026-12-17T04:35:28Z launcher: no commit for 63 s; 996 s elapsed. Files changed so far: docs/worker-notes/demand-bd65c2bc1f0e41eda5b559b8c9de578d.md, tests/lint_standard.rs.
- 2026-12-17T04:36:33Z launcher: no commit for 60 s; 1061 s elapsed. Files changed so far: docs/worker-notes/demand-bd65c2bc1f0e41eda5b559b8c9de578d.md, tests/lint_standard.rs.
- 2026-12-17T04:37:37Z launcher: no commit for 61 s; 1124 s elapsed. Files changed so far: docs/worker-notes/demand-bd65c2bc1f0e41eda5b559b8c9de578d.md, tests/lint_standard.rs.
- 2026-12-17T04:38:41Z launcher: no commit for 61 s; 1189 s elapsed. Files changed so far: docs/worker-notes/demand-bd65c2bc1f0e41eda5b559b8c9de578d.md, tests/lint_standard.rs.
- 2026-12-17T04:39:43Z launcher: no commit for 60 s; 1250 s elapsed. Files changed so far: docs/worker-notes/demand-bd65c2bc1f0e41eda5b559b8c9de578d.md, tests/lint_standard.rs.
Stopped. `dead_code` sites were already clear; the new test locks that. Gate did not print GATE GREEN: `gnatprove` cannot create a semaphore here. Steps after that (Ada tests, Perl, WebAssembly, Python, MATLAB, Excel, XLL) were not run.
