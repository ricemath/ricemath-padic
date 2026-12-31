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
    """Return Markdown pages intended for users."""
    paths = [ROOT / "README.md"]
    paths.extend((ROOT / "docs").rglob("*.md"))
    paths.extend(ROOT.glob("*/README.md"))
    return sorted({path for path in paths if path.is_file()})


def violations(pages: list[tuple[str, str]]) -> list[str]:
    """Find registry absence claims in the supplied pages."""
    found = []
    for name, text in pages:
        for line_no, line in enumerate(text.splitlines(), 1):
            if ABSENCE.search(line):
                found.append(
                    f"{name}:{line_no}: registry availability must use conditional install text"
                )
    return found


def self_test() -> int:
    """Check that the forbidden NuGet wording is detected."""
    sample = [("csharp/README.md", "The package is not on NuGet yet.")]
    errors = violations(sample)
    if len(errors) != 1 or not errors[0].startswith("csharp/README.md:"):
        print("self-test failed: the NuGet example was not named", file=sys.stderr)
        return 1
    print("install text self-test passed")
    return 0


def install_order_errors() -> list[str]:
    """Check that install commands precede source build instructions."""
    build_text = "If the registry does not have this version, build it from the source"
    required = {
        "csharp/README.md": ("dotnet add package RiceMath.Padic", f"{build_text}:"),
        "java/README.md": ("com.ricemath:ricemath-padic:0.1.2", f"{build_text}."),
        "vb/README.md": ("dotnet add package RiceMath.Padic", f"{build_text}."),
        "kotlin/README.md": ("com.ricemath:ricemath-padic:0.1.2", build_text),
        "docs/ada.md": ("alr with ricemath_padic", f"{build_text}."),
        "docs/perl.md": ("cpanm Math::RiceMath::Padic", f"{build_text}."),
        "docs/wasm.md": ("npm install @ricemath/padic", build_text),
    }
    errors = []
    for name, (command, source) in required.items():
        text = (ROOT / name).read_text(encoding="utf-8")
        if command not in text or source not in text or text.find(command) > text.find(source):
            errors.append(
                f"{name}: install command must precede conditional source build instructions"
            )
    return errors


def main() -> int:
    """Run the self-test or check all user install text."""
    if sys.argv[1:] == ["--self-test"]:
        return self_test()
    if sys.argv[1:]:
        print("usage: check_install_texts.py [--self-test]", file=sys.stderr)
        return 2
    pages = [
        (str(path.relative_to(ROOT)), path.read_text(encoding="utf-8"))
        for path in user_pages()
    ]
    errors = violations(pages)
    errors.extend(install_order_errors())
    if errors:
        print("\n".join(errors), file=sys.stderr)
        return 1
    print("user install text check passed")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
