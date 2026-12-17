# PADIC-REFACTORY-8-LINT-STANDARD

Clear 2 `dead_code` lint-standard v1 findings in `tests/lint_standard.rs` only. Behaviour, public API, and arithmetic stay unchanged. Baseline counts may only fall.

Will run clippy on this test, name the two sites, remove the unused items or reference them so the lint goes away, then drop any matching `#[expect]` and lower `tools/lint/baseline.txt` if this file is listed.

Next: clippy `--test lint_standard` and read the warning spans.
