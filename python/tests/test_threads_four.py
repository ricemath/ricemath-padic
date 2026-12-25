#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Four threads run the replay rows with the bits of the one-thread run; the GIL state stays."""

import importlib
import multiprocessing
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


def gil_states() -> tuple[bool | None, bool | None]:
    """Return the GIL state before and after the import, in a new process (None: not known)."""
    check = getattr(sys, "_is_gil_enabled", None)
    before = None if check is None else check()
    importlib.import_module("pyrmathpadic")
    after = None if check is None else check()
    return before, after


def test_import_keeps_the_gil_state() -> None:
    """Given a GIL that is off before the import, when the package loads, then it stays off."""
    # A new process, so the package is not loaded yet. A normal build gives before=True and passes.
    with multiprocessing.get_context("spawn").Pool(1) as pool:
        before, after = pool.apply(gil_states)
    if before is False:
        require(after is False, "the import turned the GIL on")
