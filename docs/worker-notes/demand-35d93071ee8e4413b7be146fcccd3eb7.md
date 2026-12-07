# demand-35d93071 notes (PADIC-SVERIF-FIX-R3-3)

Plan: the review says the gate fails on clippy `case-sensitive file extension comparison` in tests/sverif.rs.
Fix that lint in go_cgo_data_replay_claim, keep the claim un-ignored, then run tools/gate.sh to GATE GREEN.
- start: locate the ends_with(".tsv") call in tests/sverif.rs.
