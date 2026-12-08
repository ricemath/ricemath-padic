#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Check the PyPI readme: its example, its links, its text and the package metadata."""

import os
import re
import subprocess
import sys
import tomllib
from pathlib import Path

from test_replay import require

ROOT = Path(__file__).resolve().parents[2]
README = (ROOT / "python/README.md").read_text()


def test_readme_example_output() -> None:
    """Given the readme, when its first example runs, then stdout equals the next block."""
    code, _, tail = README.partition("```python\n")[2].partition("```\n")
    expected, closing, _ = tail.partition("```text\n")[2].partition("```")
    require(code and closing and expected, "expected a python block and then a text block")
    result = subprocess.run(
        [sys.executable, "-c", code],
        cwd=ROOT,
        env=os.environ | {"PYTHONPATH": str(ROOT / "python")},
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    require(result.stdout == expected, f"example printed: {result.stdout!r}")


def test_readme_sections_and_links() -> None:
    """Given the readme, when read, then its sections are in order and links are absolute."""
    require(README.startswith("# pyrmathpadic\n"), "wrong first line")
    sections = "Install|Example|What you can calculate|Errors and number types|Accuracy"
    require(
        re.findall(r"^## (.+)$", README, re.MULTILINE)
        == f"{sections}|Rust core|Licence".split("|"),
        "wrong sections",
    )
    require("\npip install pyrmathpadic\n" in README, "missing install command")
    links = re.findall(r"\]\(([^)]*)\)", README)
    require(links, "expected links")
    for link in links:
        require(link.startswith("https://"), f"relative link: {link}")
    for text in ("factory-progress", "dev-0", "owner", "path/to/"):
        require(text not in README, f"forbidden text: {text}")


def test_pyproject_metadata() -> None:
    """Given pyproject.toml, when read, then it names the readme file and the project links."""
    project = tomllib.loads((ROOT / "python/pyproject.toml").read_text())["project"]
    require(project["readme"] == "README.md", "readme must be the file README.md")
    require(len(project["description"]) <= 120, "description is too long")
    base = "https://github.com/ricemath/ricemath-padic"
    require(
        project["urls"]
        == {
            "Homepage": base,
            "Documentation": f"{base}/blob/main/docs/python.md",
            "Repository": base,
            "Issues": f"{base}/issues",
        },
        "wrong project urls",
    )
