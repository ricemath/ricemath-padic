#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Four threads run the replay rows with the bits of the one-thread run; the GIL state stays."""

import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

from test_replay import read_results, require
from test_threads import snapshot

THREADS = 4


def test_four_threads_equal_one_thread_bits() -> None:
    """Given the replay rows, when 4 threads run all of them, then each result equals serial."""
    rows, _ = read_results()
    require(rows, "thread replay must contain native R lines")
    serial = [snapshot(row) for row in rows]

    def run_all(_: int) -> list[tuple[object, ...]]:
        return [snapshot(row) for row in rows]

    with ThreadPoolExecutor(max_workers=THREADS) as executor:
        runs = list(executor.map(run_all, range(THREADS), timeout=50))
    for run in runs:
        require(len(run) == len(serial), "a thread must return one result per row")
        for row, actual, expected in zip(rows, run, serial, strict=True):
            require(actual == expected, f"thread bits differ: row {row.number} case {row.case}")


def test_import_keeps_the_gil_state() -> None:
    """Given a GIL that is off before the import, when the package loads, then it stays off."""
    probe = (
        "import sys\n"
        "check = getattr(sys, '_is_gil_enabled', None)\n"
        "before = None if check is None else check()\n"
        "import pyrmathpadic\n"
        "if before is False:\n"
        "    assert check() is False, 'the import turned the GIL on'\n"
    )
    # -X gil=0 asks for a free-threaded run; a normal build ignores it and the probe passes.
    done = subprocess.run(  # noqa: S603
        [sys.executable, "-X", "gil=0", "-c", probe],
        capture_output=True,
        text=True,
        check=False,
    )
    require(done.returncode == 0, done.stderr)
