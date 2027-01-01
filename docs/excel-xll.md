# Excel XLL

## Install

The XLL supports **64-bit Excel for Windows desktop only**. The add-in is never code-signed.

1. Confirm Excel is the 64-bit Windows desktop edition. Close Excel and copy
   `ricemath_padic.xll` to a trusted folder you control. Keep the file there.
2. Before adding a downloaded XLL, right-click the file in File Explorer,
   select **Properties**, tick **Unblock**, then **Apply** and **OK**. If Unblock
   is absent, Windows has not offered that file flag.
3. Open Excel and select **File > Options > Add-ins**. Under **Manage**, select
   **Excel Add-ins**, then **Go > Browse**. Select the XLL and enable it.
4. Windows SmartScreen or Excel may warn about an unsigned add-in. This XLL is
   never signed. Check the file's origin and follow your organization's
   policy; if it requires signed add-ins, use an approved alternative.
5. Load only one PADIC route. Try `=PADIC.VALUATION(5,3125)` in a workbook.

## Which route

Use the [Office.js add-in](excel.md) where available on web, Mac and Windows.
The XLL runs in Windows desktop Excel without a web server. Native calls can be
faster on large sheets; no comparative benchmark is recorded here. Both routes
use `PADIC.<ID>` names, so load only one add-in at a time.

## Functions

All quantities are dimensionless. A p-adic row `[p, val, unit, prec]` represents
`p^val * unit + O(p^(val+prec))`: prime p, valuation val (an exponent of p), and
relative precision prec (base-p digits). Nonzero values have `|val| <= 2^30`,
`0 < unit < p^prec`, unit coprime to p, and `p^prec <= 2^62`.
Zero is `[p, absolute_precision, 0, 0]`. Binary inputs use the same prime.

The table gives core domains; **intersect every integer range with the XLL
limits below**. Scalars accept numeric integers only, in `[-2^53,2^53]` (unsigned
arguments start at zero). Scalar arguments do not accept decimal text, even
when their core type is 64 or 128 bits. Do not pass rounded integers.
Within p-adic rows, p and unit accept numeric integers through `2^53-1`, or
unsigned decimal text through `2^64-1`; large results there use decimal text.
val and prec are numeric. Scalar and fraction results outside the exact numeric
domain give `#NUM!`, rather than rounded results.

A range of values has four columns, one p-adic value per row. Coefficient and
digit ranges flatten row by row, lowest power first, and require numeric integer
entries (signed coefficients in `[-2^53,2^53]`, digits from 0 to `min(p-1,2^53)`).
The wrapper accepts up to 512 cells per range; core limits still apply:
polynomials have 1 to 33 coefficients, Mahler transforms at most 64 values,
and diagonal forms 1 to 8 nonzero values. Precision inputs are 0 to 62 at the
wrapper boundary; nonzero precision and modulus rules are checked by the core.

The table lists all 49 registered UDFs in argument order. C output pointers and
optional error detail are added internally; see the [C API](c-api.md).

| Excel name | Arguments (units and core ranges; XLL limits above apply) | C function |
|---|---|---|
| `PADIC.NEW` | `p`: Dimensionless prime; `val`: Whole valuation, &#124;val&#124; <= 2^30; `unit`: Unsigned whole unit; `prec`: Whole relative precision, 0 to 62. Nonzero: 0 < unit < p^prec, unit coprime to p, p^prec <= 2^62. Zero: unit=prec=0. | `rm_padic_new` |
| `PADIC.ZERO` | `p`: Dimensionless prime; `absolute_precision`: Whole exponent, &#124;absolute_precision&#124; <= 2^30. Returns [p, absolute_precision, 0, 0]. | `rm_padic_zero` |
| `PADIC.VERSION` | No arguments. Returns the linked C library version as text. | `rm_padic_version` |
| `PADIC.ADD` | `a`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62; `b`: Dimensionless p-adic row with the same prime and bounds as a. | `rm_padic_add` |
| `PADIC.SUB` | `a`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62; `b`: Dimensionless p-adic row with the same prime and bounds as a. | `rm_padic_sub` |
| `PADIC.NEG` | `x`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62. | `rm_padic_neg` |
| `PADIC.MUL` | `a`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62; `b`: Dimensionless p-adic row with the same prime and bounds as a. | `rm_padic_mul` |
| `PADIC.DIV` | `a`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62; `b`: Dimensionless nonzero p-adic row with the same prime and bounds as a. | `rm_padic_div` |
| `PADIC.INVERSE` | `x`: Dimensionless nonzero p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30. | `rm_padic_inverse` |
| `PADIC.POW` | `x`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30; `e`: Dimensionless whole exponent, -2^63 to 2^63-1. | `rm_padic_pow` |
| `PADIC.FROM_INTEGER` | `p`: Dimensionless prime, 2 to 2^64-1; `n`: Dimensionless whole number, -2^127 to 2^127-1; `prec`: Dimensionless absolute precision, 0 to 62. | `rm_padic_from_integer` |
| `PADIC.FROM_RATIONAL` | `p`: Dimensionless prime, 2 to 2^64-1; `num`: Dimensionless whole numerator, -2^127 to 2^127-1; `den`: Dimensionless whole nonzero denominator, -2^127 to 2^127-1; `prec`: Dimensionless precision, 0 to 62. | `rm_padic_from_rational` |
| `PADIC.DIGITS` | `x`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30. | `rm_padic_digits` |
| `PADIC.FROM_DIGITS` | `p`: Dimensionless prime, 2 to 2^64-1; `val`: Dimensionless valuation, &#124;val&#124; <= 2^30; `digits`: Dimensionless range of digits from 0 to p-1, row by row. | `rm_padic_from_digits` |
| `PADIC.TO_RATIONAL` | `x`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30. | `rm_padic_to_rational` |
| `PADIC.MAHLER_COEFFICIENTS` | `values`: Dimensionless range, one p-adic row [p, val, unit, prec] per row. | `rm_padic_mahler_coefficients` |
| `PADIC.MAHLER_VALUES` | `coeffs`: Dimensionless range, one p-adic row [p, val, unit, prec] per row. | `rm_padic_mahler_values` |
| `PADIC.ROOTS_MOD_P` | `p`: Dimensionless prime, 2 to 2^64-1; `coeffs`: Dimensionless range of whole coefficients, lowest degree first. | `rm_padic_roots_mod_p` |
| `PADIC.HENSEL_LIFT` | `p`: Dimensionless prime, 2 to 2^64-1; `coeffs`: Dimensionless range of whole coefficients, lowest degree first; `a0`: Dimensionless root modulo p, 0 to 2^64-1; `prec`: Dimensionless precision, 0 to 62. | `rm_padic_hensel_lift` |
| `PADIC.HENSEL_LIFT_GENERAL` | `p`: Dimensionless prime, 2 to 2^64-1; `coeffs`: Dimensionless range of whole coefficients, lowest degree first; `a0`: Dimensionless start value, 0 to 2^64-1; `k`: Dimensionless valuation of the derivative at a0, 0 to 62; `prec`: Dimensionless precision, 0 to 62. | `rm_padic_hensel_lift_general` |
| `PADIC.SIMPLE_ROOTS` | `p`: Dimensionless prime, 2 to 2^64-1; `coeffs`: Dimensionless range of whole coefficients, lowest degree first; `prec`: Dimensionless precision, 0 to 62. | `rm_padic_simple_roots` |
| `PADIC.NEWTON_POLYGON` | `p`: Dimensionless prime, 2 to 2^64-1; `coeffs`: Dimensionless range of whole coefficients, lowest degree first. | `rm_padic_newton_polygon` |
| `PADIC.ROOT_VALUATIONS` | `p`: Dimensionless prime, 2 to 2^64-1; `coeffs`: Dimensionless range of whole coefficients, lowest degree first. | `rm_padic_root_valuations` |
| `PADIC.ROOTS_IN_ZP` | `p`: Dimensionless prime, 2 to 2^64-1; `coeffs`: Dimensionless range of whole coefficients, lowest degree first; `prec`: Dimensionless precision, 0 to 62. | `rm_padic_roots_in_zp` |
| `PADIC.SQRT` | `x`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30. | `rm_padic_sqrt` |
| `PADIC.IS_SQUARE` | `x`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30. | `rm_padic_is_square` |
| `PADIC.TEICHMULLER` | `p`: Dimensionless prime, 2 to 2^64-1; `a`: Dimensionless residue, 0 to 2^64-1; `prec`: Dimensionless precision, 0 to 62. | `rm_padic_teichmuller` |
| `PADIC.HILBERT_SYMBOL` | `a`: Dimensionless nonzero p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30; `b`: Dimensionless nonzero p-adic row with the same prime as a. | `rm_padic_hilbert_symbol` |
| `PADIC.SQUARE_CLASS` | `x`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62. Nonzero; at p=2, prec >= 3. | `rm_padic_square_class` |
| `PADIC.FORM_DISCRIMINANT` | `diag`: Dimensionless range of 1 to 8 nonzero p-adic rows [p, val, unit, prec]; one prime, prec >= 3 at p=2. | `rm_padic_form_discriminant` |
| `PADIC.HASSE_INVARIANT` | `diag`: Dimensionless range of 1 to 8 nonzero p-adic rows [p, val, unit, prec]; one prime, prec >= 3 at p=2. | `rm_padic_hasse_invariant` |
| `PADIC.IS_ISOTROPIC` | `diag`: Dimensionless range of 1 to 8 nonzero p-adic rows [p, val, unit, prec]; one prime, prec >= 3 at p=2. | `rm_padic_is_isotropic` |
| `PADIC.LOG` | `x`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62. Nonzero. | `rm_padic_log` |
| `PADIC.EXP` | `x`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62. Valuation >= 1 for odd p, >= 2 for p=2. | `rm_padic_exp` |
| `PADIC.PRINCIPAL_UNIT` | `x`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62. Nonzero. | `rm_padic_principal_unit` |
| `PADIC.UNIT_POWER` | `x`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62. Valuation zero; unit 1 mod p, or 1 mod 4 at p=2; `a`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62. Same prime as x; val >= 0. | `rm_padic_unit_power` |
| `PADIC.PRINCIPAL_ROOT` | `x`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62. Principal unit: val=0, unit 1 mod p or 1 mod 4 at p=2; `n`: Dimensionless index, 1 to 2^64-1, coprime to p. | `rm_padic_principal_root` |
| `PADIC.NTH_ROOT_COUNT` | `p`: Dimensionless prime, 2 to 2^20; `n`: Dimensionless index, 1 to 2^64-1, coprime to p. | `rm_padic_nth_root_count` |
| `PADIC.IS_NTH_POWER` | `x`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62. Nonzero, p <= 2^20; `n`: Dimensionless index, 1 to 2^64-1, coprime to p. | `rm_padic_is_nth_power` |
| `PADIC.NTH_ROOT` | `x`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62. Nonzero, p <= 2^20; `n`: Dimensionless index, 1 to 2^64-1, coprime to p. | `rm_padic_nth_root` |
| `PADIC.VALUATION` | `p`: Dimensionless prime, 2 to 2^64-1; `n`: Dimensionless nonzero integer, -2^127 to 2^127-1. | `rm_padic_valuation` |
| `PADIC.RATIONAL_VALUATION` | `p`: Dimensionless prime, 2 to 2^64-1; `num`: Dimensionless integer numerator, -2^127 to 2^127-1. Nonzero; `den`: Dimensionless nonzero integer denominator, -2^127 to 2^127-1. | `rm_padic_rational_valuation` |
| `PADIC.FACTORIAL_VALUATION` | `p`: Dimensionless prime, 2 to 2^64-1; `n`: Dimensionless whole number, 0 to 2^64-1. | `rm_padic_factorial_valuation` |
| `PADIC.BINOMIAL_VALUATION` | `p`: Dimensionless prime, 2 to 2^64-1; `n`: Dimensionless whole number, 0 to 2^64-1; `k`: Dimensionless whole number, 0 <= k <= n. | `rm_padic_binomial_valuation` |
| `PADIC.PADIC_ABS` | `p`: Dimensionless prime, 2 to 2^64-1; `num`: Dimensionless integer numerator, -2^127 to 2^127-1; `den`: Dimensionless nonzero integer denominator, -2^127 to 2^127-1. | `rm_padic_padic_abs` |
| `PADIC.MORITA_GAMMA` | `x`: Dimensionless p-adic row [p, val, unit, prec]; prime p, &#124;val&#124; <= 2^30, p^prec <= 2^62. p <= 2^20, val >= 0, absolute precision >= 1. | `rm_padic_morita_gamma` |
| `PADIC.FACTORIAL_UNIT` | `p`: Dimensionless prime, 2 to 2^20; `n`: Dimensionless whole number, 0 to 2^64-1; `prec`: Dimensionless relative precision, 1 to 20 with p^prec <= 2^20. | `rm_padic_factorial_unit` |
| `PADIC.FACTORIAL_PADIC` | `p`: Dimensionless prime, 2 to 2^20; `n`: Dimensionless whole number, 0 to 2^64-1; `prec`: Dimensionless relative precision, 1 to 20 with p^prec <= 2^20. | `rm_padic_factorial_padic` |
| `PADIC.BINOMIAL_PADIC` | `p`: Dimensionless prime, 2 to 2^20; `n`: Dimensionless whole number, 0 to 2^64-1; `k`: Dimensionless whole number, 0 <= k <= n; `prec`: Dimensionless relative precision, 1 to 20 with p^prec <= 2^20. | `rm_padic_binomial_padic` |

P-adic results spill four columns; value lists spill one value per row.
`DIGITS` and `ROOTS_MOD_P` spill horizontal rows. `TO_RATIONAL` and `PADIC_ABS`
spill `[numerator, denominator]`. `NEWTON_POLYGON` spills `[degree, valuation]`
rows; `ROOT_VALUATIONS` spills `[numerator, denominator, multiplicity]` rows.
Predicates return numeric 0 or 1; Hilbert and Hasse symbols return -1 or 1.
Leave destination cells empty. Formula separators depend on Excel locale.

`ADD` and `SUB` retain the smaller absolute precision; `MUL` and `DIV` retain
the smaller relative precision. At p=2, nonzero square tests, square roots and
quadratic forms need at least three relative digits. Principal units have
valuation zero and unit 1 mod p (1 mod 4 at p=2). `EXP` needs valuation >=1
(>=2 at p=2); `LOG` uses log(p)=0. Gamma and factorial computations cap output
precision at `p^prec <= 2^20`. General Hensel lifting checks its starting
congruence. Other mathematical domain rules follow each core function's spec.

### Enum numbers

Host constants are not extra worksheet arguments:

| Declaration | Value |
|---|---|
| xltypeNum, xltypeStr, xltypeErr, xltypeMulti, xltypeInt | 1, 2, 16, 64, 2048 |
| xlbitXLFree, xlbitDLLFree | 0x1000, 0x4000 |
| xlretSuccess | 0 |
| xlerrValue, xlerrNum | 15, 36 |
| xlSpecial, xlFree, xlCoerce, xlGetName | 0x4000, 0x4000, 0x4002, 0x4009 |
| xlfRegister | 149 |

C status kinds are 0 success, 1 invalid input, 2 no value, 3 null pointer,
4 panic and 5 unknown error.

## Errors

`#NUM!` means invalid input, malformed rows, an unavailable mathematical value,
or an integer outside the XLL's exact domain. The valuation of zero is one example.
`#VALUE!` covers other C failures, including null pointer, panic and unknown error.
Worksheet errors do not carry C error details.

## The declarations

`excel-xll/src/xll_abi.h` contains this project's own interoperability declarations
from public Excel C API reference facts. No Microsoft SDK file is in the tree or
fetched by the build. No SDK text or implementation was copied. These declarations
are part of this project's MIT OR Apache-2.0 code; no Microsoft SDK licence is
bundled. The provenance record covers interoperability facts only; this guide
adds no external citation.

Compile-time size checks pin `XLOPER12` to 32 bytes and its type field offset to
24 bytes on 64-bit Windows. The harness checks registration metadata and host
callback numbers.

## Example

The harness calls arithmetic, conversion and valuation exports, plus one error.
Numeric output uses `%.12g` (up to 12 significant digits); these small integers
are displayed exactly. Array separators depend on Excel locale.

<!-- expected output of the XLL harness example -->
```text
PADIC.ADD({5,-1,3,4},{5,-1,3,4}) = [5, -1, 6, 4]
PADIC.FROM_RATIONAL(5,1,3,4) = [5, 0, 417, 4]
PADIC.VALUATION(5,3125) = 5
PADIC.VALUATION(5,0) = #NUM!
```

## Technical notes

### Build

From the repository root, run the declared gate with all tools already installed:

```sh
nice -n 10 tools/gate.sh
```

The XLL steps require mingw-w64 (`x86_64-w64-mingw32-gcc`), Rust's
`x86_64-pc-windows-gnu` target, Wine, clang-tidy and cppcheck. The gate runs:

```sh
cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-padic-capi
cargo rustc --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-padic-capi --lib --crate-type staticlib -- --print native-static-libs
```

It links `excel-xll/src/xll.c` against the static C API and the reported native
libraries with mingw-w64, `-shared` and `-static-libgcc`. Output:
`target/xll/ricemath_padic.xll`; host test: `target/xll/harness.exe`.
There is no signing step or certificate placeholder in the build.

### Lint and tests

The gate uses C11 and `-O2 -Wall -Wextra -Wpedantic -Wconversion -Wsign-conversion
-Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align
-Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer -Werror`.
clang-tidy uses `excel-xll/.clang-tidy`, the Windows target and MinGW system
headers. cppcheck uses C11, `--platform=win64`, `--inline-suppr`,
`--enable=warning,style,performance,portability` and `--error-exitcode=1`.
Exceptions use `// NOLINT(<check>): <reason>` or
`// cppcheck-suppress <id> ; <reason>` only.

The harness compiles the replay and document checks into its translation unit.
It calls exported UDFs and checks all registrations, malformed inputs, integer
boundaries and fixture replay. Scalar fixture inputs outside the exact numeric
domain are explicitly exempted by the replay checker. It compares exact results,
without a tolerance. `excel-xll/tests/docs.c` requires each registered Excel ID
once in this table, compares every example line, and reports the first differing
line. A missing guide fails the check.

The gate generates replay input and runs Wine from the repository root:

```sh
cargo run --offline --locked -j 2 --quiet -p ricemath-padic-wasm --example fixture_results > target/xll/fixture_results.tsv
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_padic.xll target/xll/fixture_results.tsv tests/fixtures
```

The isolated Wine prefix is `target/xll/wine`. The DLL overrides disable
`mscoree` and `mshtml`, avoiding optional .NET and HTML components and downloads.
A successful full gate exits zero with its last line `GATE GREEN`.
