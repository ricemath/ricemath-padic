function [result, varargout] = from_integer(p, n, prec)
    % FROM_INTEGER Call the C library from_integer function.
    % Usage: result = ricemath.padic.from_integer(p, n, prec).
    % Inputs: real arrays broadcast; integers satisfy abs(x) < 2^53.
    % Structs: p/unit or lo/hi uint64; val/prec double; fields use C names.
    % p: prime; val: powers of p; prec: base-p digits; others: integers.
    % Outputs: exact integer or struct with the C output field names.
    % Errors: ricemath:padic:<kind>, with C field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    [result, varargout{1:nargout-1}] = ricemath_padic_call("from_integer", p, n, prec);
end
