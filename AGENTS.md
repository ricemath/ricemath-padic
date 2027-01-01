# AGENTS.md: rules for every agent and person working in this repository

`CLAUDE.md` points here. Read `PLAN.md` first (scope, design points C1 to C7, rows).

## 1. Sources (provenance)

1. Read only the sources in `PROVENANCE.md` (today: sympy and mpmath as value sources for the
   oracle; no text source was read for the formulas). To add a source: check its licence, then add a
   row to `PROVENANCE.md` first.
2. **Source denylist. Do not read, download, run or copy:** Numerical Recipes (any edition, book code
   or text), GSL, PARI/GP, Sage, FLINT and any other GPL or LGPL code. Papers, reports and books
   may be read only as item 6 allows.
3. No upstream code is ported. Write the Rust code new from the mathematics in the spec and the stub
   doc. Do not write code of the crates `padic` or `adic`, of PARI/GP or of Sage from memory.
4. Dependencies of the library: no dev-dependencies and no other ricemath crate without the owner's
   approval. The library may also depend on the shared number crate (alias `num_core`), the checked
   copy in `vendor/generated/num-core/`.
5. Code and comments name no build box, no person other than the copyright holder and the authors of
   cited sources, and no development branch.
6. Owner decision of 2026-12-25. Use only public academic papers, government publications, and open
   source works whose licence fits MIT OR Apache-2.0. Do not read or use a paid standard (ISO, IEC,
   ASTM and others), a draft or a copy of one, or code with a licence that conflicts with MIT or
   Apache-2.0. Trace each formula and number to a source that was read; a number from memory is not a
   source. A free paper gives us the formula, not the right to copy its text, tables or figures.
   A function whose only named source is a paid standard stays in `docs/missing-citations.txt` with
   the reason "only a paid standard; closed by the owner's decision of 2026-12-25". Do not extend it.
   Write "the formula is published in ..."; never write that a paper makes a work public domain.
7. A new public function comes with its entry in `docs/bibliography/functions.toml` and its section in
   `docs/methods/<module>.md`. `tools/bibliography.py --check` (in the gate) fails without them. After
   a change of the register run `python3 -I tools/bibliography.py --write`.

## 2. Fixture rule

1. Fixtures (`tests/fixtures/`) are made by `tools/oracle/gen_fixtures.py` from the definitions in
   `tools/oracle/formulas.py`. Never type a fixture value. Every result is exact; the check is
   equality.
2. Rows may not change `tests/fixtures/`, `tools/` or `tests/common/`. If a fixture looks wrong, or a
   row cannot be met with a correct method, report it in the commit message as `PLAN.md` ("Fixture
   rule for the rows") says. Do not "fix" the fixture to make a test pass.
3. `tests/fixtures/MANIFEST` holds the sha256 of the fixture file and of the generator sources.
   `tools/check_fixtures.py` (standard library, in the gate) finds a hand edit.
4. A validation route must not call the code under test. Route O and route S (Python integers and
   fractions) and route X (sympy) share no code with the crate. Route P is in the test files.
5. The fixture header names the generator, its version, the Python, sympy and mpmath versions and
   the date. The rules are in the header and in the helper docs of `tests/common/`.
6. The generator needs sympy. The gate does not run it and needs none of the Python packages.

## 3. One file set per row

1. A function row edits only its own module file (`src/<module>.rs`), creates its own test file
   (`tests/<module>.rs`) and edits its own spec file (`spec/<module>.yaml`). It adds nothing to
   `src/lib.rs`, `src/error.rs`, `src/padic.rs`, `src/modular.rs`, the seed modules (`valuation`,
   `convert`), `tests/common/`, `tools/`, `README.md`, `PLAN.md` or `Cargo.toml`. It may call the
   public API (`Padic` and its methods, the seed functions) and the crate-internal helpers
   (`crate::error::{invalid, no_value}`, `crate::modular::{mul_mod, pow_mod, inv_mod, is_prime,
   check_prime, prime_power, residue, split_valuation}`, `Padic::normalized`).
2. The stub module doc gives the signatures, the input rules, the precision rule and the method. Keep
   them exactly.
3. When the functions of a spec exist, set `status: implemented` in it. `tools/check_specs.py` checks
   this.
4. A row adds at most 800 lines outside `tests/fixtures/` and at most 3 new files. No `unsafe`, no
   `#[allow]` of a lint, no `todo!()`, no `unimplemented!()`, no allocation in `src/`. Indexing is
   denied in `src/` (`clippy::indexing_slicing`): use `get`, `get_mut` or iterators. Exception: the crates `capi/` (the C library) and `wasm/` (the WebAssembly module) use `unsafe` only at the C and WebAssembly boundaries, each time with a `// SAFETY:` comment; the core crate keeps `unsafe_code = "forbid"`.
5. A row puts each new file in a folder (`src/`, `tests/`, `spec/`, `docs/`, `examples/`). A new file
   in the repository root is not saved by the factory. Every root file of release 0.1 is in the seed.
6. A file that `tools/gate.sh` compares (for example `docs/validation-report.json`) is committed by
   the row that makes it.
7. Start with the failing test. A new test must fail without the code of its row.
8. Unit tests inside `src/` also run in the no_std mode: no `std` items there. Test files in
   `tests/` may use `std`.
9. A test file starts with a `//!` line and includes the helpers with `#[cfg(test)] mod common;`.

## 4. Lint rule (lint standard v1)

1. This crate follows lint standard v1 (`tools/lint/`, the `[workspace.lints.*]` tables of
   `Cargo.toml`, `.cargo/config.toml`). New code passes it, and no row weakens `tools/lint/` or the
   lint tables.
2. An exception is `#[expect(<lint>, reason = "...")]` on the smallest item, never `#[allow]`; each
   one adds its count to `tools/lint/baseline.txt` in the same change. The baseline only shrinks.
   `tools/lint/check_lints.py` (in the gate) checks this.
3. Convert integers with `try_from`/`from`, not `as` (the pedantic cast lints).
4. Ada rows (the crate in `ada/`) edit only `ada/`, and they do not edit `tools/gate.sh`: the first Ada
   row added all Ada steps. An Ada lint exception is `pragma Warnings (Off, "<text>")` or
   `pragma Annotate (GNATcheck, Exempt_On, "<rule>", "<reason>")` on the smallest span, each with a
   one-line reason in a comment. A unit with float arithmetic has `SPARK_Mode => Off` with a one-line
   reason. Never weaken `ada/ricemath_padic.gpr` switches or `ada/gnatcheck.rules`.

## 5. Citation rule

1. A citation has a source, a locator and a `read` value: `direct` (the author of the spec read it),
   `via` (taken from another source, named in `via`) or `none` (no source text was read).
2. Never write an equation number, page, section, table, DOI or locator that you did not read. A
   missing locator is written `missing`. In the seed every citation is `read: none`: the books of
   Gouvea, Koblitz, Robert, Cohen and Serre and the papers of Morita (1975) and Wang (1981) were not
   read (they were not on the machine of the seed session).

## 6. Quality rules

1. Rust API Guidelines, `rustfmt`, `clippy` with the lint tables of `Cargo.toml` as errors, standard
   names and layout.
2. The crate is `no_std` without the default feature `std`. It allocates nothing and uses no float.
   Every result is exact: residues in `u64`, products in `u128`; an overflow is `Error::NoValue`,
   never a wrong value.
3. Every public function has a spec in `spec/` with the routes O, X and P, tested through
   `tests/common/` and the test file of the spec (where no library has the function, route X says
   `none` and route S and P take its place).
4. `tools/gate.sh` must end with the line `GATE GREEN` before you hand work in. It runs cargo
   `--offline --locked`. All tools, targets and modules named in its startup check are required;
   a missing prerequisite prints `MISSING TOOL: name` and exits 1.
5. Keep builds small and CPU-limited: `nice -n 10`, `-j 2` (the gate does this). Run no other
   project's tests.
6. Do not publish, push, or create remote repositories. The owner does the first publish.
7. The Go module `go/` ports the public API with the Go standard library only (no `require`, no `go.sum`); Go rows edit only `go/` (the document row also `docs/go.md` and `README.md`), may add up to 6 new files, keep the Go steps of `tools/gate.sh` green, write a lint exception only as `//nolint:<linter> // reason`, and write `T(x*y) + z` where a product feeds a sum.
8. The Perl dist `perl/` (Math::RiceMath::Padic) is a pure-Perl port with no runtime dependency outside the Perl core (tests use Test2::V0); Perl rows edit only `perl/` (the document row also `docs/perl.md` and `README.md`), add at most 6 new files, keep the Perl steps of `tools/gate.sh` green, and write a lint exception only as `## no critic (Policy::Name) -- reason`.

9. The MATLAB/Octave functions (`ricemath.padic`) call the C library through one MEX gateway; `tools/matlab/gen_mex.py` writes `matlab/generated/` (never edit it by hand; a row that changes the C header reruns it); MATLAB rows edit only `matlab/` and that generator (the document row also `docs/matlab.md` and `README.md`), add at most 6 new files, keep the MATLAB steps of `tools/gate.sh` green, and write a lint exception only as `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.

10. The Excel add-in `excel/` holds Office.js custom functions over the wasm wrapper (erasable TypeScript, no runtime dependency, namespace `PADIC`); Excel rows edit only `excel/` (the document row also `docs/excel.md` and `README.md`), add at most 6 new files, keep every file prettier clean and the Excel steps of `tools/gate.sh` green, never run `npm install` in the gate, and write a lint exception only as `// eslint-disable-next-line <rule> -- <reason>`.

11. The XLL `excel-xll/` is C over the static library of `capi/` with its own Excel C API declarations (`excel-xll/src/xll_abi.h`); never add, read or copy a Microsoft SDK file; XLL rows edit only `excel-xll/` (the document row also `docs/excel-xll.md` and `README.md`), add at most 6 new files, keep the XLL steps of `tools/gate.sh` green, and write a lint exception only as `// NOLINT(<check>): <reason>` or `// cppcheck-suppress <id> ; <reason>`.

12. Java rows edit `java/`, the Java steps of `tools/gate.sh`, and the user-page links.
    Use Java 22 FFM without JNI or third-party packages. Tests are plain Java main programs.
    Keep native memory inside a confined Arena per call and copy all results and error details.

## 7. Where things are

| Path | Content |
|---|---|
| `PLAN.md` | Scope, design points, routes, rows, later work |
| `src/error.rs`, `src/padic.rs`, `src/modular.rs` | The shared API: the error type, the `Padic` type, the modular helpers (seed; rows do not edit) |
| `src/valuation.rs`, `src/convert.rs` | Valuations and conversions (seed) |
| `src/<module>.rs` | One module per row; the stub doc names its row, signatures, rules and method |
| `tests/common/` | Fixture reader and replay helper (seed; rows do not edit) |
| `tests/fixtures/` | Generated reference values and their MANIFEST |
| `tools/oracle/` | The oracle formulas (Python integers and fractions) and the fixture generator (sympy route X) |
| `tools/lint/` | Lint standard v1: configuration, `check_lints.py`, the baselines |
| `spec/` | One spec per function module |
| `kotlin/`, `php/`, `swift/`, `vb/` | Each folder has its package, its tests, its page and its own `gate.sh`; a task of one language changes only its folder and its generator in `tools/` |
| `docs/` | Generated reports (made by rows) |

## C library error details
The last argument of each fallible C export is caller-owned `detail`; null is allowed.
`rm_padic_error_kind`, `rm_padic_error_kind_name` and `rm_padic_version` have no detail argument.
Carry errors as `Fault`; each export ends with `finish`, after panic containment.
Order: null checks, conversions, core call, outputs on success, detail write, return.
The code identifies the C argument; `field` gives the core name, for example `unit` of an invalid `rm_padic_value`.
No error state is stored between calls; each call in progress uses its own detail struct.

## One file for each writer

Many tasks run side by side, and two tasks never write the same file. The folder NAME.d/ makes the file NAME.EXT:
`python3 -I tools/parts.py --write` joins `_frame.EXT` and the parts. Run it before you read a joined file or run a tool alone.
Never commit a joined file and never change a `_frame` file: write your own part. WRITER is the name of your module or language;
a later task for the same module uses the last part of its own task name. A part that says the same key as the frame replaces it.

| For | Your file |
|---|---|
| a source that was read | `PROVENANCE.d/WRITER.KEY.md` (one table row) and `docs/bibliography/works.d/WRITER.KEY.toml` |
| a remark on the sources | `PROVENANCE.d/WRITER.md` |
| the change log | `CHANGELOG.d/WRITER.md` (lines that start with `- `) |
| the register of the functions | `docs/bibliography/functions.d/WRITER.toml` |
| a function with no source | `docs/missing-citations.d/WRITER.txt` (`name<TAB>reason`; `-name` removes a line of another file) |
| lint exceptions | `tools/lint/baseline.d/WRITER.txt` (`PATH COUNT`; `-PATH` removes a line) |
| a gate step | `tools/gate.d/NN-WRITER.sh` |
| the rules of a language folder | `AGENTS.md` in that folder |

A function cites only works of its own WRITER, of `seed` or of the frame. When another module has the source already, write your
own file with the same KEY; the join keeps one. src/lib.rs, Cargo.toml, Cargo.lock, README.md, the pages in docs/ and this file have no part: only a
task whose text names the file changes it, and two such tasks never run at the same time. A task for a new module needs a task
before it that adds the empty module to src/lib.rs.
A Rust test that reads a joined file gets the text at run time from `python3 -I tools/parts.py --show NAME` (std::process::Command, current_dir CARGO_MANIFEST_DIR); no `include_str!` and no read_to_string of a joined file, because `cargo test --offline` must pass in a fresh clone where `tools/parts.py --write` never ran.
A test that reads files outside of the package gets a line `"!/tests/NAME.rs"` in `include` of Cargo.toml when it cannot pass in the package.
After a merge of the base that stops in a joined file or in a `_frame` file: take the side of the base (a joined file is not in
git), and put the lines that your branch added into your own part. In src/MODULE.rs of your module take the side of your branch.

## Number forms

Each public function with real numbers has the forms `name` (`f64`), `name_f32`, `name_u` (measured numbers) and `name_ratio`
(integers of 32 and 64 bits and exact ratios). `tools/gen_number_forms.py --write MODULE` writes `name_f32` and `name_ratio` to
src/generated/ and the list to docs/number-forms/MODULE.tsv. Edit only the columns formula, example and reason of that list. Never
edit a generated file. When you change a public function, run `--write` for its module, then `--join` when
docs/number-forms.tsv exists.
In the files of tools/exact_scope.txt an exact number is a fraction of two integers, never rounded decimal text; `tools/check_exact_numbers.py` stops the gate on each other decimal literal.
A task that adds a source file with new functions adds its path to tools/exact_scope.txt.

The gate runs `tools/random_check.py`; see `docs/random-input-check.md` for seed replay, number-form limits and the input lists in `tools/random_inputs.d/`.
