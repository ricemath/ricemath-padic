#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Print the state of the GIL before and after the import of the package, as two words."""

import importlib
import sys


def gil_enabled() -> bool:
    """Return True when the GIL is on; a Python without the function always has it."""
    check = getattr(sys, "_is_gil_enabled", None)
    return True if check is None else bool(check())


def compare(*, before: bool, after: bool, free_threaded: bool) -> str:
    """Return an empty text when the pair is right, else the fault."""
    if before != after:
        return f"the import changed the GIL from {before} to {after}"
    if free_threaded and after:
        return "free-threaded Python: the GIL is on after the import"
    return ""


def main() -> None:
    """Read the state, import the package, read the state again, print both."""
    before = gil_enabled()
    importlib.import_module("pyrmathpadic")

    sys.stdout.write(f"{before} {gil_enabled()}\n")


if __name__ == "__main__":
    main()
