"""Generate scalar and slice MEX bindings from the C ABI."""

import argparse
import difflib
import re
from itertools import pairwise
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEST = ROOT / "matlab/generated"
COPYRIGHT = "Copyright (c) 2026 Kevin J. Rice"


Row = tuple[str, str, str, list[tuple[str, str]]]


def bindings() -> tuple[list[Row], list[str]]:
    """Return supported declarations and explicitly skipped array declarations."""
    header = (ROOT / "capi/include/ricemath_padic.h").read_text()
    rows, skipped = [], []
    pattern = r"^(int32_t|const char \*)\s*(rm_padic_(\w+))\(([^;]+)\);"
    for result, cname, name, signature in re.findall(pattern, header, re.MULTILINE):
        if "(*" in signature:
            skipped.append(name)
            continue
        arguments = [] if signature == "void" else signature.split(", ")
        parsed = []
        for arg in arguments:
            match = re.fullmatch(r"(.+?)[ *]+(\w+)", arg)
            if match is None:
                message = f"Unsupported C argument in {cname}: {arg}"
                raise ValueError(message)
            parsed.append(match.groups())
        rows.append((result, cname, name, parsed))
    return rows, skipped


def visible(arguments: list[tuple[str, str]]) -> list[tuple[str, str]]:
    """Hide C lengths, output capacities and counts from MATLAB callers."""
    return [(typ, arg) for typ, arg in arguments if not arg.startswith("out")
            and arg not in {"detail", "count"} and typ != "size_t"]


def slices(arguments: list[tuple[str, str]]) -> set[str]:
    """Identify input pointers paired with a following length."""
    return {arg for (_, arg), (typ, _) in pairwise(arguments)
            if typ == "size_t" and not arg.startswith("out")}


def buffer_capacity(name: str) -> str:
    """Match the core buffer requirements within the C ABI limits."""
    if name == "digits":
        return "x.prec"
    if name.startswith("mahler_"):
        return "values_size"
    if name in {"newton_polygon", "root_valuations"}:
        return "coeffs_size"
    return "(coeffs_size > 0 ? coeffs_size - 1 : 0)"


def slice_declarations(typ: str, arg: str, position: int) -> list[str]:
    """Emit a bounded input slice and decode each MATLAB element."""
    base = typ.removeprefix("const ")
    value = (f"read_value(args[{position}], (mwIndex)element)"
             if base == "rm_padic_value" else
             f"read_{base}(args[{position}], (mwIndex)element)")
    return [f"    {base} {arg}[65] = {{0}};",
            f"    const size_t {arg}_size = slice_length(args[{position}]);",
            f"    for (size_t element = 0; element < {arg}_size; ++element) {{",
            f"        {arg}[element] = {value};", "    }"]


def scalar_argument(typ: str, arg: str, position: int, *, vector: bool) -> tuple[list[str], str]:
    """Emit an input scalar and its C call expression."""
    declarations = [f"    require_scalar(args[{position}]);"] if vector else []
    base = typ.removeprefix("const ")
    reader = {"rm_padic_value": "read_value", "rm_padic_int128": "read_wide"}.get(base)
    expression = (f"{reader}(args[{position}], index)" if reader else
                  (f"read_{typ}(args[{position}], index)" if typ in {"uint64_t", "int64_t"} else
                   f'({typ})read_number(args[{position}], index, "{typ}")'))
    declarations.append(f"    {base} {arg} = {expression};")
    return declarations, f"&{arg}" if reader else arg


def call_arguments(name: str, arguments: list[tuple[str, str]]) -> tuple[list, list, list]:
    """Emit C locals and arguments, including inferred lengths and capacities."""
    names = [arg for _, arg in visible(arguments)]
    arrays = slices(arguments)
    vector = any(typ == "size_t" for typ, _ in arguments)
    buffered = any(arg == "count" for _, arg in arguments)
    declarations, actual, outputs = [], [], []
    for position, (typ, arg) in enumerate(arguments):
        if arg in arrays:
            declarations += slice_declarations(typ, arg, names.index(arg))
            actual.append(arg)
        elif arg == "out_len":
            capacity = buffer_capacity(name)
            actual.append(capacity)
        elif typ == "size_t" and arg != "count":
            actual.append(arguments[position - 1][1] + "_size")
        elif arg == "count":
            declarations.append("    size_t count = 0;")
            actual.append("&count")
        elif arg == "detail":
            declarations.append("    rm_padic_error_detail detail = {0};")
            actual.append("&detail")
        elif arg.startswith("out"):
            declarations.append(f"    {typ} {arg}{'[64]' if buffered else ''} = {{0}};")
            actual.append(arg if buffered else f"&{arg}")
            outputs.append((typ, arg))
        else:
            scalar, expression = scalar_argument(typ, arg, names.index(arg), vector=vector)
            declarations += scalar
            actual.append(expression)
    return declarations, actual, outputs


def generate(rows: list[Row]) -> dict[Path, str]:
    """Build all generated content without touching disk."""
    files = {DEST / "miss_hit.cfg": "enable: false\n"}
    table = ["/* Generated by tools/matlab/gen_mex.py; do not edit. */"]
    for result, cname, name, arguments in rows:
        inputs = visible(arguments)
        arrays = slices(arguments)
        vector = any(typ == "size_t" for typ, _ in arguments)
        buffered = any(arg == "count" for _, arg in arguments)
        names = [arg for _, arg in inputs]
        help_lines = [f"function [result, varargout] = {name}({', '.join(names)})",
                      f"    % {name.upper()} Call the C library {name} function.",
                      f"    % Usage: result = ricemath.padic.{name}({', '.join(names)}).",
                      ("    % Inputs: real row/column slices, scalars; abs(integer) < 2^53."
                       if vector else
                       "    % Inputs: real arrays broadcast; integers satisfy abs(x) < 2^53."),
                      *( ["    % Slice lengths are inferred; buffer outputs are column vectors."]
                         if vector else []),
                      "    % Structs: p/unit or lo/hi uint64; val/prec double; fields use C names.",
                      "    % p: prime; val: powers of p; prec: base-p digits; others: integers.",
                      "    % Outputs: exact integer or struct with the C output field names.",
                      "    % Errors: ricemath:padic:<kind>, with C field and reason.",
                      f"    % {COPYRIGHT}"]
        call_args = ", " + ", ".join(names) if names else ""
        dispatch = "@" + name if vector else name
        help_lines += [(f'    [result, varargout{{1:nargout-1}}] = '
                        f'ricemath_padic_call("{dispatch}"{call_args});'), "end", ""]
        files[DEST / "+ricemath/+padic" / f"{name}.m"] = "\n".join(help_lines)
        table += [(f"static mxArray *call_{name}(const mxArray **args, mwIndex index, "
                   "rm_padic_error_detail *fault) {")]
        if not inputs:
            table += ["    (void)args; (void)index;"]
        elif arrays == set(names):
            table += ["    (void)index;"]
        declarations, actual, outputs = call_arguments(name, arguments)
        table += declarations
        call = f"{cname}({', '.join(actual)})"
        if outputs:
            table += [(f"    if (check_status({call}, &detail, fault)) {{ "
                       "return mxCreateDoubleMatrix(0, 0, mxREAL); }")]
            if buffered:
                typ, arg = outputs[0]
                table += [f"    mxArray *result = column(pack_{typ}({arg}[0]), count);",
                          "    for (size_t element = 0; element < count; ++element) {",
                          (f"        set_column(result, (mwIndex)element, "
                           f"pack_{typ}({arg}[element]));"),
                          "    }", "    return result;", "}"]
                continue
            packed = [f"pack_{typ}({arg})" for typ, arg in outputs]
            table += [f"    return {packed[0]};" if len(packed) == 1 else
                      f"    return pack_pair({', '.join(packed)});"]
        else:
            table += ["    (void)fault;"]
            table += [f"    return mxCreateString({call});" if result == "const char *" else
                      f"    return mxCreateDoubleScalar((double){call});"]
        table += ["}"]
    table += ["static const entry entries[] = {"]
    for _, _, name, args in rows:
        count = len(visible(args))
        vector = int(any(typ == "size_t" for typ, _ in args))
        table += [f'    {{"{name}", {count}, {vector}, call_{name}}},']
    table += ["};", ""]
    files[DEST / "ricemath_padic_mex_table.h"] = "\n".join(table)
    return files


def main() -> int:
    """Write outputs, check a reproducible tree, or list dispatch names."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--list", action="store_true")
    parser.add_argument("--list-skipped", action="store_true")
    options = parser.parse_args()
    rows, skipped = bindings()
    if options.list or options.list_skipped:
        names = skipped if options.list_skipped else [r[2] for r in rows]
        if names:
            print("\n".join(names))
        return 0
    files = generate(rows)
    stale = set(DEST.rglob("*")) - files.keys() if DEST.exists() else set()
    for path in sorted(set(files) | {p for p in stale if p.is_file()}):
        old = path.read_text() if path.exists() else ""
        new = files.get(path, "")
        if options.check and (old != new or path not in files or not path.exists()):
            print("".join(difflib.unified_diff(
                old.splitlines(keepends=True), new.splitlines(keepends=True),
                                             fromfile=str(path), tofile="regenerated")))
            return 1
        if not options.check:
            path.parent.mkdir(parents=True, exist_ok=True)
            if path in files:
                path.write_text(new)
            else:
                path.unlink()
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
