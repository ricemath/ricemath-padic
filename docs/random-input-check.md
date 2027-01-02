# Random C input check

Each gate run draws a fresh 63-bit seed with Python's `secrets` module, prints
`random check: seed N` first, and draws 200 valid cases per eligible C export.
The standard-library tool loads the gate-built shared C library with `ctypes`.
This is a comparison of number forms with their plain functions, and a smoke
check for plain functions. It is not an independent mathematical oracle.

Run after building the C library:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-padic-capi
python3 -I tools/random_check.py --self-test
python3 -I tools/random_check.py --table /tmp/random.tsv
RICEMATH_RANDOM_SEED=17 python3 -I tools/random_check.py --table /tmp/repeat.tsv
```

Use `--count N` to change the default 200 cases per function and `--library FILE`
to select a shared library. The default is `target/release/libricemath_padic_capi.so`.
Replay a failure with the seed printed in its final line. With the same header,
input lists, library and count, a seed gives identical output and table bytes.
A failing gate case is a finding with that seed; retain its diagnostic.

The tool reads exported prototypes from `capi/include/ricemath_padic.h`. Eligible
inputs and single results are integers, double or float values, ratio structures
(numerator and denominator), or uncertainty structures (value and standard
uncertainty). Array, text, batch and other structure signatures are excluded.
The current p-adic C API has four eligible scalar exports and no number forms;
the form rules are also exercised with the self-test stand-in.

The tab-separated lists are in `tools/random_inputs.d/`:

- `ranges.tsv`: function, input, low, high, kind and reason. Kinds are `real`
  (uniform), `log` (uniform logarithm of positive bounds), and `integer`
  (inclusive). Choose related bounds that satisfy constraints; for example,
  the binomial ranges ensure `k <= n` on every draw.
- `not-drawn.tsv`: every excluded export and its reason. The tool checks this
  coverage on every run. Eligible functions without an input source are named
  and counted as `no inputs: N`, and require a `no input source` entry.
- `findings.tsv`: function, seed, inputs, actual and expected results. An open
  finding excludes that function; also record its reason in `not-drawn.tsv`.
  Every run prints `open findings: N`. Keep the original failure evidence;
  do not widen a limit or restrict a range to conceal a wrong result.

Ranges take precedence over the example column of `docs/number-forms.tsv` or
`docs/number-forms/MODULE.tsv`, then the scalar `example` of
`spec/functions/NAME.yaml`. Real examples are multiplied by a random factor
between 1/4 and 4, uniformly in its logarithm. Integer examples remain fixed.
A rejected C call is redrawn, up to twenty calls per requested case. Exhaustion,
a missing library, unaccounted exclusions and an empty table fail the check.

For the same inputs, rounded `_f32` results must equal one rounding of the plain
result to single precision, bit for bit. Native `_f32` has relative limit
`NATIVE_RELATIVE_LIMIT = 1e-4`. Uncertain results must have exactly the plain
value's double bits and finite, nonnegative uncertainty; input uncertainty is
`abs(value)` times a random factor from `UNCERTAINTY_LOW = 1e-6` to
`UNCERTAINTY_HIGH = 1e-2`. Ratio inputs use small integers with numerator magnitude
at most 1000 and denominator from 1 to 1000. Rounded ratio/integer forms compare
double bits. Exact forms allow `EXACT_RELATIVE_LIMIT = 1e-9` or
`EXACT_ABSOLUTE_LIMIT = 1e-12`, whichever is larger. The number-form list selects
`rounded`, `native` or `exact`; a missing list defaults to `rounded`.

`--table FILE` writes `# seed N`, then tab-separated rows: the C function name
without `rm_padic_`, one cell per input, and the result cell. Plain calls used
in form comparisons are included. Cell encodings preserve bits:

| Prefix | Content |
| --- | --- |
| `d:` | 16 hexadecimal digits, double bits |
| `f:` | 8 hexadecimal digits, float bits |
| `i:` | decimal integer |
| `r:` | numerator/denominator |
| `u:` | two `d:` cells separated by a comma |

Failures identify seed, function, decimal inputs with hexadecimal bits, both
results, difference and limit. They end with the repeat command and exit 1.
The self-test checks deterministic replay, fresh entropy, bounded retries,
intentional wrong results, form tolerances, exclusion coverage, missing library
and empty-table behavior. `tests/lint_standard.rs::random_inputs::random_input_contract` runs
this contract without third-party Python modules.

## Independent reference mode

`python3 -I tools/random_check.py --reference` draws new inputs (same seed rule as the other
modes) and compares the Rust result with a second calculation at 50 digits of mpmath 1.3.0. The
lists are in `tools/random_reference.d/`, one `PROGRAM.tsv` for each program of `tools/oracle/`
with the columns function, program file, callable, order of the arguments, relative limit,
absolute limit and where the limit comes from. The limit is the limit of the stored-table test.
A line whose callable is `none` gives the reason in the last column. Without mpmath the tool prints
`MISSING TOOL: mpmath (version 1.3.0)` and exits 1. The run prints
`reference: A functions, none: B, no line: C, open findings: D`. A proven fault goes into
`tools/random_inputs.d/findings.tsv`, never into a larger limit. Gate step:
`tools/gate.d/41-random-reference.sh`.

With `--complete` (used by the gate step) a drawn function with no line in
`tools/random_reference.d/` is a failure. Counts of the last part: 3 functions with a reference,
48 lines with `none` and a reason (each has its reason in the last column), 0 drawn functions
with no line, 0 open findings. The functions `unit_power`, `principal_root` and `principal_unit`
have `none` because the C table does not draw `rm_padic_value` results; `gen_unit_power.py`
has a `__main__` guard and its stored table is byte for byte the same when it runs again.
