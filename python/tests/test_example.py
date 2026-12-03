# Copyright 2026 Kevin J. Rice
"""Check the runnable Python example, documented output and complete API table."""

import os
import re
import subprocess
import sys
from pathlib import Path

import ricemath_padic as padic

ROOT = Path(__file__).resolve().parents[2]


def expected_output(document: str, example: str) -> str:
    """Read a nonempty text block immediately after the example output marker."""
    marker = f"<!-- expected output of {example} -->"
    assert document.count(marker) == 1
    tail = document.split(marker, 1)[1].lstrip()
    assert tail.startswith("```text\n")
    output, closing, _ = tail.removeprefix("```text\n").partition("```")
    assert closing and output.strip()
    return output


def test_example_output() -> None:
    """Given the example, when run, then stdout equals both Python and C document blocks."""
    document = (ROOT / "docs/python.md").read_text()
    expected = expected_output(document, "python/examples/example.py")
    c_expected = expected_output((ROOT / "docs/c-api.md").read_text(), "capi/examples/example.c")
    assert expected == c_expected
    environment = dict(os.environ, PYTHONPATH=str(ROOT / "python"))
    result = subprocess.run(
        [sys.executable, str(ROOT / "python/examples/example.py")],
        cwd=ROOT,
        env=environment,
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    assert result.stdout == expected
    assert not result.stderr


def test_document_api_and_sections() -> None:
    """Given the document, when inspected, then required sections and all exports exist."""
    document = (ROOT / "docs/python.md").read_text()
    for section in ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example"):
        assert f"## {section}\n" in document
    api = document.split("## API\n", 1)[1].split("\n## ", 1)[0]
    names = set()
    for line in api.splitlines():
        if line.startswith("| `"):
            names.update(re.findall(r"`(\w+)`", line.split("|", 2)[1]))
    assert names == set(padic.__all__)
