# Worker notes: PADIC-SVERIF-FIX-R3-3-GO-CGO-DATA-REPLAY

Plan: extend go/cgo/padiccgo_test.go so it replays every file of tests/data and
tests/sverif/generated/fresh_points.tsv with exact equality (finding F6), then
remove `#[ignore]` from go_cgo_data_replay_claim in tests/sverif.rs and make it pass.
Why: report D5.10 / D5.12 say Go cgo reads only tests/fixtures/exact.tsv.

- start: reading padiccgo_test.go and tests/sverif.rs claim.
