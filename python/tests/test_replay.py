# Copyright 2026 Kevin J. Rice
"""Replay every native fixture row through the public Python package with equal bits."""

import os
from pathlib import Path


def read_results() -> tuple[list[str], int]:
    """Read the required native replay output, including its terminal row count."""
    path = os.environ.get("RICEMATH_PADIC_RESULTS")
    assert path, "RICEMATH_PADIC_RESULTS must name the native fixture_results.tsv"
    lines = Path(path).read_text().splitlines()
    rows = [line for line in lines if line.startswith("R\t")]
    ends = [int(line[4:]) for line in lines if line.startswith("END ")]
    assert len(ends) == 1, "expected exactly one END count"
    return rows, ends[0]


def test_fixture_rows_replay() -> None:
    """Given native rows, when replayed, then all status, detail and result bits agree."""
    rows, _ = read_results()
    assert rows
    raise AssertionError("fixture replay is not implemented")


def test_every_function_covered() -> None:
    """Given native rows, when counted, then every function is mapped and END agrees."""
    rows, end = read_results()
    assert len(rows) == end
    raise AssertionError("function coverage is not implemented")
