# Copyright 2026 Kevin J. Rice
# /// script
# requires-python = ">=3.11"
# dependencies = ["pytest"]
# ///
"""Check the PyPI readme: its example, its links, its text and the package metadata."""

import re
import runpy
import tomllib
from pathlib import Path

import pytest
from test_replay import require

ROOT = Path(__file__).resolve().parents[2]
DESCRIPTION_LIMIT = 120
README = (ROOT / "python/README.md").read_text()


def test_readme_example_output(tmp_path: Path, capsys: pytest.CaptureFixture[str]) -> None:
    """Given the readme, when its first example runs, then stdout equals the next block."""
    code, _, tail = README.partition("```python\n")[2].partition("```\n")
    expected, closing, _ = tail.partition("```text\n")[2].partition("```")
    require(code and closing and expected, "expected a python block and then a text block")
    script = tmp_path / "readme_example.py"
    script.write_text(code)
    runpy.run_path(str(script))
    printed = capsys.readouterr().out
    require(printed == expected, f"example printed: {printed!r}")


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
    require(len(project["description"]) <= DESCRIPTION_LIMIT, "description is too long")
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
