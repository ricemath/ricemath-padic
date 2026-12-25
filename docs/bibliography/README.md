# Source register

This folder says where the method of each public function comes from. `tools/bibliography.py` reads it.

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind` (paper, book,
  standard, report, dataset, web, code), `authors` (list), `title`, `year`; when they exist `container`,
  `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; `checked` = where the data were checked
  and the date, or "no".
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`. `["Type::*"]`
  covers the plain accessors of a type. Keys: `kind`, `method` = `docs/methods/<module>.md#<heading>`,
  `refs` = list of `{work, locator, read, via, role}`, `note`. `read` is `direct`, `via` (then `via` is the key
  of the work that was read) or `none`. `role` is formula, algorithm, constants, range or see-also.
- `kind`: published, textbook, derived, definition, algorithm, constants, or same-as (a bulk, `_u`, `_into`
  or typed form; `of` = the plain function; no refs).
- `../methods/<module>.md`: one section for each function that is not same-as. It says what the function
  calculates, the equation, the steps of the code, the range and errors, and the source or derivation. A
  section of a `definition` or `derived` function has a line that starts with `Definition:` or `Derivation:`.
- `../missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete.
  `first-gaps.txt` holds the names at the start; it only gets shorter.

A function is complete when it is `definition` or `derived` with its definition or full derivation in the
section; or another kind with one ref that has a locator and `read` direct or via; or same-as a complete
function. Fitted coefficients cannot be derived. A work that nobody read has `read: none` and
`locator: "missing"`. Never write a page, equation or locator that you did not read.

`python3 -I tools/bibliography.py --write` writes `works.bib`, `docs/pages/bibliography.md`, the
`# References` part of each rustdoc, the `Sources` lines of `docs/pages/functions.md` and one README line.
`--check` (in the gate) fails when the register and the written files do not agree. Its tests are in
`tests/bibliography/`.
