# ricemath-padic Excel XLL

This native add-in runs in 64-bit Excel for Windows desktop. See the
[installation and function guide](../docs/excel-xll.md) for all functions,
input limits, errors, and examples. Load only one PADIC add-in at a time.

## Constructors and version

| Excel name | Arguments | Result |
| --- | --- | --- |
| `PADIC.NEW` | `p, val, unit, prec` | Checked normal-form row `[p, val, unit, prec]`. |
| `PADIC.ZERO` | `p, absolute_precision` | Zero row `[p, absolute_precision, 0, 0]`. |
| `PADIC.VERSION` | None | Linked C library version as text. |

All constructor arguments are dimensionless numeric integers. Prime and unit
are between 0 and 2^53 at the wrapper boundary; valuation and absolute precision
are between -2^30 and 2^30; relative precision is between 0 and 62.
The core checks primality and normal form: a nonzero unit is below `p^prec`
and not divisible by p, with `p^prec <= 2^62`. Zero has unit and precision 0.
Invalid arguments return `#NUM!`. Constructors do not accept decimal text.

The harness checks registration and reconstructs values from the existing
fixture replay through both constructors. It compares version text with the
linked C API, and checks invalid scalar and normal-form inputs.
