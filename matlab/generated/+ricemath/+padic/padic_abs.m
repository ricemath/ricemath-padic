function result = padic_abs(p, num, den)
    % PADIC_ABS Call the C library padic_abs function.
    % Usage: result = ricemath.padic.padic_abs(p, num, den).
    % Inputs: real arrays broadcast; structs retain C field names.
    % p: prime; val: powers of p; prec: base-p digits; others: integers.
    % Outputs: exact integer or struct with the C output field names.
    % Errors: ricemath:padic:<kind>, with C field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_padic_call("padic_abs", p, num, den);
end
