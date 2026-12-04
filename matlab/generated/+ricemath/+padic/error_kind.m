function result = error_kind(code)
    % ERROR_KIND Call the C library error_kind function.
    % Usage: result = ricemath.padic.error_kind(code).
    % Inputs: real arrays broadcast; structs retain C field names.
    % p: prime; val: powers of p; prec: base-p digits; others: integers.
    % Outputs: exact integer or struct with the C output field names.
    % Errors: ricemath:padic:<kind>, with C field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_padic_call("error_kind", code);
end
