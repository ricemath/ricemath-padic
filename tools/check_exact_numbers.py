# Exact numbers use integer fractions; cited marks measurements, exact-ok marks limits or tables.
"""Check Rust decimal tokens without converting their values to binary floats."""

import argparse
import re
import sys
from collections.abc import Iterator
from fractions import Fraction
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
NUMBER = re.compile(
    r"0[xob][\w]*|[0-9][0-9_]*(?:\.(?!\.)(?:[0-9][0-9_]*|(?![\w])))?"
    r"(?:[eE][+-]?[0-9][0-9_]*)?(?:[A-Za-z]\w*)?"
)
RAW = re.compile(r'(?:br|cr|r)(#*)"')
QUOTED = re.compile(r"(?:b)?'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|.)|[^'\\\n])'")
STRING = re.compile(r'(?:b|c)?"(?:\\[\s\S]|[^"\\])*"')
IDENT = re.compile(r"[^\W\d]\w*")
MARK = re.compile(r"(cited|exact-ok)(-begin|-end)?(?:\s*:(.*))?$")


def block_end(source: str, start: int) -> int:
    """Skip a Rust block comment, including nested comments."""
    depth = 1
    position = start + 2
    while position < len(source) and depth:
        pair = source[position:position + 2]
        if pair == "/*":
            depth += 1
            position += 2
        elif pair == "*/":
            depth -= 1
            position += 2
        else:
            position += 1
    return position


def quoted_end(source: str, start: int) -> int | None:
    """Return the end of a string or character, preserving Rust lifetimes."""
    if match := RAW.match(source, start):
        terminator = '"' + match[1]
        end = source.find(terminator, match.end())
        return len(source) if end < 0 else end + len(terminator)
    for pattern in (STRING, QUOTED):
        if match := pattern.match(source, start):
            return match.end()
    return None


def tokens(source: str) -> Iterator[tuple[str, str, int]]:
    """Yield code and line comments with line numbers; omit quoted text and blocks."""
    position, line = 0, 1
    while position < len(source):
        start = position
        if source.startswith("/*", start):
            position = block_end(source, start)
        elif source.startswith("//", start):
            end = source.find("\n", start)
            position = len(source) if end < 0 else end
            yield "comment", source[start + 2:position].strip(), line
        elif (end := quoted_end(source, start)) is not None:
            position = end
        elif source.startswith("..", start):
            position += 3 if source.startswith("..=", start) else 2
            yield "code", source[start:position], line
        elif match := NUMBER.match(source, start):
            position = match.end()
            yield "number", match[0], line
        elif match := IDENT.match(source, start):
            position = match.end()
            yield "code", match[0], line
        else:
            position += 1
            if not source[start].isspace():
                yield "code", source[start], line
        line += source.count("\n", start, position)


def decimal_value(literal: str) -> Fraction | None:
    """Return a decimal token's exact value, or None for an integer token."""
    if literal.startswith(("0x", "0o", "0b")):
        return None
    if re.fullmatch(r"[0-9][0-9_]*(?:[iu](?:8|16|32|64|128|size))?", literal):
        return None
    has_suffix = literal.endswith(("f32", "f64"))
    value = literal[:-3] if has_suffix else literal
    if not has_suffix and not any(char in value for char in ".eE"):
        return None
    return Fraction(value.replace("_", ""))


def mark_comment(comment: str, active: set[str]) -> tuple[bool, bool]:
    """Apply a comment mark; return line permission and missing-reason status."""
    match = MARK.fullmatch(comment)
    if match is None:
        return False, False
    name, action, reason = match.groups()
    if action == "-end":
        active.discard(name)
        return False, False
    if reason is None or not reason.strip():
        return False, True
    if action == "-begin":
        active.add(name)
    return True, False


def check_text(path: str, source: str) -> list[str]:
    """Check decimal literals and exception marks in one Rust source text."""
    active: set[str] = set()
    allowed: set[int] = set()
    numbers: list[tuple[str, int]] = []
    errors: list[str] = []
    lines = source.splitlines()
    previous = ""
    for kind, text, line in tokens(source):
        if kind == "code" and text == "#" and lines[line - 1].strip() == "#[cfg(test)]":
            break
        if active:
            allowed.add(line)
        if kind == "comment":
            permission, missing = mark_comment(text, active)
            if permission:
                allowed.add(line)
            if missing:
                errors.append(f"{path}:{line}: mark requires text after the colon")
        else:
            if kind == "number" and previous != ".":
                numbers.append((text, line))
            previous = text
    for literal, line in numbers:
        value = decimal_value(literal)
        if (value is not None and value.denominator & (value.denominator - 1)
                and line not in allowed):
            errors.append(f"{path}:{line}: literal {literal} is not exact; use a fraction or mark")
    return errors


def check_scope(root: Path) -> list[str]:
    """Read scope paths relative to the repository root and check every file."""
    errors: list[str] = []
    for entry in (root / "tools/exact_scope.txt").read_text(encoding="utf-8").splitlines():
        if not entry:
            continue
        path = root / entry
        if not path.is_file():
            errors.append(f"{entry}: not a file")
        else:
            errors.extend(check_text(entry, path.read_text(encoding="utf-8")))
    return errors


def self_test() -> None:
    """Exercise each required passing and failing Rust form in memory."""
    passes = (
        "1.0 / 3.0",
        "0.5 + 1.5 + 0.125 + 1e3 + 1e0 + 2.0e1",
        "0.1; // cited: Smith 1990",
        "// cited-begin: Smith 1990\n0.1\n0.2\n// cited-end",
        "1e-18; // exact-ok: stop limit",
        "// exact-ok-begin: formula 4/405\n0.3\n// exact-ok-end",
        "7; 0xFF; 0b1; 0o7; 1_000; 0usize; 1isize; 2_u128; 3i64",
        "pair.0 + pair.1.0; 1..2; 1.max(2); 3u8",
        '"0.1"; // 0.1\n/* 0.1 /* 0.1 */ 0.1 */ r#"0.3"#',
        "3f64 + 2_f32 + 1_000.5",
        "#[cfg(test)]\n0.3",
        "1.; 1.evil(); 1_0f64; 0xdead_beef_u64; 1..=2",
        '\'x\'; \'\\n\'; b\'x\'; "escaped \\" 0.1"',
        'r###"0.1 " more"###; br#"0.2"#; c"0.3"',
        "// 0.1\n1.0",
        '"0.1"',
        "/* 0.1 /* 0.2 */ 0.3 */",
        'r#"0.3"#',
        "/* #[cfg(test)] */ 1.0",
        '"#[cfg(test)]"; 1.0',
        "fn f<'a>(x: &'a f64) {}",
    )
    failures = (
        "0.3333333333333333", "0.1_f64", "0.1f32", "1e-7", "2.5e-3",
        "3.1_41", "1_000.1", "1.1e0", "0.1; // cited:", "0.1; // exact-ok:",
        "// cited-begin:", "// exact-ok-begin:", "// cited-end\n0.1",
        "// exact-ok-end\n0.1", "// cited-begin: x\n0.1\n// cited-end\n0.2",
        "// exact-ok-begin: formula\n0.1\n// exact-ok-end\n0.2",
        "1..0.1", "1..=0.1", '"#[cfg(test)]"; 0.1',
        "/* #[cfg(test)] */ 0.1", "0.1; // note: cited: x",
        'r#"0.1"#; 0.2', '"0.1"; 0.2', "/* outer /* inner */ */ 0.1",
        '0.1; "// cited: fake"', "0.1; /* cited: fake */",
    )
    for source in passes:
        if errors := check_text("case.rs", source):
            raise AssertionError((source, errors))
    for source in failures:
        if not check_text("case.rs", source):
            raise AssertionError(source)
    expected = "case.rs:2: literal 0.3333333333333333 is not exact; use a fraction or mark"
    if check_text("case.rs", "\n0.3333333333333333") != [expected]:
        raise AssertionError(expected)
    print("check_exact_numbers self-test: ok")


def main() -> int:
    """Run either the in-memory regression suite or the repository scope check."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    if parser.parse_args().self_test:
        self_test()
        return 0
    try:
        errors = check_scope(ROOT)
    except (OSError, UnicodeError) as error:
        print(f"check_exact_numbers: {error}", file=sys.stderr)
        return 1
    for error in errors:
        print(error, file=sys.stderr)
    if errors:
        return 1
    print("check_exact_numbers: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
