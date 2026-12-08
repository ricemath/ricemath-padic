"""Generate the C99 interface from capi/src/lib.rs, or verify it with --check."""

import pathlib
import re
import sys
from typing import NoReturn

ROOT = pathlib.Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi/include/ricemath_padic.h"
TYPES = {"u64": "uint64_t", "i64": "int64_t", "u32": "uint32_t", "i32": "int32_t",
         "usize": "size_t", "f64": "double", "c_char": "char",
         "RmPadicVertex": "rm_padic_vertex", "RmPadicRootValuation": "rm_padic_root_valuation",
         "RmPadicValue": "rm_padic_value", "RmPadicInt128": "rm_padic_int128",
         "RmPadicErrorDetail": "rm_padic_error_detail"}
INFALLIBLE = {"rm_padic_error_kind", "rm_padic_error_kind_name", "rm_padic_version"}
GROUPS = {"constructors": "new zero",
          "valuation": ("valuation rational_valuation factorial_valuation binomial_valuation "
                        "padic_abs"),
          "convert": "from_integer from_rational", "arith": "add sub mul div neg inverse pow",
          "logexp": "log exp", "gamma": "morita_gamma", "roots": "sqrt is_square teichmuller",
          "expansion": "digits from_digits to_rational",
          "hensel": "roots_mod_p hensel_lift simple_roots",
          "status": "error_kind error_kind_name version"}
CONSTANTS = {"ricemath_padic::MAX_MODULUS": "4611686018427387904",
             "ricemath_padic::MAX_VALUATION": "1073741824"}
PREAMBLE = (ROOT / "tools/capi/preamble.h.in").read_text(encoding="utf-8").removesuffix("\n")
HELPERS = """static inline rm_padic_int128 rm_padic_int128_from_i64(int64_t v) {
    rm_padic_int128 n = { (uint64_t)v, v < 0 ? UINT64_MAX : UINT64_C(0) }; return n; }
static inline rm_padic_int128 rm_padic_int128_from_u64(uint64_t v) {
    rm_padic_int128 n = { v, UINT64_C(0) }; return n; }"""
SIGNATURE = r'pub (?:unsafe )?extern "C" fn (\w+|\$name)\s*\(([^)]*)\)\s*->\s*([^\{]+)\{'
ITEMS = (r"pub const RM_PADIC_\w+:[^;]+;|#\[repr\(C\)\].*?\n\}|"
         r'^padic_\w+!\([^\n]+|pub (?:unsafe )?extern "C" fn [^{]+\{')


def fail(line: str) -> NoReturn:
    """Stop with exit status 2 and report the line that cannot be mapped."""
    print(f"gen_capi: cannot map: {line}", file=sys.stderr)
    sys.exit(2)


def required(pattern: str, line: str) -> re.Match[str]:
    """Return the full match of the pattern, or stop through fail."""
    match =re.fullmatch(pattern, line, re.DOTALL)
    if match is None:
        fail(line)
    return match


def c_type(rust: str, source: str = "") -> str:
    """Map a Rust type to its C99 spelling, or stop through fail if unknown."""
    if rust.startswith("*const "):
        return "const " + c_type(rust[7:], source) + " *"
    if rust.startswith("*mut "):
        return c_type(rust[5:], source) + " *"
    if rust not in TYPES:
        fail(source or rust)
    return TYPES[rust]


def declaration(name: str, args: str, result: str) -> str:
    """Return the C99 prototype of one exported Rust function."""
    fields = [s.strip() for s in args.split(",") if s.strip()]
    if name not in INFALLIBLE and (not fields or fields[-1] != "detail: *mut RmPadicErrorDetail"):
        fail(f"{name}({args}) -> {result}")
    params = []
    for field in fields:
        key, kind = required(r"(\w+): (.+)", field).groups()
        params.append(f"{c_type(kind, field)}{'' if kind.startswith('*') else ' '}{key}")
    prefix = c_type(result) + ("" if result.startswith("*") else " ")
    return f"{prefix}{name}({', '.join(params) or 'void'});"


def group(name: str) -> str:
    """Return the header section key of an exported function name."""
    short = name.removeprefix("rm_padic_")
    return next((key for key, names in GROUPS.items() if short in names.split()), "exports")


def data_item(line: str) -> str:
    """Return the C99 define or typedef of one constant or repr(C) struct."""
    if line.startswith("pub const"):
        name, kind, value = required(r"pub const (\w+): (\w+) = (.+);", line).groups()
        value = CONSTANTS.get(value, value)
        if not value.isdecimal() or kind not in {"i32", "u32", "u64"}:
            fail(line)
        return f"#define {name} {value if kind == 'i32' else f'UINT{kind[1:]}_C({value})'}"
    if line.startswith("#[repr"):
        match = re.search(r"pub struct (\w+) \{(.*)\n\}", line, re.DOTALL)
        if match is None:
            fail(line)
        name, body = match.groups()
        fields = []
        for raw in body.splitlines():
            field = raw.strip()
            if not field or field.startswith("///"):
                continue
            key, kind = required(r"pub (\w+): (.+),", field).groups()
            array = re.fullmatch(r"\[c_char; (32|128)\]", kind)
            fields.append(f"char {key}[{array[1]}];" if array else f"{c_type(kind, field)} {key};")
        return f"typedef struct {c_type(name)} {{ {' '.join(fields)} }} {c_type(name)};"
    fail(line)


def generate(source: str) -> str:
    """Return the whole C99 header generated from the Rust source text."""
    output = [PREAMBLE]
    macros = {}
    for macro in re.finditer(r"macro_rules! (padic_\w+) \{(.*?)\n\}", source, re.DOTALL):
        match = re.search(SIGNATURE, macro[2], re.DOTALL)
        if match is None:
            fail(macro[0])
        macros[macro[1]] = match.groups()[1:]
    previous, helpers = "", False
    for item in re.finditer(ITEMS, source, re.DOTALL | re.MULTILINE):
        line = item[0]
        if line.startswith(("pub const", "#[repr")):
            output.append(data_item(line))
            continue
        if "$name" in line:
            continue
        if not helpers:
            output.append(HELPERS)
            helpers = True
        if line.startswith("padic_"):
            match = re.match(r'([^!]+)!\("[^"\n]*", (\w+),', line)
            if match is None or match[1] not in macros:
                fail(line)
            name = match[2]
            args, result = macros[match[1]]
        else:
            name, args, result = required(SIGNATURE, line).groups()
        current = group(name)
        if current != previous:
            output.append(f"/* {current} */")
            previous = current
        output.append(declaration(name, " ".join(args.split()), result.strip()))
    return "\n".join([*output, "#ifdef __cplusplus\n}\n#endif\n#endif\n"])


def main() -> int:
    """Write nothing; print the header, or check it with --check, and return the status."""
    content = generate((ROOT / "capi/src/lib.rs").read_text(encoding="utf-8"))
    if sys.argv[1:] == ["--check"]:
        if not HEADER.exists() or HEADER.read_text(encoding="utf-8") != content:
            print("stale: capi/include/ricemath_padic.h")
            return 1
    elif sys.argv[1:]:
        fail("usage: python3 -I tools/gen_capi.py [--check]")
    else:
        HEADER.parent.mkdir(parents=True, exist_ok=True)
        HEADER.write_text(content, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main())
