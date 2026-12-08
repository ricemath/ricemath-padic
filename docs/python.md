# Python package (`python/pyrmathpadic`)

## Status

The PyPI package is `pyrmathpadic`. The wheel uses the compiled pyo3 module `pyrmathpadic._native_pyo3`:
maturin builds one abi3 wheel per platform (`cp311-abi3-<platform>`, CPython 3.11 or later) that
holds this module and the ctypes layer (the Python files of `pyrmathpadic/`). The package has no
runtime dependency outside the Python standard library.

`import pyrmathpadic` uses `pyrmathpadic._native_pyo3` when it is present. Otherwise (for example
`PYTHONPATH=python` in the repository, Python 3.10 or later) it uses the ctypes layer over the C
library of `capi/`. Both give the same public names, signatures, results and error classes; the
private name `pyrmathpadic._COMPILED` is the pyo3 module in use, or `None` for the ctypes layer.

## Install

```sh
pip install pyrmathpadic
```

```python
import pyrmathpadic
```

The package supports CPython 3.11 and later. The wheels are for these platforms:

- Linux x86_64 and aarch64 (manylinux and musllinux 1.2)
- macOS x86_64 and arm64
- Windows x64

### Build from source

You need a Rust toolchain, Python 3.11 or later and maturin. Start in the repository root.
Run these commands:

```sh
cd python
maturin build --release --locked --out ../wheelhouse
pip install --no-index --find-links ../wheelhouse pyrmathpadic
```

### Wheel checks

`tools/gate.sh` builds the wheel with `maturin build --release --locked --offline` in `python/`,
installs it in a fresh virtual environment, checks that `pyrmathpadic._native_pyo3` is the module in
use and replays the fixtures through it (`python/tests/test_replay.py` and
`python/tests/test_pyo3_wheel.py`). `.github/workflows/wheels.yml` builds the release wheels with
maturin-action.

## Why ctypes

This section is about the ctypes layer, which `import pyrmathpadic` uses when the pyo3 module is not
present. `ctypes` calls the C library directly, so Python uses the Rust core's exact arithmetic and
precision rules without another implementation of the formulas. No Python extension build is
needed. Python integers preserve the full signed 128-bit inputs and exact integer results.

## Setup

From the repository root, build the shared library and run the example:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-padic-capi
PYTHONPATH=python python3 python/examples/example.py
```

`PYTHONPATH=python` makes the package importable. By default it loads the repository's
`target/release/libricemath_padic_capi.so` on Linux, `.dylib` on macOS, or
`target/release/ricemath_padic_capi.dll` on Windows. Set `RICEMATH_PADIC_LIB` to an explicit
shared-library path to select another build:

```sh
PYTHONPATH=python RICEMATH_PADIC_LIB="$PWD/target/release/libricemath_padic_capi.so" python3 python/examples/example.py
```

An explicit path takes precedence. Without it, the package loads the library in `_lib/` next to
`_native.py` (an installed wheel), then the repository `target/release/` build. A load failure
raises `LibraryNotFoundError` and reports `RICEMATH_PADIC_LIB`, the installed path and the
repository path.

## API

Import with `import pyrmathpadic as padic`. Functions accept positional or keyword arguments
with the names below. All numbers are dimensionless. `p` is prime, `prec` counts base-p digits,
and `p**prec <= 2**62`. The core bounds valuations by `2**30` in absolute value.
See [the C API](c-api.md) for core input limits, error codes and precision details.

The frozen records use Python `int` fields. `Padic(p, unit, val, prec)` represents
`p**val * unit + O(p**(val + prec))`; a zero has `unit = prec = 0`, with absolute precision
`val`. Constructing a record stores fields; the C call validates it when used. There are no
Python `new` or `zero` wrappers: use `Padic` or the conversion functions.
`Vertex(degree, valuation)` and `RootValuation(numerator, denominator, multiplicity)` hold
Newton polygon vertices and root valuations.

An `out` argument is a caller-provided mutable list whose length is the capacity. On success,
the call writes the first returned-count elements, leaving the remainder intact. Use separate
lists for calls in progress. Coefficient and digit inputs are lists, lowest degree or digit first.
The result column describes the Python return value and, for buffer calls, its written elements.

| Python name and arguments | C function or representation | Result |
|---|---|---|
| `Padic` | `rm_padic_value` | frozen record: `p`, `unit`, `val`, `prec` |
| `Vertex` | `rm_padic_vertex` | frozen record: `degree`, `valuation` |
| `RootValuation` | `rm_padic_root_valuation` | frozen record: `numerator`, `denominator`, `multiplicity` |
| `add`(a, b) | `rm_padic_add` | Padic |
| `sub`(a, b) | `rm_padic_sub` | Padic |
| `neg`(x) | `rm_padic_neg` | Padic |
| `mul`(a, b) | `rm_padic_mul` | Padic |
| `div`(a, b) | `rm_padic_div` | Padic |
| `inverse`(x) | `rm_padic_inverse` | Padic |
| `pow`(x, e) | `rm_padic_pow` | Padic |
| `from_integer`(p, n, prec) | `rm_padic_from_integer` | Padic |
| `from_rational`(p, num, den, prec) | `rm_padic_from_rational` | Padic |
| `digits`(x, out) | `rm_padic_digits` | int count; int digits |
| `from_digits`(p, val, digits) | `rm_padic_from_digits` | Padic |
| `to_rational`(x) | `rm_padic_to_rational` | tuple[int, int], signed numerator and denominator |
| `mahler_coefficients`(values, out) | `rm_padic_mahler_coefficients` | int count; Padic elements |
| `mahler_values`(coeffs, out) | `rm_padic_mahler_values` | int count; Padic elements |
| `roots_mod_p`(p, coeffs, out) | `rm_padic_roots_mod_p` | int count; int residues |
| `hensel_lift`(p, coeffs, a0, prec) | `rm_padic_hensel_lift` | Padic |
| `hensel_lift_general`(p, coeffs, a0, k, prec) | `rm_padic_hensel_lift_general` | Padic |
| `simple_roots`(p, coeffs, prec, out) | `rm_padic_simple_roots` | int count; Padic elements |
| `newton_polygon`(p, coeffs, out) | `rm_padic_newton_polygon` | int count; Vertex elements |
| `root_valuations`(p, coeffs, out) | `rm_padic_root_valuations` | int count; RootValuation elements |
| `roots_in_zp`(p, coeffs, prec, out) | `rm_padic_roots_in_zp` | int count; Padic elements |
| `sqrt`(x) | `rm_padic_sqrt` | Padic |
| `is_square`(x) | `rm_padic_is_square` | bool |
| `teichmuller`(p, a, prec) | `rm_padic_teichmuller` | Padic |
| `hilbert_symbol`(a, b) | `rm_padic_hilbert_symbol` | int, -1 or 1 |
| `square_class`(x) | `rm_padic_square_class` | int |
| `form_discriminant`(diag) | `rm_padic_form_discriminant` | int |
| `hasse_invariant`(diag) | `rm_padic_hasse_invariant` | int, -1 or 1 |
| `is_isotropic`(diag) | `rm_padic_is_isotropic` | bool |
| `log`(x) | `rm_padic_log` | Padic |
| `exp`(x) | `rm_padic_exp` | Padic |
| `principal_unit`(x) | `rm_padic_principal_unit` | Padic |
| `unit_power`(x, a) | `rm_padic_unit_power` | Padic |
| `principal_root`(x, n) | `rm_padic_principal_root` | Padic |
| `nth_root_count`(p, n) | `rm_padic_nth_root_count` | int |
| `is_nth_power`(x, n) | `rm_padic_is_nth_power` | bool |
| `nth_root`(x, n) | `rm_padic_nth_root` | Padic |
| `valuation`(p, n) | `rm_padic_valuation` | int |
| `rational_valuation`(p, num, den) | `rm_padic_rational_valuation` | int |
| `factorial_valuation`(p, n) | `rm_padic_factorial_valuation` | int |
| `binomial_valuation`(p, n, k) | `rm_padic_binomial_valuation` | int |
| `padic_abs`(p, num, den) | `rm_padic_padic_abs` | tuple[int, int], unsigned numerator and denominator |
| `morita_gamma`(x) | `rm_padic_morita_gamma` | Padic |
| `factorial_unit`(p, n, prec) | `rm_padic_factorial_unit` | Padic |
| `factorial_padic`(p, n, prec) | `rm_padic_factorial_padic` | Padic |
| `binomial_padic`(p, n, k, prec) | `rm_padic_binomial_padic` | Padic |
| `Kind` | C status low byte | IntEnum: INVALID_INPUT=1, NO_VALUE=2, NULL_POINTER=3, PANIC=4, UNKNOWN_ERROR=5 |
| `PadicError` | nonzero C status and copied detail | exception base |
| `InvalidInputError` | kind 1 | PadicError and ValueError |
| `NoValueError` | kind 2 | PadicError and ArithmeticError |
| `NullPointerError` | kind 3 | PadicError |
| `PanicError` | kind 4 | PadicError |
| `UnknownError` | kind 5 | PadicError |
| `LibraryNotFoundError` | shared-library loading failure | OSError |

`padic.__all__` contains exactly the names in the first column. `padic.__version__` reports
the loaded C library's version. Integer arguments outside their C type range raise
`OverflowError` before calling C; malformed Python arguments can raise `TypeError`.

Every `PadicError` copies `status` (full integer code), `kind` (Kind), `kind_name` (text),
`name` (core field name, possibly empty), `reason` (text) and `position` (zero-based C argument
position, or None). Optional fields `expected`, `found`, `index`, `expected_value` and
`found_value` exist only when the C detail mask marks them valid; this core version sets none.
The numeric code is `kind + 256 * (position + 1)`, or just `kind` without a position.
Error instances retain their own detail even after later calls. A failed buffer call leaves
the Python output list unchanged.

## Threads

The C library has no shared mutable state. Each Python call creates its own C detail struct,
argument storage and output buffer. `ctypes.CDLL` releases the Python interpreter lock during
the native call. Share immutable input records freely; give each concurrent call its own output
list. The test `python/tests/test_threads.py::test_threads_equal_serial_bits` uses
`ThreadPoolExecutor(max_workers=8)` to run every function four times using its first success
and error R lines (where present), comparing with serial results and requiring completion
within 20 seconds. Errors match by class, status,
name and copied detail fields.

## Equal bits

The gate runs the native Rust fixture runner and supplies its R lines through
`RICEMATH_PADIC_RESULTS`. `python/tests/test_replay.py` compares exact result bit patterns,
status codes and field names with that independent native run. The thread test reuses its
argument decoding and result encoding. Comparisons have no floating-point tolerance; arithmetic
results are integers. Native wire slots that encode small integers as f64 are checked by bits.

## Example

Run `python/examples/example.py` with the setup above. It imports only `sys` and the package
and writes with `sys.stdout.write`. Like the C example, it prints the low unsigned 64-bit words
of the reconstructed fraction; the Python numerator itself is the signed integer -2.
`python/tests/test_example.py::test_example_output` runs it in a subprocess and checks stdout
against this block and the C document's block. `test_document_api_and_sections` checks all
required sections and every name in `__all__`.

<!-- expected output of python/examples/example.py -->
```text
from_rational code=0 val=0 unit=11204 prec=5
digits code=0 count=5: 4 4 4 4 4
to_rational code=0 18446744073709551614/3
valuation code=0 value=5
simple_roots code=0 count=2 units=108 235
sqrt code=0 val=0 unit=2166 prec=4
error code=2 kind=no_value position=- reason=the valuation of 0 is infinite
```
