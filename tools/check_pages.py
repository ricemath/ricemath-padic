"""Check the user pages: docs/pages/functions.md and every page with the user-page line."""
import re
import sys
from pathlib import Path

MARK = "<!-- user-page -->"
BASE = "https://github.com/ricemath/ricemath-padic/blob/main/"
LANGS = [("Rust", "README.md"), ("Go", "go/README.md"), ("Python", "python/README.md"),
         ("JavaScript and TypeScript", "wasm/js/README.md"), ("C", "docs/c-api.md"),
         ("R", "r/README.md"), ("Perl", "docs/perl.md"),
         ("Java", "java/README.md"), ("Ada", "docs/ada.md"),
         ("Kotlin", "kotlin/README.md"),
         ("Fortran", "fortran/README.md"), ("COBOL", "cobol/README.md"),
         ("MATLAB and Octave", "docs/matlab.md"),
         ("C# and .NET", "csharp/README.md"),
         ("Excel", "docs/excel.md"), ("PHP", "php/README.md"),
         ("Swift", "swift/README.md"),
         ("Visual Basic", "vb/README.md"),
         ("Blood", "blood/README.md")]
LANGUAGES = "**Languages:** " + " | ".join(
    f"[{n}]({u if u.startswith('http') else BASE + u})" for n, u in LANGS)
FOOTER = (
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence]("
    + BASE + "LICENSE-MIT) or the "
    "[Apache Licence 2.0](" + BASE + "LICENSE-APACHE), at your option.")
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture", "route O",
          "route X", "not yet published", "names no overlap"]
NOT_HERE = re.compile(r"^Not in this language:\s*(.*)$", re.MULTILINE)
PLAIN = re.compile(r"\*\*In plain words:\*\*\s*(.+?)(?:\n\s*\n|\Z)", re.DOTALL)
SKIP_NOTES = ("functions.md", "under-construction.md")
PREP = "<!-- package: in preparation -->"


def norm(name: str) -> str:
    """Lowercase a name and drop each character that is not a letter or a digit."""
    return re.sub(r"[^a-z0-9]", "", name.lower())


def crate_functions(lib_text: str) -> list[str]:
    """Return the public function names re-exported at the crate root."""
    names = []
    for block in re.findall(r"pub use \w+::(\{[^}]*\}|\w+);", lib_text):
        names += [n for n in re.findall(r"\w+", block) if n == n.lower()]
    return names


def sections(text: str) -> dict[str, str]:
    """Map the normalized header name to the plain-words paragraph ('' when missing)."""
    out = {}
    for part in re.split(r"^### ", text, flags=re.MULTILINE)[1:]:
        head, _, body = part.partition("\n")
        m = PLAIN.search(body.split("\n## ")[0])
        out[norm(head.strip("` ()"))] = " ".join(m.group(1).split()) if m else ""
    return out


def check_functions(text: str, names: list[str]) -> list[str]:
    """Return the faults of functions.md against the crate function names."""
    found = sections(text)
    faults = []
    for n in names:
        if norm(n) not in found:
            faults.append("functions.md: no ### header for " + n)
        elif not found[norm(n)]:
            faults.append("functions.md: no 'In plain words' paragraph for " + n)
    return faults


def headers(text: str) -> set[str]:
    """Return the normalized header names of a page."""
    return {norm(h.strip("` ()")) for h in re.findall(r"^#+ +(.+)$", text, flags=re.MULTILINE)}


def check_page(name: str, text: str, plain: dict[str, str],
               languages: str = LANGUAGES, footer: str = FOOTER) -> list[str]:
    """Return the faults of one page; a page without the user-page line is not checked."""
    if MARK not in text:
        return []
    f = []
    if languages not in text:
        f.append("the Languages line is missing")
    if footer not in text:
        f.append("the footer is missing")
    if Path(name).name not in SKIP_NOTES and "## Release notes" not in text:
        f.append("'## Release notes' is missing")
    body = text.split("\n## Technical notes", maxsplit=1)[0]
    f += ["banned text: " + b for b in BANNED if b in body]
    if Path(name).name in SKIP_NOTES or PREP in text:
        return [name + ": " + x for x in f]
    absent = {norm(w) for line in NOT_HERE.findall(text) for w in re.findall(r"[\w]+", line)}
    heads = headers(text)
    flat = " ".join(text.split())
    for key, para in plain.items():
        hit = key in heads or ("new" + key) in heads
        if hit and para not in flat:
            f.append(f"the plain words of {key} differ from functions.md")
        if not hit and key not in absent:
            f.append(f"function {key} is missing (add a section or a 'Not in this language:' line)")
    return [name + ": " + x for x in f]


def self_test() -> int:
    """Run the self-test cases; return 0 when all pass."""
    plain = {"alpha": "Plain A.", "betafn": "Plain B."}
    page = (
        "# T\n\n" + LANGUAGES + "\n\n### Alpha\n\n**In plain words:** Plain A.\n\n"
        "### NewBetaFn\n\n**In plain words:** Plain B.\n\n## Release notes\n\nx\n\n"
        + FOOTER + "\n\n" + MARK + "\n")
    prep = ("# K\n\n" + LANGUAGES + "\n\n" + PREP + "\nThe K package is in preparation.\n\n"
            "## Release notes\n\nNo release yet.\n\n---\n" + FOOTER + "\n\n" + MARK + "\n")
    cases = [
        (page, False),
        (page.replace("Plain A.", "Other."), True),
        (page.replace(FOOTER, ""), True),
        (page.replace("### NewBetaFn", "### Gamma"), True),
        (page.replace("## Release notes", "## Notes"), True),
        (page.replace("\nx\n", "\nfixture\n"), True),
        (page.replace(LANGUAGES, ""), True),
        (page.replace("### NewBetaFn\n\n**In plain words:** Plain B.",
                      "Not in this language: beta_fn"), False),
        (page.replace("\nx\n", "\n## Technical notes\n\nfixture\n"), False),
        ("no marker", False),
        (prep, False),
        (prep.replace(PREP, ""), True),
    ]
    for i, (text, bad) in enumerate(cases):
        got = bool(check_page("p.md", text, plain))
        if got != bad:
            print(f"self-test case {i} failed")
            return 1
    one = "### a\n\n**In plain words:** X.\n"
    if not check_functions(one, ["a", "b"]) or check_functions(one, ["a"]):
        print("self-test of functions failed")
        return 1
    if not check_functions("### a\n\ntext\n", ["a"]):
        print("self-test of empty plain words failed")
        return 1
    print("check_pages self-test ok")
    return 0


def read(path: str) -> str:
    """Return the text of a file."""
    return Path(path).read_text(encoding="utf-8")


def main() -> int:
    """Check all pages; return 1 when a fault is found."""
    if "--self-test" in sys.argv:
        return self_test()
    names = crate_functions(read("src/lib.rs"))
    fn_text = read("docs/pages/functions.md")
    faults = check_functions(fn_text, names)
    plain = {k: v for k, v in sections(fn_text).items() if k in {norm(n) for n in names}}
    pages = ["java/README.md", "csharp/README.md", "README.md", "python/README.md", "r/README.md",
             "wasm/js/README.md", "go/README.md",
             "fortran/README.md", "cobol/README.md",
             "kotlin/README.md", "php/README.md", "swift/README.md", "vb/README.md",
             "blood/README.md"]
    pages += sorted(str(q) for q in (*Path("docs").glob("*.md"), *Path("docs/pages").glob("*.md")))
    for p in pages:
        if Path(p).exists():
            faults += check_page(p, read(p), plain)
    for x in faults:
        print("check_pages: " + x)
    if not faults:
        print(f"check_pages ok ({len(names)} functions)")
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
