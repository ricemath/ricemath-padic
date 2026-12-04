function [result, varargout] = principal_root(x, n)
    % PRINCIPAL_ROOT Call the C library principal_root function.
    % Usage: result = ricemath.padic.principal_root(x, n).
    % Inputs: real arrays broadcast; integers satisfy abs(x) < 2^53.
    % Structs: p/unit or lo/hi uint64; val/prec double; fields use C names.
    % p: prime; val: powers of p; prec: base-p digits; others: integers.
    % Outputs: exact integer or struct with the C output field names.
    % Errors: ricemath:padic:<kind>, with C field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    [result, varargout{1:nargout-1}] = ricemath_padic_call("principal_root", x, n);
end
