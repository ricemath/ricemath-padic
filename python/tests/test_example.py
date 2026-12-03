#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Check the runnable Python example, documented output and complete API table."""

import os
import re
import subprocess
import sys
from pathlib import Path
from typing import cast

import ricemath_padic as padic
from test_replay import require

ROOT = Path(__file__).resolve().parents[2]


def expected_output(document: str, example: str) -> str:
    """Read a nonempty text block immediately after the example output marker."""
    marker = f"<!-- expected output of {example} -->"
    require(document.count(marker) == 1, "expected exactly one output marker")
    tail = document.split(marker, 1)[1].lstrip()
    require(tail.startswith("```text\n"), "output marker must precede a text block")
    output, closing, _ = tail.removeprefix("```text\n").partition("```")
    require(closing and output.strip(), "expected a closed, nonempty output block")
    return output


def test_example_output() -> None:
    """Given the example, when run, then stdout equals both Python and C document blocks."""
    document = (ROOT / "docs/python.md").read_text()
    expected = expected_output(document, "python/examples/example.py")
    c_expected = expected_output((ROOT / "docs/c-api.md").read_text(), "capi/examples/example.c")
    require(expected == c_expected, "Python and C documented output differs")
    environment = os.environ | {"PYTHONPATH": str(ROOT / "python")}
    result = subprocess.run(
        [sys.executable, "python/examples/example.py"],
        cwd=ROOT,
        env=environment,
        capture_output=True,
        text=True,
        check=True,
        timeout=10,
    )
    require(result.stdout == expected, "example stdout differs from documented output")
    require(not result.stderr, "example must not write stderr")


def test_document_api_and_sections() -> None:
    """Given the document, when inspected, then required sections and all exports exist."""
    document = (ROOT / "docs/python.md").read_text()
    for section in ("Status", "Why ctypes", "Setup", "API", "Threads", "Equal bits", "Example"):
        require(f"## {section}\n" in document, f"missing section: {section}")
    api = document.split("## API\n", 1)[1].split("\n## ", 1)[0]
    names = set()
    for line in api.splitlines():
        if line.startswith("| `"):
            names.update(re.findall(r"`(\w+)`", line.split("|", 2)[1]))
    require(
        names == set(cast("list[str]", padic.__all__)),
        "API table must name exactly the public exports",
    )
