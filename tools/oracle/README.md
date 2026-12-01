# tools/oracle

Python tools that make the fixtures. They need sympy (the system Python of the seed machine has it).
The gate does not run them; it checks their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The oracle in Python integers and fractions: route O (the method of each stub doc, with its precision rule) and route S (a second method: exact fractions reduced at the end, digit-by-digit recursions, brute force over residues, Kummer's carries, the gamma recursion; a check of the O value by its definition for large moduli). |
| `gen_fixtures.py` | The inputs (seeded random values, hard cases, error cases), the route X values (sympy), the comparison of the routes, `exact.tsv` and `MANIFEST`. It stops when route S or X differs from route O, or when a value is not in normal form. |

Run from the repository root (about 10 seconds):

```
nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate fails
until the generator is run again. Function rows do not run it and do not edit this directory.
