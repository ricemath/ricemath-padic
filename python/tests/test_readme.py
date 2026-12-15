#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Check that python/README.md is right for the PyPI page: example, links and text."""

import contextlib
import io
import re
import runpy
import tomllib
from pathlib import Path

import pyrmathpadic as padic
from test_replay import require

PYTHON_DIR = Path(__file__).resolve().parents[1]
MAX_DESCRIPTION = 120
MIN_EXAMPLES = 40
MIN_FUNCTIONS = 44
README = (PYTHON_DIR / "README.md").read_text(encoding="utf-8")
FENCE = re.compile(r"```(\w+)\n(.*?)```", re.DOTALL)
HEADINGS = [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
]
FIELDS = ["In plain words:", "Call:", "Inputs:", "Result:", "Errors:", "Example:", "Method:"]
BASE = "https://github.com/ricemath/ricemath-padic/blob/main/"


def run_block(code: str, tmp_path: Path) -> str:
    """Run one python block and return what it prints."""
    script = tmp_path / "readme_example.py"
    script.write_text(code, encoding="utf-8")
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        runpy.run_path(str(script))
    return out.getvalue()


def test_every_example_runs_and_prints_the_documented_output(tmp_path: Path) -> None:
    """Given each python block, when run, then it prints the text block after it."""
    blocks = FENCE.findall(README)
    checked = 0
    for index, (kind, code) in enumerate(blocks):
        if kind != "python":
            continue
        got = run_block(code, tmp_path)
        following = blocks[index + 1] if index + 1 < len(blocks) else ("", "")
        if following[0] == "text":
            require(got == following[1], f"output differs: {got!r} for {code!r}")
            checked += 1
        else:
            require(got == "", f"a block with no output block prints {got!r}")
    require(checked >= MIN_EXAMPLES, f"only {checked} examples have an output block")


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
    """Given the readme, when its links are read, then each target is absolute or a # link."""
    targets = re.findall(r"\]\(([^)]*)\)", README)
    require(bool(targets), "the readme has no link")
    for target in targets:
        require(target.startswith(("https://", "#")), f"link is not absolute: {target}")


def test_first_line_sections_and_install_command() -> None:
    """Given the readme, when read, then the title, the sections and the install text match."""
    require(README.splitlines()[0] == "# pyrmathpadic", "the first line is wrong")
    require(re.findall(r"^## (.*)$", README, re.MULTILINE) == HEADINGS, "the sections are wrong")
    require("pip install pyrmathpadic" in README, "the install command is missing")
    require("import pyrmathpadic as padic" in README, "the import line is missing")
    require(README.rstrip().endswith("<!-- user-page -->"), "the page ends without the marker")
    require("justanyone.com" in README and "Copyright (c) 2026" in README, "the footer is missing")


def test_every_function_has_its_own_section() -> None:
    """Given the public functions, when compared with the page, then each has a full section."""
    names = [n for n in padic.__all__ if callable(getattr(padic, n)) and n.islower()]
    require(len(names) >= MIN_FUNCTIONS, "the package has too few functions")
    parts = re.split(r"^### ", README, flags=re.MULTILINE)
    sections = {p.partition("\n")[0].strip("`"): p for p in parts[1:]}
    for name in names:
        require(name in sections, f"no section for {name}")
        for label in FIELDS:
            require(f"**{label}**" in sections[name], f"{name} has no {label}")
        require(f"[`{name}`](#{name})" in README, f"the index does not link {name}")


def test_no_repository_work_text() -> None:
    """Given the readme, when searched, then no text about work on the repository is present."""
    for banned in ("factory-progress", "dev-0", "owner", "path/to/", "ctypes", "pyo3", "PLAN.md"):
        require(banned not in README, f"the readme holds {banned}")
