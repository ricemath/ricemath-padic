#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Compare concurrent fixture calls with serial results and per-call faults."""

from concurrent.futures import ThreadPoolExecutor
from time import monotonic

import ricemath_padic as padic
from test_replay import (
    FUNCTION_NAMES,
    FUNCTIONS,
    Row,
    decode_arguments,
    encode_result,
    read_results,
    require,
)

TIME_LIMIT = 20


def snapshot(row: Row) -> tuple[object, ...]:
    """Run a row with private buffers and retain exact bits or copied error metadata."""
    function = FUNCTIONS[FUNCTION_NAMES[row.number]]
    args = decode_arguments(row.inputs, function.inputs)
    if function.order:
        args = [args[i] for i in function.order]
    output = None
    if function.capacity:
        output = [None] * (len(args[0]) if function.capacity == -1 else function.capacity)
        args.append(output)
    try:
        result = function.call(*args)
    except padic.PadicError as error:
        return (type(error), error.status, error.name, vars(error))
    return (encode_result(output[:result] if output is not None else result, function.output),)


def test_threads_equal_serial_bits() -> None:
    """Given eight threads, when every function runs four times, then serial bits agree in 20 s."""
    started = monotonic()
    rows, _ = read_results()
    require(rows, "thread replay must contain native R lines")
    require(
        {FUNCTION_NAMES[row.number] for row in rows} == set(FUNCTIONS),
        "thread replay must cover every fixture function",
    )
    # Full fixture replay is separate; use a success and an error per function here.
    cases: dict[tuple[int, bool], Row] = {}
    for row in rows:
        cases.setdefault((row.number, bool(row.status)), row)
    rows = list(cases.values())
    serial = [snapshot(row) for row in rows]
    # The C library has no state; each call makes its own detail struct.
    # ctypes.CDLL releases the interpreter lock during each native call.
    with ThreadPoolExecutor(max_workers=8) as executor:
        for index, actual in enumerate(executor.map(snapshot, rows * 4, timeout=TIME_LIMIT)):
            row = rows[index % len(rows)]
            require(
                actual == serial[index % len(rows)],
                f"thread mismatch: {row.kind} {FUNCTION_NAMES[row.number]} case {row.case}",
            )
    require(
        monotonic() - started < TIME_LIMIT,
        "serial and concurrent replay must finish within 20 s",
    )
