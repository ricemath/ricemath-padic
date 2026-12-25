# Copyright 2026 Kevin J. Rice
"""Write python/pyo3/src/keep.rs from the C header, or check that it is current (--check).

The file holds one `#[used] static KEEP` with a pointer to every exported C function, so the
linker keeps the exports in the pyo3 module file. Standard library only.
"""

import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_padic.h"
OUTPUT = ROOT / "python/pyo3/src/keep.rs"
DECLARATION = re.compile(r"^(?!static)[A-Za-z_][\w \t]*?\**\s*(rm_padic_\w+)\(", re.MULTILINE)


def names() -> list[str]:
    """Return the exported function names in header order."""
    found = DECLARATION.findall(HEADER.read_text(encoding="utf-8"))
    if not found or len(found) != len(set(found)):
        message = "gen_keep: no function found in the header, or a name twice"
        raise SystemExit(message)
    return found


def render(functions: list[str]) -> str:
    """Return the text of keep.rs."""
    rows = "".join(
        f"    AtomicPtr::new(ricemath_padic_capi::{name} as *mut ()),\n" for name in functions
    )
    return (
        "// Copyright 2026 Kevin J. Rice\n"
        "// Made by tools/gen_keep.py from capi/include/ricemath_padic.h. Do not edit.\n"
        "//! A pointer to every exported C function, so the linker keeps them in the module file.\n"
        "\n"
        "use core::sync::atomic::AtomicPtr;\n"
        "\n"
        "/// Pointers to the exported C functions; read by no code, kept by the linker.\n"
        "#[used]\n"
        f"pub(crate) static KEEP: [AtomicPtr<()>; {len(functions)}] = [\n"
        f"{rows}];\n"
    )


def main() -> None:
    """Write the file, or compare it with `--check`."""
    text = render(names())
    if sys.argv[1:] == ["--check"]:
        current = OUTPUT.read_text(encoding="utf-8") if OUTPUT.exists() else ""
        if current != text:
            message = "gen_keep: keep.rs is out of date; run tools/gen_keep.py"
            raise SystemExit(message)
        print("gen_keep: keep.rs is current")
    elif not sys.argv[1:]:
        OUTPUT.write_text(text, encoding="utf-8")
    else:
        message = "usage: gen_keep.py [--check]"
        raise SystemExit(message)


main()
