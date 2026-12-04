function result = error_kind_name(code)
    % ERROR_KIND_NAME Call the C library error_kind_name function.
    % Usage: result = ricemath.padic.error_kind_name(code).
    % Inputs: real arrays broadcast; structs retain C field names.
    % p: prime; val: powers of p; prec: base-p digits; others: integers.
    % Outputs: exact integer or struct with the C output field names.
    % Errors: ricemath:padic:<kind>, with C field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_padic_call("error_kind_name", code);
end
