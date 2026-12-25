# Copyright 2026 Kevin J. Rice
"""C layouts, ordered prototypes, and deterministic shared-library loading."""

import ctypes as c
import importlib.util
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The configured library and repository build could not be loaded."""


def structure(name: str, fields: str) -> type[c.Structure]:
    """Construct a C layout from ordered field/type pairs."""
    return type(
        name,
        (c.Structure,),
        {"_fields_": [(n, TYPES[t]) for n, t in (f.split(":") for f in fields.split())]},
    )


TYPES: dict[str, type] = dict(
    zip(
        "isulzc",
        (c.c_int32, c.c_uint32, c.c_uint64, c.c_int64, c.c_size_t, c.c_char_p),
        strict=True,
    ),
)
Value = structure("Value", "p:u unit:u val:i prec:s")
Int128 = structure("Int128", "lo:u hi:u")
Vertex = structure("Vertex", "degree:s valuation:s")
RootValuation = structure("RootValuation", "numerator:l denominator:u multiplicity:s")
TYPES.update({"f": c.c_double, "a": c.c_char * 32, "b": c.c_char * 128})
Detail = structure(
    "Detail",
    "code:i set:s expected:u found:u index:u expected_value:f found_value:f field:a reason:b",
)
TYPES.update(dict(zip("vjdtr", (Value, Int128, Detail, Vertex, RootValuation), strict=True)))
TYPES.update({k.upper(): c.POINTER(v) for k, v in tuple(TYPES.items())})
PROTOTYPE_TABLE = (
    "add:VVVD:i sub:VVVD:i mul:VVVD:i "
    "div:VVVD:i neg:VVD:i inverse:VVD:i "
    "log:VVD:i exp:VVD:i morita_gamma:VVD:i "
    "sqrt:VVD:i pow:VlVD:i is_square:VID:i "
    "teichmuller:uusVD:i from_integer:uJsVD:i from_rational:uJJsVD:i "
    "new:uiusVD:i zero:uiVD:i valuation:uJSD:i "
    "rational_valuation:uJJID:i factorial_valuation:uuUD:i binomial_valuation:uuuUD:i "
    "padic_abs:uJJJJD:i digits:VUzZD:i from_digits:uiUzVD:i "
    "to_rational:VJJD:i roots_mod_p:uLzUzZD:i hensel_lift:uLzusVD:i "
    "simple_roots:uLzsVzZD:i error_kind:i:i error_kind_name:i:c "
    "version::c mahler_coefficients:VzVzZD:i mahler_values:VzVzZD:i "
    "hensel_lift_general:uLzussVD:i newton_polygon:uLzTzZD:i root_valuations:uLzRzZD:i "
    "roots_in_zp:uLzsVzZD:i factorial_unit:uusVD:i factorial_padic:uusVD:i "
    "binomial_padic:uuusVD:i principal_unit:VVD:i unit_power:VVVD:i "
    "principal_root:VuVD:i nth_root_count:uuUD:i is_nth_power:VuID:i "
    "nth_root:VuVD:i hilbert_symbol:VVID:i square_class:VJD:i "
    "form_discriminant:VzJD:i hasse_invariant:VzID:i is_isotropic:VzID:i "
)
PROTOTYPES = tuple(tuple(item.split(":")) for item in PROTOTYPE_TABLE.split())


def module_file() -> str | None:
    """Return the file of the pyo3 module, found without an import, or None."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    return None if spec is None else spec.origin


def load() -> c.CDLL:
    """Load an explicit path, the installed wheel library, the repository build or the module.

    `RICEMATH_PADIC_LIB` takes precedence when set. Otherwise the library in `_lib/` next to
    this file (an installed wheel) is tried, then the repository `target/release/` build, then
    the file of the pyo3 module, which keeps every exported C function (a source package).

    Raises:
        LibraryNotFoundError: No candidate path can be loaded.

    """
    suffix = {"darwin": ".dylib", "win32": ".dll"}.get(sys.platform, ".so")
    filename = (
        "ricemath_padic_capi.dll" if sys.platform == "win32" else "libricemath_padic_capi" + suffix
    )
    here = Path(__file__).resolve()
    bundled = here.parent / "_lib" / filename
    fallback = here.parents[2] / "target/release" / filename
    selected = os.environ.get("RICEMATH_PADIC_LIB")
    module = module_file()
    candidates = [selected] if selected is not None else [str(bundled), str(fallback)]
    if selected is None and module is not None:
        candidates.append(module)
    errors = []
    library = None
    for candidate in candidates:
        try:
            library = c.CDLL(candidate)
            break
        except OSError as error:
            errors.append(f"{candidate}: {error}")
    if library is None:
        message = (
            f"RICEMATH_PADIC_LIB={selected!r}; installed library: {bundled}; "
            f"repository library: {fallback}; pyo3 module file: {module}; " + "; ".join(errors)
        )
        raise LibraryNotFoundError(message)
    for name, args, result in PROTOTYPES:
        function = getattr(library, "rm_padic_" + name)
        # ctypes reads these two attributes at each call; set them from one table.
        signature = {"argtypes": [TYPES[t] for t in args], "restype": TYPES[result]}
        for attribute, value in signature.items():
            setattr(function, attribute, value)
    return library


LIB = load()
