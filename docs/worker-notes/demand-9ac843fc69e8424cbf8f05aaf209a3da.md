Plan: fix .github/workflows/nuget.yml so each csharp/pack.sh job fetches locked deps (rust toolchain + cargo fetch --locked) first.
Add a focused Rust test under tests/ that reads workflow files (skips if .github absent) and checks offline cargo jobs have a cargo fetch step.
Run only that test with cargo test.
Done: nuget.yml package job gets rust toolchain + cargo fetch --locked before pack.sh; new tests/workflow_fetch_before_offline.rs (3 tests pass). Gate not run (per session rules).
Last line: committing now.
