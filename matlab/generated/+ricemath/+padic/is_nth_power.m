function [result, varargout] = is_nth_power(x, n)
    % IS_NTH_POWER Call the C library is_nth_power function.
    % Usage: result = ricemath.padic.is_nth_power(x, n).
    % Inputs: real arrays broadcast; integers satisfy abs(x) < 2^53.
    % Structs: p/unit or lo/hi uint64; val/prec double; fields use C names.
    % p: prime; val: powers of p; prec: base-p digits; others: integers.
    % Outputs: exact integer or struct with the C output field names.
    % Errors: ricemath:padic:<kind>, with C field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    [result, varargout{1:nargout-1}] = ricemath_padic_call("is_nth_power", x, n);
end
