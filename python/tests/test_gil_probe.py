#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Check that the import of the package does not turn the GIL on."""

import subprocess
import sys
import sysconfig
from pathlib import Path

from gil_probe import compare
from test_replay import require

ROOT = Path(__file__).resolve().parents[2]
FREE_THREADED = bool(sysconfig.get_config_var("Py_GIL_DISABLED"))


def test_import_keeps_the_gil_state() -> None:
    """Given a fresh process, when the package is imported, then the GIL state is the same."""
    done = subprocess.run(
        [sys.executable, "python/tests/gil_probe.py"],
        cwd=ROOT,
        capture_output=True,
        text=True,
        check=True,
        timeout=30,
    )
    before, after = (word == "True" for word in done.stdout.split())
    require(
        compare(before=before, after=after, free_threaded=FREE_THREADED) == "",
        "compare(before=before, after=after, free_threaded=FREE_THREADED) == ",
    )
    if FREE_THREADED:
        require(not before, "not before")
        require(not after, "not after")


def test_compare_finds_a_wrong_pair() -> None:
    """Given a changed state or a free-threaded Python with the GIL on, then compare reports it."""
    require(
        compare(before=False, after=True, free_threaded=False) != "",
        "compare(before=False, after=True, free_threaded=False) != ",
    )
    require(
        compare(before=True, after=False, free_threaded=False) != "",
        "compare(before=True, after=False, free_threaded=False) != ",
    )
    require(
        compare(before=True, after=True, free_threaded=True) != "",
        "compare(before=True, after=True, free_threaded=True) != ",
    )
    require(
        compare(before=True, after=True, free_threaded=False) == "",
        "compare(before=True, after=True, free_threaded=False) == ",
    )
    require(
        compare(before=False, after=False, free_threaded=True) == "",
        "compare(before=False, after=False, free_threaded=True) == ",
    )
