"""Write python/README.md from the function page and the Python stub."""

import ast
import re
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(tempfile.gettempdir()) / "gen"))
sys.path.insert(0, "tools")
from check_pages import FOOTER, LANGUAGES, MARK
from run import run

from examples import EX

BASE = "https://github.com/ricemath/ricemath-padic/blob/main/"
fn = Path("docs/pages/functions.md").read_text(encoding="utf-8")
full = fn
fn = fn.split("## Methods of the `Padic` type")[0]
intro = re.search(r"## In plain words\n\n(.+?)\n\n", fn, re.DOTALL).group(1)

stub = ast.parse(Path("python/pyrmathpadic/__init__.pyi").read_text(encoding="utf-8"))
SIG = {}
for node in stub.body:
    if isinstance(node, ast.FunctionDef) and not node.name.startswith("_"):
        args = [(a.arg, ast.unparse(a.annotation)) for a in node.args.args]
        SIG[node.name] = (args, ast.unparse(node.returns))
SIG["pow"] = ([("x", "Padic"), ("e", "int")], "Padic")

cats = []
for part in re.split(r"^## ", fn, flags=re.MULTILINE)[1:]:
    head, _, body = part.partition("\n")
    if "### " not in body:
        continue
    pre, *subs = re.split(r"^### ", body, flags=re.MULTILINE)
    funcs = []
    for s in subs:
        name, _, text = s.partition("\n")
        funcs.append((name.strip(), text))
    cats.append((head.strip(), pre.strip(), funcs))


def field(text: str, label: str) -> str:
    """Return the text of one labelled field, on one line."""
    pattern = r"\*\*" + re.escape(label) + r"\*\*\s*(.+?)(?:\n\s*\n|\n---|\Z)"
    m = re.search(pattern, text, re.DOTALL)
    return " ".join(m.group(1).split()) if m else ""


METHODS = full.split("## Methods of the `Padic` type")[1]
METHOD_VAL = field(METHODS.split("### valuation")[1], "In plain words:")


def py(text: str) -> str:
    """Rewrite the Rust spellings in a text as Python spellings."""
    text = text.replace("`x.precision()`", "`x.prec`").replace("`true`", "`True`")
    return text.replace("`false`", "`False`")


UNIT = {"prec": "digits", "out": "list that the call fills", "val": "power of `p`"}
missing = []


def inputs_table(name: str, inputs: str, args: list[tuple[str, str]]) -> str:
    """Return the table of the inputs of one function."""
    chunks = re.split(r"(?<=\.) (?=`\w+`(?: and `\w+`)?: )", py(inputs))
    meaning = {}
    for ch in chunks:
        m = re.match(r"((?:`\w+`(?: and )?)+): (.*)", ch)
        if m:
            for n in re.findall(r"`(\w+)`", m.group(1)):
                meaning[n] = m.group(2)
    rows = ["| Name | Type | Unit | Meaning | Limits |", "| --- | --- | --- | --- | --- |"]
    for a, t in args:
        text = meaning.get(a)
        if text is None:
            missing.append((name, a, inputs))
            text = "see the call"
        m = re.match(r"(.*?)(?:, |\. )(.*)", text)
        mean, lim = (m.group(1), m.group(2).rstrip(".")) if m else (text.rstrip("."), "none")
        rows.append(f"| `{a}` | `{t}` | {UNIT.get(a, 'none')} | {mean} | {lim} |")
    return "\n".join(rows)


out = []
out.append("# pyrmathpadic\n")
out.append(LANGUAGES + "\n")
out.append(intro + "\n")
out.append("`pyrmathpadic` brings this library to Python. "
           "Every result is exact, at a stated precision. "
           "You need no knowledge of Rust.\n")
out.append(f"""## Install

```sh
pip install pyrmathpadic
```

- Python 3.11 or later is required.
- The wheel is one file for each platform: Linux (x86_64 and aarch64), \
macOS (x86_64 and arm64) and Windows (x64).
- The wheel has no runtime dependency.
- Import the package with this line:

```python
import pyrmathpadic as padic
```

Read the [install guide]({BASE}docs/python-install.md), the [wheel \
notes]({BASE}docs/python-wheels.md) \
and the [Python notes]({BASE}docs/python-notes.md).
""")

QS1 = """import pyrmathpadic as padic

print(f"valuation of 250 at 5: {padic.valuation(5, 250)}")
x = padic.from_rational(5, 1, 3, 4)
print(f"unit: {x.unit}, precision: {x.prec}")
digits = [0] * 8
count = padic.digits(x, digits)
print(f"digits: {digits[:count]}")
print(f"fraction: {padic.to_rational(x)}")
"""
QS2 = """import pyrmathpadic as padic

try:
    padic.valuation(5, 0)
except padic.NoValueError as error:
    print(f"error: {error.reason}")
"""
ER1 = """import pyrmathpadic as padic

try:
    padic.valuation(5, 0)
except padic.PadicError as error:
    print(type(error).__name__, error.kind_name, error.reason)
    print(error.status, error.kind, error.name, error.position)
"""
ER2 = """import pyrmathpadic as padic

try:
    padic.valuation(4, 12)
except ValueError as error:
    print(type(error).__name__, error.reason)
"""


def block(code: str) -> str:
    """Run a program and return it with its output, as two fenced blocks."""
    rc, o, e = run(code)
    assert rc == 0, (code, e)
    return f"```python\n{code.rstrip()}\n```\n\n```text\n{o.rstrip()}\n```\n"


out.append("## Quick start\n")
out.append("This program finds a valuation, expands the fraction 1/3 in base 5 "
           "and rebuilds the fraction.\n")
out.append(block(QS1))
out.append("This program shows an error. The valuation of 0 does not exist, "
           "so the call raises `NoValueError`.\n")
out.append(block(QS2))

out.append("## Functions\n")
out.append("All numbers are dimensionless. The letter `p` is a prime. The value `prec` is a number "
           "of base-p digits, and `p**prec <= 2**62`. "
           "A p-adic number is `Padic(p, unit, val, prec)`. It is the value `p**val * unit + "
           "O(p**(val + prec))`. "
           "A function that writes many values takes an `out` list and returns the count of values "
           "that it wrote. "
           "The package has no `_f32` form of any function: all numbers are Python `int` values.\n")
out.append("This index links each function to its section.\n")
for head, _, funcs in cats:
    links = ", ".join(f"[`{n}`](#{n})" for n, _ in funcs if n in SIG)
    out.append(f"- **{head}:** {links}")
out.append("")
shown = set()
for _, _, funcs in cats:
    for n, text in funcs:
        if n not in SIG:
            continue
        args, rtype = SIG[n]
        sig = f"def {n}({', '.join(f'{a}: {t}' for a, t in args)}) -> {rtype}"
        res = py(field(text, "Result:"))
        fails = py(field(text, "It fails when:"))
        ovf = "An integer outside its C range raises `OverflowError`: use a smaller number."
        if "never fails" in fails.lower():
            err = "None. This function raises no package error. " + ovf
        else:
            err = (f"It fails when: {fails} Cause and fix: `InvalidInputError` (also a "
                   f"`ValueError`) means that an input is not valid: correct the input. "
                   "`NoValueError` (also an `ArithmeticError`) means that the inputs are valid but "
                   "the result has no value: use other inputs. " + ovf)
        extra = " Fields of `Padic`: see [Number types](#number-types)." if rtype == "Padic" else ""
        out.append(f"### `{n}`\n")
        out.append(f"- **In plain words:** {field(text, 'In plain words:')}")
        out.append(f"- **Call:** `{sig}`")
        out.append("- **Inputs:**\n")
        out.append(inputs_table(n, field(text, "Inputs:"), args) + "\n")
        out.append(f"- **Result:** `{rtype}`. {res}{extra}")
        out.append(f"- **Errors:** {err}")
        out.append("- **Example:**\n")
        out.append(block("import pyrmathpadic as padic\n\n" + EX[n]))
        out.append(f"- **Method:** {field(text, 'Method:')}")
        if n == "valuation":
            out.append(f"- **See also:** the Rust method `valuation` of `Padic` is the field `val` "
                       f"in Python. In plain words: {METHOD_VAL}")
        out.append("")
        shown.add(n)
assert shown == set(EX), set(EX) ^ shown

out.append("## Errors\n")
out.append("A failed call raises a subclass of `PadicError`. Catch `PadicError` for every package "
           "error.\n")
out.append(block(ER1))
out.append("The error classes:\n")
out.append("- `InvalidInputError` (also a `ValueError`): an input is not valid, for example `p` is "
           "not a prime.\n"
           "- `NoValueError` (also an `ArithmeticError`): the input is valid, but the result has "
           "no value.\n"
           "- `NullPointerError`, `PanicError` and `UnknownError`: errors from the library layer. "
           "You do not expect them.\n"
           "- `LibraryNotFoundError` (also an `OSError`): the package did not find its compiled "
           "library. Reinstall the wheel.\n"
           "- `OverflowError` (built in): an integer is too big for its C type. The error comes "
           "before the call.\n")
out.append("An error has these attributes:\n")
out.append("- `status`: the numeric status code.\n- `kind`: the `Kind` value, for example "
           "`Kind.NO_VALUE`.\n"
           "- `kind_name`: the name of the kind, as text.\n- `name`: the name of the input that "
           "the error is about.\n"
           "- `reason`: a sentence that tells the cause.\n- `position`: the position in a list, or "
           "`None`.\n")
out.append("Because `InvalidInputError` is also a `ValueError`, you can catch it with the built-in "
           "class:\n")
out.append(block(ER2))
out.append("The [Python guide](" + BASE + "docs/python.md) explains how the package works "
    "inside.\n")

out.append("""## Number types

- All numbers that you give are Python `int` values. All results are exact integers.
- `Padic(p, unit, val, prec)`: a p-adic number. The field `p` is the prime. The field `unit` is \
the digits as one integer that `p` does not divide (0 for a zero). The field `val` is the power of \
`p` in front. The field `prec` is the count of known digits. The value is `p**val * unit + \
O(p**(val + prec))`.
- `Vertex(degree, valuation)`: one corner of a Newton polygon. The field `degree` is the power of \
`x`. The field `valuation` is the valuation of that coefficient.
- `RootValuation(numerator, denominator, multiplicity)`: the valuation `numerator / denominator` \
of a group of roots, and how many roots have it.
- A function that gives several values takes an `out` list and returns the count of values that it \
wrote.
- A function that gives a fraction gives a `tuple` of two `int` values.
""")

out.append(f"""## Accuracy

The tests compare results for equality, with no tolerance. The largest error is 0 for every \
compared result.
The validation report counts 4315 reference rows over 26 functions.
3347 rows equal an exact Python oracle, and 968 rows expect an error.
Read the [validation report]({BASE}docs/validation-report.json) for all numbers.
""")

out.append(f"""## Release notes

Newest first. The [full change log]({BASE}CHANGELOG.md) has all notes.

### Unreleased

- No user-visible change after 0.1.1 yet.

### 0.1.1 (2026-12-10)

- First release of `pyrmathpadic` on PyPI. It has the same functions as the Rust crate \
`ricemath-padic` 0.1.1.
- The wheel is one abi3 file for each platform and needs Python 3.11 or later.

### 0.1.0 (Rust crate only, 2026-12-08)

- The first release of the Rust crate. It has no Python package. The functions of this release are \
all in `pyrmathpadic` 0.1.1.
""")

out.append("## Help\n")
out.append("Report a fault or ask a question on the [issues "
           "page](https://github.com/ricemath/ricemath-padic/issues).\n")
out.append("---\n" + FOOTER + "\n\n" + MARK + "\n")
Path("python/README.md").write_text("\n".join(out), encoding="utf-8")
print("missing:", missing)
