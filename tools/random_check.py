"""Draw replayable C inputs and compare the C number forms, without third-party modules."""

from __future__ import annotations

import argparse
import ast
import csv
import ctypes
import importlib
import importlib.util
import io
import math
import os
import random
import re
import secrets
import struct
import sys
import tempfile
from contextlib import redirect_stderr, redirect_stdout
from dataclasses import dataclass
from pathlib import Path
from types import ModuleType, SimpleNamespace
from typing import TYPE_CHECKING, Any, TextIO, cast
from unittest.mock import patch

if TYPE_CHECKING:
    from collections.abc import Callable

ROOT = Path(__file__).resolve().parents[1]
PREFIX = "rm_padic_"
DEFAULT_COUNT = 200
MAX_ATTEMPTS = 20
NATIVE_RELATIVE_LIMIT = 1 / 10000
EXACT_RELATIVE_LIMIT = 1 / 1000000000
EXACT_ABSOLUTE_LIMIT = 1 / 1000000000000
REAL_FACTOR_LOW = 1 / 4
REAL_FACTOR_HIGH = 4
UNCERTAINTY_LOW = 1 / 1000000
UNCERTAINTY_HIGH = 1 / 100
MPMATH_VERSION = "1.3.0"
REFERENCE_DIGITS = 50
TYPES = {
    "double": ctypes.c_double,
    "float": ctypes.c_float,
    "int8_t": ctypes.c_int8,
    "uint8_t": ctypes.c_uint8,
    "int16_t": ctypes.c_int16,
    "uint16_t": ctypes.c_uint16,
    "int32_t": ctypes.c_int32,
    "uint32_t": ctypes.c_uint32,
    "int64_t": ctypes.c_int64,
    "uint64_t": ctypes.c_uint64,
    "size_t": ctypes.c_size_t,
    "int": ctypes.c_int,
    "unsigned int": ctypes.c_uint,
}


@dataclass
class Param:
    """One named C argument with its original pointer qualification."""

    name: str
    type: str
    pointer: bool = False


@dataclass
class Function:
    """A direct return or a fallible single-output C export."""

    name: str
    inputs: list[Param]
    result: Param
    status: bool
    reason: str = ""


def parameters(text: str) -> list[Param]:
    """Parse declarators, retaining unrecognized types for explicit coverage errors."""
    result = []
    for item in text.split(","):
        if item.strip() in ("", "void"):
            continue
        match = re.fullmatch(r"\s*(.*?)\b(\w+)\s*", item)
        if not match:
            msg = f"unrecognized C parameter: {item}"
            raise ValueError(msg)
        type_ = " ".join(match[1].replace("const", "").replace("*", " ").split())
        result.append(Param(match[2], type_, "*" in match[1]))
    return result


def header(text: str) -> tuple[list[Function], dict]:
    """Read exported prototypes and recognize only scalar or number-form structures."""
    types = TYPES.copy()
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.DOTALL)
    for match in re.finditer(r"typedef struct (\w+)\s*\{([^}]+)\}\s*\w+\s*;", text):
        if "[" in match[2]:
            continue
        fields = parameters(match[2].strip().rstrip(";").replace(";", ","))
        names = [p.name for p in fields]
        if (
            names in (["numerator", "denominator"], ["num", "den"])
            or names in (["value", "standard_uncertainty"], ["value", "uncertainty"])
        ) and all(p.type in TYPES and not p.pointer for p in fields):
            types[match[1]] = type(
                match[1],
                (ctypes.Structure,),
                {"_fields_": [(p.name, TYPES[p.type]) for p in fields]},
            )
    functions = []
    pattern = r"(?m)^\s*([\w \t*]+?)\b(rm_padic_\w+)\s*\(([^;{}]*)\)\s*;"
    for match in re.finditer(pattern, text):
        args = parameters(match[3])
        status = bool(args and args[-1].type == "rm_padic_error_detail")
        args = args[:-1] if status else args
        outputs = [p for p in args if p.name == "out" or p.name.startswith("out_")]
        result = (
            outputs[0]
            if status and len(outputs) == 1
            else Param("return", " ".join(match[1].split()))
        )
        inputs = [p for p in args if p not in outputs]
        reason = exclusion(inputs, result, args, types, status=status)
        functions.append(Function(match[2], inputs, result, status, reason))
    declared = set(re.findall(r"\b(rm_padic_\w+)\s*\([^;{}]*\)\s*;", text))
    parsed = {f.name for f in functions}
    if declared != parsed:
        msg = f"unparsed C exports: {sorted(declared - parsed)}"
        raise ValueError(msg)
    if not functions:
        msg = "C header has no exported prototypes"
        raise ValueError(msg)
    return functions, types


def exclusion(
    inputs: list, result: Param, args: list, types: dict, *, status: bool
) -> str:
    """Give each ineligible ABI an explicit reason."""
    outputs = [p for p in args if p.name == "out" or p.name.startswith("out_")]
    if status and (len(outputs) != 1 or not result.pointer):
        return "multiple outputs or array output"
    if result.type not in types or (not status and "*" in result.type):
        return f"result is text or other structure: {result.type}"
    if any(p.type not in types for p in inputs):
        return "input is text or other structure"
    if any(
        p.pointer and not issubclass(types[p.type], ctypes.Structure) for p in inputs
    ):
        return "array or scalar pointer input"
    if any(
        p.name in ("out_len", "count", "len") or p.name.endswith("_len") for p in args
    ):
        return "array or batch call"
    return ""


def rows(path: Path) -> list[dict[str, str]]:
    """Read a tab-separated data list, ignoring comment lines."""
    if not path.exists():
        return []
    with path.open(encoding="utf-8", newline="") as stream:
        return list(
            csv.DictReader(
                (line for line in stream if not line.startswith("#")), delimiter="\t"
            )
        )


def number(text: str) -> float:
    """Read numeric examples with arithmetic, without evaluating executable text."""
    text = re.sub(r"(?<=\d)_(?:[ui](?:8|16|32|64|128)|f(?:32|64))\b", "", text)
    node = ast.parse(text.replace("_", ""), mode="eval").body
    return expression(node)


def expression(node: ast.expr) -> float:
    """Evaluate just literal numbers and their four elementary operations."""
    if (
        isinstance(node, ast.Constant)
        and isinstance(node.value, (int, float))
        and not isinstance(node.value, bool)
    ):
        return node.value
    if isinstance(node, ast.UnaryOp) and isinstance(node.op, (ast.UAdd, ast.USub)):
        return expression(node.operand) * (-1 if isinstance(node.op, ast.USub) else 1)
    if isinstance(node, ast.BinOp):
        a, b = expression(node.left), expression(node.right)
        if isinstance(node.op, ast.Add):
            return a + b
        if isinstance(node.op, ast.Sub):
            return a - b
        if isinstance(node.op, ast.Mult):
            return a * b
        if isinstance(node.op, ast.Div):
            return a / b
    msg = "example must contain only numeric arithmetic"
    raise ValueError(msg)


def examples(root: Path) -> dict[str, dict[str, str]]:
    """Read module lists first, with the joined list taking precedence."""
    found = {}
    for path in (
        *sorted((root / "docs/number-forms").glob("*.tsv")),
        root / "docs/number-forms.tsv",
    ):
        for row in rows(path):
            found[row["function"]] = row
    return found


def base_name(name: str) -> str:
    """Remove only a recognized form suffix and the library prefix."""
    return re.sub(r"_(f32|u|ratio|i64)$", "", name.removeprefix(PREFIX))


def source(f: Function, root: Path, ranges: list[dict], lists: dict) -> list | None:
    """Resolve ranges, then number-form examples, then simple YAML scalar examples."""
    name = f.name.removeprefix(PREFIX)
    selected = {r["input"]: r for r in ranges if r["function"] in (name, f.name)}
    text = lists.get(base_name(f.name), {}).get("example", "")
    if not text:
        path = root / "spec/functions" / f"{base_name(f.name)}.yaml"
        if path.exists():
            match = re.search(
                r"(?m)^example:\s*(.+)$", path.read_text(encoding="utf-8")
            )
            text = match[1].strip().strip("\"'") if match else ""
    values = text.strip().removeprefix("(").removesuffix(")").split(",") if text else []
    result = []
    for i, p in enumerate(f.inputs):
        if p.name in selected:
            r = selected[p.name]
            low, high = number(r["low"]), number(r["high"])
            if low > high or r["kind"] not in ("real", "log", "integer"):
                msg = f"invalid range for {f.name}.{p.name}"
                raise ValueError(msg)
            result.append((low, high, r["kind"]))
        elif i < len(values):
            value = number(values[i])
            result.append((value, value, "example"))
        else:
            return None
    return result


def draw(f: Function, specs: list, rng: random.Random, types: dict) -> list:
    """Draw bounded values; forms receive rounded floats or small exact ratios."""
    values = []
    for p, (low, high, kind) in zip(f.inputs, specs, strict=True):
        ctype = types[p.type]
        if kind == "integer":
            value = rng.randint(int(low), int(high))
        elif kind == "log":
            value = math.exp(rng.uniform(math.log(low), math.log(high)))
        elif kind == "example":
            value = (
                low
                if ctype not in (ctypes.c_double, ctypes.c_float)
                else low
                * math.exp(
                    rng.uniform(math.log(REAL_FACTOR_LOW), math.log(REAL_FACTOR_HIGH))
                )
            )
        else:
            value = rng.uniform(low, high)
        if issubclass(ctype, ctypes.Structure):
            fields = ctype._fields_
            if fields[0][0] == "value":
                value = ctype(
                    value, abs(value) * rng.uniform(UNCERTAINTY_LOW, UNCERTAINTY_HIGH)
                )
            else:
                low_num = (
                    -1000 if cast("ctypes.c_int64", fields[0][1](-1)).value < 0 else 0
                )
                value = ctype(rng.randint(low_num, 1000), rng.randint(1, 1000))
        elif ctype not in (ctypes.c_double, ctypes.c_float):
            value = int(value)
            if ctype(value).value != value:
                msg = f"range overflows {p.type}"
                raise ValueError(msg)
        elif ctype == ctypes.c_float:
            value = ctype(value).value
        values.append(value)
    return values


def invoke(lib: object, f: Function, values: list, types: dict) -> object | None:
    """Call an export with declared ctypes types and caller-owned output storage."""
    call = getattr(lib, f.name)
    call.argtypes = [
        ctypes.POINTER(types[p.type]) if p.pointer else types[p.type] for p in f.inputs
    ]
    call.restype = ctypes.c_int32 if f.status else types[f.result.type]
    args = [
        ctypes.byref(v) if p.pointer else v
        for p, v in zip(f.inputs, values, strict=True)
    ]
    if not f.status:
        result = call(*args)
        return (
            result
            if isinstance(result, ctypes.Structure)
            else result.value
            if hasattr(result, "value")
            else result
        )
    output = types[f.result.type]()
    call.argtypes += [ctypes.POINTER(types[f.result.type]), ctypes.c_void_p]
    code = call(*args, ctypes.byref(output), None)
    if code:
        return None
    return output if isinstance(output, ctypes.Structure) else output.value


def scalar(value: object) -> float:
    """Convert a number-form value to the corresponding plain argument or result."""
    if isinstance(value, ctypes.Structure):
        fields = value._fields_
        a, b = (getattr(value, field[0]) for field in fields)
        return a if fields[0][0] == "value" else a / b
    if isinstance(value, (int, float)):
        return value
    msg = "expected a numeric scalar or number-form structure"
    raise TypeError(msg)


def cell(value: object, type_: str, types: dict) -> str:
    """Encode one table cell with exact floating-point bits."""
    if isinstance(value, ctypes.Structure):
        fields = value._fields_
        a, b = (getattr(value, field[0]) for field in fields)
        if fields[0][0] == "value":
            return f"u:{cell(a, 'double', types)},{cell(b, 'double', types)}"
        return f"r:{a}/{b}"
    if types[type_] in (ctypes.c_double, ctypes.c_float):
        return (
            ("f:" + struct.pack(">f", value).hex())
            if type_ == "float"
            else ("d:" + struct.pack(">d", value).hex())
        )
    return f"i:{value}"


def table_row(f: Function, values: list, result: object, types: dict) -> str:
    """Encode a complete table row, with one input per cell."""
    cells = [cell(v, p.type, types) for p, v in zip(f.inputs, values, strict=True)]
    return "\t".join(
        [f.name.removeprefix(PREFIX), *cells, cell(result, f.result.type, types)]
    )


def compare(f: Function, actual: object, expected: object, mode: str) -> tuple:
    """Apply the specified form-specific bit or relative/absolute check."""
    a, b = scalar(actual), scalar(expected)
    difference = abs(a - b)
    limit = 0
    if f.name.endswith("_f32") and mode == "native":
        limit = NATIVE_RELATIVE_LIMIT * abs(b)
        valid = math.isfinite(a) and difference <= limit
    elif f.name.endswith(("_ratio", "_i64")) and mode == "exact":
        limit = max(EXACT_ABSOLUTE_LIMIT, EXACT_RELATIVE_LIMIT * abs(b))
        valid = math.isfinite(a) and difference <= limit
    elif f.name.endswith("_f32"):
        valid = struct.pack(">f", a) == struct.pack(">f", ctypes.c_float(b).value)
    else:
        valid = struct.pack(">d", a) == struct.pack(">d", b)
    if f.name.endswith("_u"):
        if not isinstance(actual, ctypes.Structure):
            return False, difference, limit
        uncertainty = getattr(actual, actual._fields_[1][0])
        valid = valid and math.isfinite(uncertainty) and uncertainty >= 0
    return valid, difference, limit


class DrawRandom(random.Random):
    """A seeded generator exclusively for reproducible test input, never for secrets."""


@dataclass
class Session:
    """Own one run's inputs, counters and diagnostics."""

    lib: object
    functions: list[Function]
    types: dict
    root: Path
    seed: int
    count: int
    table: TextIO
    failures: int = 0
    cases: int = 0
    drawn: int = 0

    def failure(self, f: Function, values: list, results: tuple, limits: tuple) -> None:
        """Print a failed case with decimal values, bits, comparison and limit."""
        inputs = ",".join(
            f"{scalar(v):.17g}[{cell(v, p.type, self.types)}]"
            for p, v in zip(f.inputs, values, strict=True)
        )
        actual, expected = results
        difference, limit = limits
        print(
            f"FAIL seed {self.seed} {f.name} inputs {inputs} actual {actual!s} "
            f"expected {expected!s} difference {difference} limit {limit}"
        )
        self.failures += 1

    def case(self, f: Function, specs: list, rng: DrawRandom, lists: dict) -> None:
        """Retry rejected inputs at most twenty times, then check a valid form."""
        by_name = {p.name: p for p in self.functions}
        values = []
        values: list = []
        for _attempt in range(MAX_ATTEMPTS):
            values = draw(f, specs, rng, self.types)
            actual = invoke(self.lib, f, values, self.types)
            if actual is None:
                continue
            plain = by_name.get(PREFIX + base_name(f.name))
            if base_name(f.name) != f.name.removeprefix(PREFIX) and (
                plain is None or plain.reason
            ):
                msg = f"missing eligible plain function for {f.name}"
                raise ValueError(msg)
            expected = None
            if plain is not None and plain.name != f.name:
                inputs = [scalar(v) for v in values]
                expected = invoke(self.lib, plain, inputs, self.types)
                if expected is None:
                    continue
                self.table.write(table_row(plain, inputs, expected, self.types) + "\n")
            break
        else:
            self.failure(f, values, ("no valid case", "success"), ("n/a", MAX_ATTEMPTS))
            return
        self.table.write(table_row(f, values, actual, self.types) + "\n")
        self.cases += 1
        if expected is not None and plain is not None:
            column = {
                "f32": "f32",
                "u": "uncertain",
                "ratio": "ratio",
                "i64": "integer",
            }
            mode = lists.get(base_name(f.name), {}).get(
                column[f.name.rsplit("_", 1)[1]], "rounded"
            )
            valid, difference, limit = compare(f, actual, expected, mode)
            if not valid:
                results = (
                    f"{scalar(actual):.17g}[{cell(actual, f.result.type, self.types)}]",
                    f"{scalar(expected):.17g}[{cell(expected, plain.result.type, self.types)}]",
                )
                self.failure(f, values, results, (difference, limit))

    def run(self) -> int:
        """Draw all eligible functions and require accounted-for exclusions."""
        self.table.write(f"# seed {self.seed}\n")
        rng = DrawRandom(self.seed)
        directory = self.root / "tools/random_inputs.d"
        ranges, lists = rows(directory / "ranges.tsv"), examples(self.root)
        excluded = {
            r["function"]: r["reason"] for r in rows(directory / "not-drawn.tsv")
        }
        findings = {r["function"] for r in rows(directory / "findings.tsv")}
        print(f"open findings: {len(findings)}")
        missing = []
        for f in self.functions:
            name = f.name.removeprefix(PREFIX)
            if name in findings or f.name in findings:
                if name not in excluded:
                    msg = f"not-drawn.tsv needs {name} with its open finding reason"
                    raise ValueError(msg)
                continue
            specs = None if f.reason else source(f, self.root, ranges, lists)
            reason = f.reason or ("no input source" if specs is None else "")
            if reason or specs is None:
                if excluded.get(name) != reason:
                    msg = f"not-drawn.tsv needs {name}\t{reason}"
                    raise ValueError(msg)
                if not f.reason:
                    missing.append(name)
                continue
            self.drawn += 1
            for _ in range(self.count):
                self.case(f, specs, rng, lists)
        print(
            f"no inputs: {len(missing)}"
            + (": " + ", ".join(missing) if missing else "")
        )
        return self.finish()

    def finish(self) -> int:
        """Require a nonempty table and print the replay command on any failure."""
        if not self.cases:
            self.failures += 1
            print("FAIL table has no case")
        if self.failures:
            print(
                f"random check: {self.failures} failures; "
                f"repeat with RICEMATH_RANDOM_SEED={self.seed}"
            )
            return 1
        print(f"random check: {self.cases} cases, {self.drawn} functions, 0 failures")
        return 0


def load_mpmath() -> ModuleType:
    """Return mpmath at the pinned version; a missing or other version is an error, never a skip."""
    try:
        mpmath = importlib.import_module("mpmath")
    except ImportError:
        mpmath = None
    if mpmath is None or mpmath.__version__ != MPMATH_VERSION:
        print(f"MISSING TOOL: mpmath (version {MPMATH_VERSION})", file=sys.stderr)
        sys.exit(1)
    mpmath.mp.__setattr__("dps", REFERENCE_DIGITS)
    return mpmath


def import_program(root: Path, relative: str) -> object:
    """Import an oracle program as a module, proving that the import writes no table."""
    path = root / relative
    data = root / "tests/data"
    before = {p: p.read_bytes() for p in data.glob("*")} if data.is_dir() else {}
    sys.path.insert(0, str(path.parent))
    try:
        spec = importlib.util.spec_from_file_location("reference_" + path.stem, path)
        if spec is None or spec.loader is None:
            msg = f"cannot import reference program {relative}"
            raise ValueError(msg)
        module = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(module)
    finally:
        sys.path.remove(str(path.parent))
    after = {p: p.read_bytes() for p in data.glob("*")} if data.is_dir() else {}
    if before != after:
        msg = f"importing {relative} wrote a file"
        raise ValueError(msg)
    return module


@dataclass
class Reference:
    """One line of tools/random_reference.d/: an independent calculation or a reason for none."""

    program: str
    callable: str
    arguments: list[str]
    relative: float
    absolute: float
    source: str


def references(root: Path) -> dict[str, Reference]:
    """Read each PROGRAM.tsv of the reference folder."""
    found = {}
    for path in sorted((root / "tools/random_reference.d").glob("*.tsv")):
        for r in rows(path):
            if r["callable"] == "none":
                found[r["function"]] = Reference(
                    r["program"], "none", [], 0, 0, r["source"]
                )
            else:
                found[r["function"]] = Reference(
                    r["program"],
                    r["callable"],
                    r["arguments"].split(","),
                    number(r["relative_limit"]),
                    number(r["absolute_limit"]),
                    r["source"],
                )
    return found


@dataclass
class ReferenceSession:
    """Compare drawn Rust results with the reference of each listed function."""

    lib: object
    functions: list[Function]
    types: dict
    root: Path
    seed: int
    count: int
    mpmath: Any
    failures: int = 0
    complete: bool = False
    cases: int = 0

    def check(
        self,
        f: Function,
        ref: Reference,
        func: Callable[..., Any],
        specs: list,
        rng: DrawRandom,
    ) -> None:
        """Draw retry-bounded inputs, calculate again at 50 digits and compare within the limit."""
        values: list = []
        for _attempt in range(MAX_ATTEMPTS):
            values = draw(f, specs, rng, self.types)
            actual = invoke(self.lib, f, values, self.types)
            if actual is not None:
                break
        else:
            self.fail(f, values, "no valid case", "success", "n/a", MAX_ATTEMPTS)
            return
        named = {p.name: scalar(v) for p, v in zip(f.inputs, values, strict=True)}
        expected = self.mpmath.mpf(func(*(named[a] for a in ref.arguments)))
        got = self.mpmath.mpf(scalar(actual))
        difference = abs(got - expected)
        limit = max(ref.absolute, ref.relative * abs(expected))
        self.cases += 1
        if not difference <= limit:
            self.fail(f, values, actual, expected, difference, limit)

    def fail(
        self, f: Function, values: list, actual: object, expected: object, *rest: object
    ) -> None:
        """Print the seed, function, inputs, both results, difference and limit."""
        inputs = ",".join(
            f"{scalar(v):.17g}[{cell(v, p.type, self.types)}]"
            for p, v in zip(f.inputs, values, strict=True)
        )
        print(
            f"FAIL seed {self.seed} {f.name} inputs {inputs} rust {actual!s} "
            f"reference {expected!s} difference {rest[0]} limit {rest[1]}"
        )
        self.failures += 1

    def inputs(self) -> tuple[list, dict, set]:
        """Read every ranges file, the number-form examples and the open findings."""
        directory = self.root / "tools/random_inputs.d"
        ranges = [
            r for path in sorted(directory.glob("ranges*.tsv")) for r in rows(path)
        ]
        findings = {r["function"] for r in rows(directory / "findings.tsv")}
        return ranges, examples(self.root), findings

    def run(self) -> int:
        """Run every function that has a reference line and count the others."""
        rng = DrawRandom(self.seed)
        ranges, lists, findings = self.inputs()
        lines = references(self.root)
        modules: dict[str, object] = {}
        compared = none = missing = 0
        for f in self.functions:
            name = f.name.removeprefix(PREFIX)
            if name in findings or f.name in findings:
                continue
            ref = lines.get(name)
            if ref is None:
                missing += f.reason == ""
                continue
            none += ref.callable == "none"
            if ref.callable == "none" or f.reason:
                continue
            specs = source(f, self.root, ranges, lists)
            if specs is None:
                msg = f"no input source for reference of {name}"
                raise ValueError(msg)
            if ref.program not in modules:
                modules[ref.program] = import_program(self.root, ref.program)
            func = getattr(modules[ref.program], ref.callable)
            compared += 1
            for _ in range(self.count):
                self.check(f, ref, func, specs, rng)
        print(
            f"reference: {compared} functions, none: {none}, no line: {missing}, "
            f"open findings: {len(findings)}"
        )
        return self.finish(compared, missing)

    def finish(self, compared: int, missing: int) -> int:
        """Report the failures of the run and return the exit status."""
        if self.complete and missing:
            self.failures += 1
            print(
                f"FAIL {missing} drawn functions have no line in tools/random_reference.d/"
            )
        if not self.cases:
            self.failures += 1
            print("FAIL reference run has no case")
        if self.failures:
            print(
                f"random check: {self.failures} failures; "
                f"repeat with RICEMATH_RANDOM_SEED={self.seed}"
            )
            return 1
        print(
            f"random check: {self.cases} reference cases, {compared} functions, 0 failures"
        )
        return 0


def library(path: Path) -> ctypes.CDLL:
    """Load the gate-built library, failing when absent or unloadable."""
    if not path.is_file():
        msg = f"missing C library: {path}"
        raise ValueError(msg)
    return ctypes.CDLL(str(path.resolve()))


def main(argv: list[str] | None = None) -> int:
    """Parse the command line and run the checker or its isolated contract tests."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--count", type=int, default=DEFAULT_COUNT)
    parser.add_argument("--table", type=Path)
    parser.add_argument(
        "--library",
        type=Path,
        default=ROOT / "target/release/libricemath_padic_capi.so",
    )
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument("--reference", action="store_true")
    parser.add_argument("--complete", action="store_true")
    args = parser.parse_args(argv)
    if args.self_test:
        self_test()
        self_test_reference()
        return 0
    seed = (
        int(os.environ["RICEMATH_RANDOM_SEED"])
        if "RICEMATH_RANDOM_SEED" in os.environ
        else secrets.randbits(63)
    )
    if args.count < 1:
        parser.error("--count must be positive")
    print(f"random check: seed {seed}")
    functions, types = header(
        (ROOT / "capi/include/ricemath_padic.h").read_text(encoding="utf-8")
    )
    lib = library(args.library)
    if args.reference:
        return ReferenceSession(
            lib,
            functions,
            types,
            ROOT,
            seed,
            args.count,
            load_mpmath(),
            complete=args.complete,
        ).run()
    if args.table:
        with args.table.open("w", encoding="utf-8", newline="\n") as table:
            return Session(lib, functions, types, ROOT, seed, args.count, table).run()
    return Session(lib, functions, types, ROOT, seed, args.count, io.StringIO()).run()


def self_test() -> None:
    """Prove replay, fresh seeds, retry bounds, failures and all form rules."""
    fake_header = """
    typedef struct ratio { int64_t numerator; int64_t denominator; } ratio;
    typedef struct uncertain { double value; double standard_uncertainty; } uncertain;
    double rm_padic_square(double x);
    float rm_padic_square_f32(float x);
    uncertain rm_padic_square_u(uncertain x);
    double rm_padic_square_ratio(ratio x);
    double rm_padic_square_i64(int64_t x);
    int32_t rm_padic_retry(double x, double *out, rm_padic_error_detail *detail);
    """
    functions, types = header(fake_header)
    state = SimpleNamespace(wrong="", calls=0, rejects=0)

    def square(x: float) -> float:
        return x * x

    def single(x: float) -> float:
        return ctypes.c_float(x * x + int(state.wrong == "f32")).value

    def uncertain(x: ctypes.Structure) -> object:
        return types["uncertain"](
            scalar(x) ** 2 + int(state.wrong == "u"), getattr(x, x._fields_[1][0])
        )

    def ratio(x: ctypes.Structure) -> float:
        return scalar(x) ** 2 + int(state.wrong == "ratio")

    def whole(x: int) -> float:
        return x * x + int(state.wrong == "i64")

    def retry(x: float, out: ctypes.c_void_p, _detail: object) -> int:
        state.calls += 1
        if state.calls <= state.rejects:
            return 2
        ctypes.cast(out, ctypes.POINTER(ctypes.c_double))[0] = x
        return 0

    lib = SimpleNamespace(
        rm_padic_square=square,
        rm_padic_square_f32=single,
        rm_padic_square_u=uncertain,
        rm_padic_square_ratio=ratio,
        rm_padic_square_i64=whole,
        rm_padic_retry=retry,
    )
    with tempfile.TemporaryDirectory() as temporary:
        root = Path(temporary)
        directory = root / "tools/random_inputs.d"
        directory.mkdir(parents=True)
        (root / "capi/include").mkdir(parents=True)
        (root / "capi/include/ricemath_padic.h").write_text(
            fake_header, encoding="utf-8"
        )
        (directory / "ranges.tsv").write_text(
            "function\tinput\tlow\thigh\tkind\n"
            + "".join(
                f"{f.name.removeprefix(PREFIX)}\tx\t1\t10\treal\n" for f in functions
            ),
            encoding="utf-8",
        )
        with patch.dict(globals(), {"ROOT": root, "library": lambda _path: lib}):
            a = exercise_main(root, "17")
            assert a == exercise_main(root, "17"), "fixed seed must replay bytes"
            with patch.object(secrets, "randbits", side_effect=[101, 102]) as entropy:
                b, c = exercise_main(root, None), exercise_main(root, None)
                assert b[1].splitlines()[0] == "random check: seed 101"
                assert c[1].splitlines()[0] == "random check: seed 102"
                assert b[2] != c[2]
                assert entropy.call_args_list[0].args == (63,)
            for form in ("f32", "u", "ratio", "i64"):
                state.wrong = form
                status, output, _ = exercise_main(root, "17")
                assert status == 1
                for text in (
                    "seed 17",
                    f"square_{form}",
                    "inputs",
                    "actual",
                    "expected",
                    "difference",
                    "limit",
                    "repeat with RICEMATH_RANDOM_SEED=17",
                ):
                    assert text in output, text
            state.wrong = ""
            state.calls, state.rejects = 0, MAX_ATTEMPTS - 1
            assert exercise_main(root, "17")[0] == 0
            assert state.calls == MAX_ATTEMPTS + 1  # two requested cases
            state.calls, state.rejects = 0, 1000
            assert exercise_main(root, "17")[0] == 1
            assert state.calls == 2 * MAX_ATTEMPTS
        self_test_coverage(root, functions, types, lib)
    print("random check: self-test passed")


def self_test_reference() -> None:
    """Prove replay, a wrong reference, an import that writes and a missing tool."""
    fake_header = "double rm_padic_square(double x);\n"
    functions, types = header(fake_header)
    lib = SimpleNamespace(rm_padic_square=lambda x: x * x)
    with tempfile.TemporaryDirectory() as temporary:
        root = Path(temporary)
        (root / "tools/random_inputs.d").mkdir(parents=True)
        (root / "tools/random_reference.d").mkdir(parents=True)
        (root / "tools/random_inputs.d/ranges.tsv").write_text(
            "function\tinput\tlow\thigh\tkind\nsquare\tx\t1\t10\treal\n",
            encoding="utf-8",
        )
        columns = "function\tprogram\tcallable\targuments\trelative_limit\tabsolute_limit\tsource\n"
        line = "square\tprog.py\tsquare\tx\t1e-9\t0\tself-test\n"
        (root / "tools/random_reference.d/prog.tsv").write_text(
            columns + line, encoding="utf-8"
        )
        mpmath = load_mpmath()

        def run(program: str, seed: int) -> tuple[int, str]:
            (root / "prog.py").write_text(program, encoding="utf-8")
            output = io.StringIO()
            with redirect_stdout(output):
                status = ReferenceSession(
                    lib, functions, types, root, seed, 3, mpmath
                ).run()
            return status, output.getvalue()

        good = "def square(x):\n    return x * x\n"
        assert run(good, 5)[0] == 0
        listing = root / "tools/random_reference.d/prog.tsv"
        listing.write_text(columns, encoding="utf-8")
        output = io.StringIO()
        with redirect_stdout(output):
            strict = ReferenceSession(
                lib, functions, types, root, 5, 3, mpmath, complete=True
            ).run()
        assert strict == 1
        assert "have no line" in output.getvalue()
        listing.write_text(columns + line, encoding="utf-8")
        assert run(good, 5) == run(good, 5), "fixed seed must replay bytes"
        status, output = run("def square(x):\n    return x * x + 1\n", 5)
        assert status == 1
        for text in (
            "seed 5",
            "square",
            "inputs",
            "rust",
            "reference",
            "difference",
            "limit",
        ):
            assert text in output, text
        assert output.splitlines()[-1].endswith("repeat with RICEMATH_RANDOM_SEED=5")
        (root / "tests/data").mkdir(parents=True)
        writer = (
            good
            + "from pathlib import Path\n"
            + "Path(__file__).with_name('tests').joinpath('data/x').write_text('x')\n"
        )
        assert "wrote a file" in str(_error(lambda: run(writer, 5)))
    with patch.dict(sys.modules, {"mpmath": None}), redirect_stderr(io.StringIO()):
        assert _error(load_mpmath, SystemExit) is not None
    print("random check: reference self-test passed")


def _error(
    call: Callable[[], object], kind: type[BaseException] = ValueError
) -> BaseException | None:
    """Return the exception of kind that a call raises, or None."""
    try:
        call()
    except kind as error:
        return error
    return None


def exercise_main(root: Path, seed: str | None) -> tuple[int, str, bytes]:
    """Capture the actual CLI path and table bytes under a temporary environment."""
    env = os.environ.copy()
    env.pop("RICEMATH_RANDOM_SEED", None)
    if seed is not None:
        env["RICEMATH_RANDOM_SEED"] = seed
    output = io.StringIO()
    path = root / "cases.tsv"
    with patch.dict(os.environ, env, clear=True), redirect_stdout(output):
        status = main(["--count", "2", "--table", str(path)])
    return status, output.getvalue(), path.read_bytes()


def self_test_coverage(root: Path, functions: list, types: dict, lib: object) -> None:
    """Require explicit exclusions, finite uncertainty and a nonempty table."""
    text = (ROOT / "capi/include/ricemath_padic.h").read_text(encoding="utf-8")
    real, _ = header(text)
    assert any(f.name == "rm_padic_version" for f in real)
    assert any(f.name == "rm_padic_error_kind_name" for f in real)
    excluded = {
        r["function"]: r["reason"]
        for r in rows(ROOT / "tools/random_inputs.d/not-drawn.tsv")
    }
    assert all(
        excluded.get(f.name.removeprefix(PREFIX)) == f.reason for f in real if f.reason
    )
    output = io.StringIO()
    with redirect_stdout(output):
        assert Session(lib, [], types, root, 17, 1, io.StringIO()).run() == 1
    assert "table has no case" in output.getvalue()
    f = functions[2]
    assert not compare(f, types["uncertain"](4, -1), 4, "rounded")[0]
    assert not compare(f, types["uncertain"](4, float("nan")), 4, "rounded")[0]
    assert compare(functions[1], 4 + (1 / 100000), 4, "native")[0]
    assert not compare(functions[1], 5, 4, "native")[0]
    assert compare(functions[3], 4 + (1 / 10000000000), 4, "exact")[0]
    assert not compare(functions[3], 5, 4, "exact")[0]
    error_text = ""
    try:
        library(root / "absent-library")
    except ValueError as error:
        error_text = str(error)
    assert "missing C library" in error_text


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, ValueError, OverflowError, KeyError) as error:
        print(f"random check: ERROR: {error}", file=sys.stderr)
        sys.exit(1)
