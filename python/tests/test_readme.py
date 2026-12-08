#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Check that python/README.md is right for the PyPI page: example, links and text."""

import contextlib
import io
import re
import runpy
import tomllib
from pathlib import Path

from test_replay import require

PYTHON_DIR = Path(__file__).resolve().parents[1]
MAX_DESCRIPTION = 120
README = (PYTHON_DIR / "README.md").read_text(encoding="utf-8")
FENCE = re.compile(r"```(\w+)\n(.*?)```", re.DOTALL)
HEADINGS = [
    "Install",
    "Example",
    "What you can calculate",
    "Errors and number types",
    "Accuracy",
    "Rust core",
    "Licence",
]


def test_example_runs_and_prints_the_documented_output(tmp_path: Path) -> None:
    """Given the first python block, when run, then it prints the text block after it."""
    blocks = FENCE.findall(README)
    kinds = [kind for kind, _ in blocks]
    first = kinds.index("python")
    require(kinds[first + 1] == "text", "no output block after the python block")
    code, expected = blocks[first][1], blocks[first + 1][1]
    script = tmp_path / "readme_example.py"
    script.write_text(code, encoding="utf-8")
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        runpy.run_path(str(script))
    require(out.getvalue() == expected, f"output differs: {out.getvalue()!r}")


def test_pyproject_uses_the_readme_file_and_has_the_urls() -> None:
    """Given pyproject.toml, when read, then it names the readme file, a short text, the URLs."""
    text = (PYTHON_DIR / "pyproject.toml").read_text(encoding="utf-8")
    require('readme = "README.md"' in text, 'pyproject.toml has no readme = "README.md"')
    project = tomllib.loads(text)["project"]
    require(project["readme"] == "README.md", "the readme is not the file")
    require(len(project["description"]) <= MAX_DESCRIPTION, "the description is too long")
    for key in ("Homepage", "Documentation", "Repository", "Issues"):
        require(project["urls"][key].startswith("https://"), f"URL {key} is not absolute")


def test_every_link_is_absolute() -> None:
    """Given the readme, when its links are read, then every target starts with https."""
    targets = re.findall(r"\]\(([^)]*)\)", README)
    require(bool(targets), "the readme has no link")
    for target in targets:
        require(target.startswith("https://"), f"link is not absolute: {target}")


def test_first_line_sections_and_install_command() -> None:
    """Given the readme, when read, then the title, the sections and the install text match."""
    require(README.splitlines()[0] == "# pyrmathpadic", "the first line is wrong")
    require(re.findall(r"^## (.*)$", README, re.MULTILINE) == HEADINGS, "the sections are wrong")
    require("pip install pyrmathpadic" in README, "the install command is missing")


def test_no_repository_work_text() -> None:
    """Given the readme, when searched, then no text about work on the repository is present."""
    for banned in ("factory-progress", "dev-0", "owner", "path/to/"):
        require(banned not in README, f"the readme holds {banned}")
