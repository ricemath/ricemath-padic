"""C layouts, ordered prototypes, and deterministic shared-library loading."""

import ctypes as c
import os
import sys
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The configured library and repository build could not be loaded."""


def structure(name: str, fields: str) -> type[c.Structure]:
    """Construct a C layout from ordered field/type pairs."""
    return type(name, (c.Structure,), {"_fields_": [(n, TYPES[t]) for n, t in
                                                (f.split(":") for f in fields.split())]})


TYPES = dict(zip("isulzc", (c.c_int32, c.c_uint32, c.c_uint64, c.c_int64, c.c_size_t,
                                 c.c_char_p), strict=True))
Value = structure("Value", "p:u unit:u val:i prec:s")
Int128 = structure("Int128", "lo:u hi:u")
Vertex = structure("Vertex", "degree:s valuation:s")
RootValuation = structure("RootValuation", "numerator:l denominator:u multiplicity:s")
TYPES.update({"f": c.c_double, "a": c.c_char * 32, "b": c.c_char * 128})
Detail = structure("Detail", "code:i set:s expected:u found:u index:u expected_value:f "
                   "found_value:f field:a reason:b")
TYPES.update(dict(zip("vjdtr", (Value, Int128, Detail, Vertex, RootValuation), strict=True)))
TYPES.update({k.upper(): c.POINTER(v) for k, v in tuple(TYPES.items())})
PROTOTYPES = (
    ("add", "VVVD", "i"),
    ("sub", "VVVD", "i"),
    ("mul", "VVVD", "i"),
    ("div", "VVVD", "i"),
    ("neg", "VVD", "i"),
    ("inverse", "VVD", "i"),
    ("log", "VVD", "i"),
    ("exp", "VVD", "i"),
    ("morita_gamma", "VVD", "i"),
    ("sqrt", "VVD", "i"),
    ("pow", "VlVD", "i"),
    ("is_square", "VID", "i"),
    ("teichmuller", "uusVD", "i"),
    ("from_integer", "uJsVD", "i"),
    ("from_rational", "uJJsVD", "i"),
    ("new", "uiusVD", "i"),
    ("zero", "uiVD", "i"),
    ("valuation", "uJSD", "i"),
    ("rational_valuation", "uJJID", "i"),
    ("factorial_valuation", "uuUD", "i"),
    ("binomial_valuation", "uuuUD", "i"),
    ("padic_abs", "uJJJJD", "i"),
    ("digits", "VUzZD", "i"),
    ("from_digits", "uiUzVD", "i"),
    ("to_rational", "VJJD", "i"),
    ("roots_mod_p", "uLzUzZD", "i"),
    ("hensel_lift", "uLzusVD", "i"),
    ("simple_roots", "uLzsVzZD", "i"),
    ("error_kind", "i", "i"),
    ("error_kind_name", "i", "c"),
    ("version", "", "c"),
    ("mahler_coefficients", "VzVzZD", "i"),
    ("mahler_values", "VzVzZD", "i"),
    ("hensel_lift_general", "uLzussVD", "i"),
    ("newton_polygon", "uLzTzZD", "i"),
    ("root_valuations", "uLzRzZD", "i"),
    ("roots_in_zp", "uLzsVzZD", "i"),
    ("factorial_unit", "uusVD", "i"),
    ("factorial_padic", "uusVD", "i"),
    ("binomial_padic", "uuusVD", "i"),
    ("principal_unit", "VVD", "i"),
    ("unit_power", "VVVD", "i"),
    ("principal_root", "VuVD", "i"),
    ("nth_root_count", "uuUD", "i"),
    ("is_nth_power", "VuID", "i"),
    ("nth_root", "VuVD", "i"),
    ("hilbert_symbol", "VVID", "i"),
    ("square_class", "VJD", "i"),
    ("form_discriminant", "VzJD", "i"),
    ("hasse_invariant", "VzID", "i"),
    ("is_isotropic", "VzID", "i"),
)


def load() -> c.CDLL:
    """Load an explicit path or the repository release library and set all signatures.

    Raises:
        LibraryNotFoundError: The chosen path cannot be loaded.
    """
    suffix = {"darwin": ".dylib", "win32": ".dll"}.get(sys.platform, ".so")
    fallback = Path(__file__).resolve().parents[2] / "target/release" / (
        "ricemath_padic_capi.dll" if sys.platform == "win32" else
        "libricemath_padic_capi" + suffix)
    selected = os.environ.get("RICEMATH_PADIC_LIB")
    try:
        library = c.CDLL(selected if selected is not None else str(fallback))
    except OSError as error:
        message = f"RICEMATH_PADIC_LIB={selected!r}; repository library: {fallback}: {error}"
        raise LibraryNotFoundError(message) from error
    for name, args, result in PROTOTYPES:
        function = getattr(library, "rm_padic_" + name)
        function.argtypes = [TYPES[t] for t in args]
        function.restype = TYPES[result]
    return library


LIB = load()
