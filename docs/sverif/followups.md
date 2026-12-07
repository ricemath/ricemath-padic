KEY_TAIL: SVERIF-FIX-R2-1-ROOT-EXPORT-LIST
TITLE: Padic SVERIF fix R2-1: list every public function at the crate root
SIZE: m
DEPENDS_ON: none
TEXT: Finding F3 of docs/sverif/report.md (D1.14): the root re-export list in src/lib.rs omits mahler_coefficients and other later functions. It turns on the ignored test root_export_claim in tests/sverif.rs. Files it may change: src/lib.rs, tests/sverif.rs. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given src/lib.rs, when the root re-export list is read, then it names mahler_coefficients and every other public function of the spec files.
2. Given tests/sverif.rs, when `cargo test --offline --test sverif` runs, then root_export_claim has no `#[ignore]` and passes.
3. Given the crate, when the existing tests run, then each module path still compiles.

KEY_TAIL: SVERIF-FIX-R2-2-PLAN-AND-PROVENANCE
TITLE: Padic SVERIF fix R2-2: bring PLAN.md and PROVENANCE.md in line with the code
SIZE: m
DEPENDS_ON: none
TEXT: Findings F4 (D1.15, D5.11) and F5 (D6.6) of docs/sverif/report.md: PLAN.md still defers Newton polygons, Mahler, Hilbert and the bindings that exist, and PROVENANCE.md omits Mahler and Granville, which spec/mahler.yaml and spec/factorial_padic.yaml cite. It turns on the ignored tests plan_scope_claim and citation_inventory_claim. Files it may change: PLAN.md, PROVENANCE.md, tests/sverif.rs. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given PLAN.md, when it is read, then it does not defer functions or bindings that are implemented.
2. Given PROVENANCE.md, when it is read, then it lists Mahler and Granville with the same read state as the specs.
3. Given tests/sverif.rs, when `cargo test --offline --test sverif` runs, then plan_scope_claim and citation_inventory_claim have no `#[ignore]` and pass.

KEY_TAIL: SVERIF-FIX-R2-3-FRESH-COVERAGE
TITLE: Padic SVERIF fix R2-3: fresh oracle rows for the families with none
SIZE: m
DEPENDS_ON: none
TEXT: Finding F6 of docs/sverif/report.md (D2.6/7/12/13/15/19/21, D3.1/2/3/5/6, D5.10/12): the generated draw has no digits rows and other families are not drawn fresh. It turns on the ignored test complete_fresh_function_coverage. Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tools/sverif/fresh_points.py, when it runs, then tests/sverif/generated/fresh_points.tsv holds at least eight rows for digits, from_digits, to_rational, roots_in_zp, newton, hilbert, unit_power and factorial.
2. Given the new rows, when `cargo test --offline --test sverif` runs, then each row replays with exact equality.
3. Given tests/sverif.rs, when the tests run, then complete_fresh_function_coverage has no `#[ignore]` and passes.

KEY_TAIL: SVERIF-FIX-R2-4-CHECKLIST-WORDING
TITLE: Padic SVERIF fix R2-4: correct the two literal claims of the checklist
SIZE: m
DEPENDS_ON: none
TEXT: Finding F7 of docs/sverif/report.md (D4.4, D7.7): the checklist asks for a relative precision bound that exp does not give and for an error row of the infallible neg. It turns on the ignored test literal_relative_precision_claim. Files it may change: docs/sverif/dod.md, docs/sverif/report.md, tests/sverif.rs. Limits: tests only. Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given docs/sverif/dod.md, when D4.4 is read, then it states the absolute precision rule of exp.
2. Given docs/sverif/dod.md, when D7.7 is read, then it excepts infallible functions.
3. Given the report, when it is read, then D4.4 and D7.7 are yes and F7 is closed with the test as evidence.
