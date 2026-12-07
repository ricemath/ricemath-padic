# demand-c503fdfd notes
Plan: finish step 2 of the task: add sqrt p=2 -3:1:3 as explicit oracle row in tools/oracle, regenerate fixtures, check_fixtures, regenerate fresh points.
Why: review says the diff changed no product file; the earlier attempt only edited tests/sverif.rs.
- Added explicit row sqrt/is_square odd_v_dense (p=2, -3:1:3) in tools/oracle/gen_fixtures.py; regenerated exact.tsv+MANIFEST with ~/.venvs/sverif python; regenerated fresh_points.tsv; updated regression test; sverif 27 pass. Next: gate.
