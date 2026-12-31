#!/usr/bin/env python3
"""Check user pages for registry absence claims."""
from __future__ import annotations

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
REGISTRY = r"(?:NuGet|Maven\s+Central|npm|CPAN|PyPI|crates\.io)"
ABSENCE = re.compile(
    rf"\b(?:not\s+(?:yet\s+)?(?:on|in)|in\s+no)\s+(?:\w+\s+)*{REGISTRY}\b|"
    rf"\bnot\s+published\b|\bno\s+package\s+registry\b",
    re.IGNORECASE,
)


def user_pages() -> list[Path]:
    paths = [ROOT / "README.md"]
    for folder in ("docs", "csharp", "vb", "java", "kotlin", "perl", "wasm", "python", "excel"):
        paths.extend((ROOT / folder).rglob("*.md"))
    return sorted(set(path for path in paths if path.is_file()))


def violations(pages: list[tuple[str, str]]) -> list[str]:
    found = []
    for name, text in pages:
        for line_no, line in enumerate(text.splitlines(), 1):
            if ABSENCE.search(line):
                found.append(f"{name}:{line_no}: registry availability must use conditional install text")
    return found


def self_test() -> int:
    sample = [("csharp/README.md", "The package is not on NuGet yet.")]
    errors = violations(sample)
    if len(errors) != 1 or not errors[0].startswith("csharp/README.md:"):
        print("self-test failed: the NuGet example was not named", file=sys.stderr)
        return 1
    print("install text self-test passed")
    return 0


def install_order_errors() -> list[str]:
    required = {
        "csharp/README.md": ("dotnet add package RiceMath.Padic", "If the registry does not have this version, build it from the source:"),
        "java/README.md": ("com.ricemath:ricemath-padic:0.1.2", "If the registry does not have this version, build it from the source."),
        "vb/README.md": ("dotnet add package RiceMath.Padic", "If the registry does not have this version, build it from the source."),
        "kotlin/README.md": ("com.ricemath:ricemath-padic:0.1.2", "If the registry does not have this version, build it from the source"),
        "docs/ada.md": ("alr with ricemath_padic", "If the registry does not have this version, build it from the source."),
        "docs/perl.md": ("cpanm Math::RiceMath::Padic", "If the registry does not have this version, build it from the source."),
        "docs/wasm.md": ("npm install @ricemath/padic", "If the registry does not have this version, build it from the source"),
    }
    errors = []
    for name, (command, source) in required.items():
        text = (ROOT / name).read_text(encoding="utf-8")
        if command not in text or source not in text or text.find(command) > text.find(source):
            errors.append(f"{name}: install command must precede conditional source build instructions")
    return errors


def main() -> int:
    if sys.argv[1:] == ["--self-test"]:
        return self_test()
    if sys.argv[1:]:
        print("usage: check_install_texts.py [--self-test]", file=sys.stderr)
        return 2
    errors = violations([(str(path.relative_to(ROOT)), path.read_text(encoding="utf-8")) for path in user_pages()])
    errors.extend(install_order_errors())
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print("user install text check passed")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
