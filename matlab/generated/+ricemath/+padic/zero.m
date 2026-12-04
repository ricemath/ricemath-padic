function result = zero(p, absolute_precision)
    % ZERO Call the C library zero function.
    % Usage: result = ricemath.padic.zero(p, absolute_precision).
    % Inputs: real arrays broadcast; structs retain C field names.
    % p: prime; val: powers of p; prec: base-p digits; others: integers.
    % Outputs: exact integer or struct with the C output field names.
    % Errors: ricemath:padic:<kind>, with C field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_padic_call("zero", p, absolute_precision);
end
