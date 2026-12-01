"""Gate check of the function docs (standard library only): python3 -I tools/lint/check_fn_docs.py.

Each `pub fn` of src/**/*.rs (also `pub const fn` and the like) has a `///` block with the
headings `# Usage`, `# Examples` and `# See also`, and `# Errors` when it returns a Result.
A heading inside a code fence does not count. `pub(crate)` items are not public. An optional
argument names another crate root.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
PUB_FN = re.compile(r'^\s*pub\s+(?:(?:const|async|unsafe|extern(?:\s+"[^"]*")?)\s+)*fn\s+(\w+)')
SECTIONS = ["Usage", "Examples", "See also"]


def doc_block(lines: list[str], index: int) -> list[str]:
    """Return the `///` lines above line `index`, skipping attributes and plain comments."""
    docs: list[str] = []
    i = index - 1
    while i >= 0:
        line = lines[i].strip()
        if line.startswith("///"):
            docs.append(line[3:].strip())
        elif line.endswith("]") and not line.startswith("//"):
            # The end of an attribute, which may span several lines.
            while i >= 0 and not lines[i].strip().startswith("#["):
                i -= 1
        elif not line.startswith("//") or line.startswith("//!"):
            break
        i -= 1
    return docs[::-1]


def headings(docs: list[str]) -> set[str]:
    """Return the level-one headings of a doc block that are outside code fences."""
    found = set()
    fenced = False
    for line in docs:
        if line.startswith(("```", "~~~")):
            fenced = not fenced
        elif not fenced and line.startswith("# "):
            found.add(line[2:].strip())
    return found


def returns_result(lines: list[str], index: int) -> bool:
    """Tell whether the signature that starts at line `index` returns a Result."""
    signature = ""
    for line in lines[index:]:
        code = line.split("//", 1)[0].rstrip()
        signature += " " + code.split("{", 1)[0]
        if "{" in code or code.endswith(";"):
            break
    depth = 0
    # The return arrow is the one outside all parentheses: an argument may have its own.
    for i, char in enumerate(signature):
        depth += {"(": 1, ")": -1}.get(char, 0)
        if depth == 0 and signature.startswith("->", i):
            returned = re.split(r"\bwhere\b", signature[i + 2:])[0]
            return re.search(r"\bResult\b", returned) is not None
    return False


def check_file(path: pathlib.Path, where: str) -> tuple[int, list[str]]:
    """Return the number of public functions of a file and one message for each bad one."""
    lines = path.read_text(encoding="utf-8").splitlines()
    count = 0
    errors = []
    for index, line in enumerate(lines):
        match = PUB_FN.match(line)
        if not match:
            continue
        count += 1
        required = SECTIONS + (["Errors"] if returns_result(lines, index) else [])
        found = headings(doc_block(lines, index))
        missing = [f"# {s}" for s in required if s not in found]
        if missing:
            errors.append(f"{where}:{index + 1}: pub fn {match[1]}: missing {', '.join(missing)}")
    return count, errors


def main() -> int:
    """Run the check; return the exit code."""
    root = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT
    count = 0
    errors: list[str] = []
    for path in sorted((root / "src").rglob("*.rs")):
        found, bad = check_file(path, path.relative_to(root).as_posix())
        count += found
        errors += bad
    if count == 0:
        errors.append(f"no pub fn found under {root / 'src'}")
    for e in errors:
        print(f"check_fn_docs: {e}", file=sys.stderr)
    if errors:
        return 1
    print(f"check_fn_docs: {count} public functions, all sections present")
    return 0


if __name__ == "__main__":
    sys.exit(main())
