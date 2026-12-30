# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| sympy | 1.14.0 | BSD-3-Clause | documentation | route X values: `multiplicity`, `factorial`, `binomial`, `mod_inverse`, `sqrt_mod`, `nthroot_mod`, `polynomial_congruence`; route S `digits`; `isprime` and `prevprime` for the test primes |
| mpmath | 1.3.0 | BSD-3-Clause | documentation | imported by sympy; version recorded in the fixture header |
| Gouvea, p-adic Numbers; Koblitz, p-adic Numbers, p-adic Analysis, and Zeta-Functions; Robert, A Course in p-adic Analysis; Cohen, A Course in Computational Algebraic Number Theory; Serre, A Course in Arithmetic | as published | books (cite) | text | the definitions, Hensel's lemma, the logarithm, exponential and gamma, square roots; not read for the seed (`read: none`) |
| Morita (1975); Wang (1981) | as published | papers (cite) | text | the p-adic gamma function, rational reconstruction; not read for the seed (`read: none`) |
| Mahler (1958); Granville, Binomial coefficients modulo prime powers | as published | papers (cite) | text | the Mahler interpolation series (`spec/mahler.yaml`); binomial and factorial residues modulo prime powers (`spec/factorial_padic.yaml`); not read (`read: none`) |
| crates `padic`, `adic` | not checked | not checked | documentation only, after a licence check | named by the plan as prior work; not on the machine of the seed (no network action), not read |
| PARI/GP, Sage, FLINT | not installed | GPL / LGPL | nothing | named as other p-adic software; GPL or LGPL: do not read or run (owner decision D9) |
<!-- parts -->

| Microsoft Excel C API reference (public documentation on Microsoft Learn) | public reference | interoperability facts only (owner-approved) | no source fetched or read in this row | used for interoperability facts only; no documentation text, SDK header (xlcall.h) or sample code is copied; the Excel XLL SDK files are not used. Owner-approved 2026-12-04. |

The Rust code is written new from the mathematical definitions. The method details (the normal form,
the capped relative precision rules, the Miller-Rabin bases, the stop rules of the series, the gamma
cap and the root choices) were written in the seed session and checked against the oracle.

The Python packages were called for values with the system Python of the seed machine (3.14.4);
their source was not read to write the Rust code or the oracle. The oracle environment
`ricemath-oracles` was not used: it has no sympy, and no package in it has p-adic functions.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL,
PARI/GP, Sage, FLINT and any other GPL or LGPL code. Their existence may be named; their text and
code may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library,
of Numerical Recipes, or of the crates `padic` and `adic` while writing this repository. Nothing was
downloaded. Books and papers are cited with `read: none`.

## Citation table

The specs in `spec/` cite these works. The "Read" column tells what text was read. `none` means that no source text was read.

| Work | Cited for | Read |
|---|---|---|
| Gouvea, F. Q., *p-adic Numbers: An Introduction* | definitions of p-adic numbers | none |
| Koblitz, N., *p-adic Numbers, p-adic Analysis, and Zeta-Functions* | logarithm, exponential and gamma | none |
| Robert, A. M., *A Course in p-adic Analysis* | Hensel's lemma, square roots | none |
| Serre, J.-P., *A Course in Arithmetic* | quadratic forms, Hilbert symbol | none |
| Cohen, H., *A Course in Computational Algebraic Number Theory* | algorithms | none |
| Morita, Y., *A p-adic analogue of the Gamma function* (1975) | the p-adic gamma function | none |
| Wang, P. S., *A p-adic algorithm for univariate partial fractions* (1981) | rational reconstruction | none |
| Mahler (1958); Granville, *Binomial coefficients modulo prime powers* | Mahler series; binomial and factorial residues | none |
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
