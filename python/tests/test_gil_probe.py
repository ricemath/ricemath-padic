# Copyright 2026 Kevin J. Rice
"""Check that the import of the package does not turn the GIL on."""

import subprocess
import sys
import sysconfig
from pathlib import Path

from gil_probe import compare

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
    assert compare(before=before, after=after, free_threaded=FREE_THREADED) == ""
    if FREE_THREADED:
        assert not before
        assert not after


def test_compare_finds_a_wrong_pair() -> None:
    """Given a changed state or a free-threaded Python with the GIL on, then compare reports it."""
    assert compare(before=False, after=True, free_threaded=False) != ""
    assert compare(before=True, after=False, free_threaded=False) != ""
    assert compare(before=True, after=True, free_threaded=True) != ""
    assert compare(before=True, after=True, free_threaded=False) == ""
    assert compare(before=False, after=False, free_threaded=True) == ""
