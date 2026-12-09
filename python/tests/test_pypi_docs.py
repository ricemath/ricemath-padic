# Copyright 2026 Kevin J. Rice
# /// script
# requires-python = ">=3.11"
# dependencies = ["pytest"]
# ///
"""Check the documents that the PyPI sidebar links: files, links, text and examples."""

import re
import runpy
import tomllib
from pathlib import Path

import pytest
from test_replay import require

ROOT = Path(__file__).resolve().parents[2]
BASE = "https://github.com/ricemath/ricemath-padic/blob/main/"
DOCS = ["docs/python-install.md", "docs/python-wheels.md", "docs/python-notes.md"]
EXAMPLE_DOCS = ["docs/python-install.md", "docs/python-notes.md"]
URLS = dict(zip(["Install", "Wheels", "Python notes"], DOCS, strict=True))
PYTHON_BLOCK = re.compile(r"^```python\n(.*?)^```$", re.DOTALL | re.MULTILINE)


def read(name: str) -> str:
    """Return the text of a repository file."""
    return (ROOT / name).read_text(encoding="utf-8")


@pytest.mark.parametrize("name", DOCS)
def test_document_has_a_title_and_good_links(name: str) -> None:
    """Given a document, when read, then it has a title and each relative link has a file."""
    text = read(name)
    require(text.startswith("# "), f"{name} has no title")
    for target in re.findall(r"\]\(([^)]*)\)", text):
        if target.startswith(("https://", "#")):
            continue
        path = (ROOT / name).parent / target.partition("#")[0]
        require(path.is_file(), f"{name} links a missing file: {target}")


@pytest.mark.parametrize("name", DOCS)
def test_document_has_no_repository_work_text(name: str) -> None:
    """Given a document, when searched, then no text about work on the repository is present."""
    text = read(name)
    for banned in ("factory-progress", "dev-0", "owner", "path/to/"):
        require(banned not in text, f"{name} holds {banned}")


def test_project_urls_and_readme_links() -> None:
    """Given pyproject.toml and the readme, when read, then both link the documents."""
    urls = tomllib.loads(read("python/pyproject.toml"))["project"]["urls"]
    readme = read("python/README.md")
    for key, name in URLS.items():
        require(urls.get(key) == BASE + name, f"URL {key} is wrong")
        require(f"({BASE + name})" in readme, f"the readme does not link {name}")
    require(urls.get("Changelog") == BASE + "CHANGELOG.md", "URL Changelog is wrong")


def test_install_document_has_the_required_commands() -> None:
    """Given the install guide, when read, then it has the install and build facts."""
    text = read("docs/python-install.md")
    for wanted in (
        "pip install pyrmathpadic",
        ">=3.11",
        ".venv/bin/activate",
        ".venv\\Scripts\\activate",
        "maturin build --quiet --release --locked --offline -o ../target/wheels",
        "RICEMATH_PADIC_LIB",
        "LibraryNotFoundError",
        "pip uninstall pyrmathpadic",
    ):
        require(wanted in text, f"the install guide misses {wanted}")
    require(
        "maturin build --quiet --release --locked --offline" in read("tools/gate.sh"),
        "the gate uses another build command",
    )


@pytest.mark.parametrize("name", EXAMPLE_DOCS)
def test_python_blocks_run(name: str, tmp_path: Path) -> None:
    """Given a document, when each python block runs alone, then no error occurs."""
    blocks = PYTHON_BLOCK.findall(read(name))
    require(blocks, f"{name} has no python block")
    for number, code in enumerate(blocks):
        if code.startswith("# not run\n"):
            continue
        script = tmp_path / f"block_{number}.py"
        script.write_text(code, encoding="utf-8")
        runpy.run_path(str(script))
