function [result, varargout] = error_kind_name(code)
    % ERROR_KIND_NAME Call the C library error_kind_name function.
    % Usage: result = ricemath.padic.error_kind_name(code).
    % Inputs: real arrays broadcast; integers satisfy abs(x) < 2^53.
    % Structs: p/unit or lo/hi uint64; val/prec double; fields use C names.
    % p: prime; val: powers of p; prec: base-p digits; others: integers.
    % Outputs: exact integer or struct with the C output field names.
    % Errors: ricemath:padic:<kind>, with C field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    [result, varargout{1:nargout-1}] = ricemath_padic_call("error_kind_name", code);
end
