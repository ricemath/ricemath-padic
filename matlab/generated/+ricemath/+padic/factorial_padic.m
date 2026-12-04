function result = factorial_padic(p, n, prec)
    % FACTORIAL_PADIC Call the C library factorial_padic function.
    % Usage: result = ricemath.padic.factorial_padic(p, n, prec).
    % Inputs: real arrays broadcast; structs retain C field names.
    % p: prime; val: powers of p; prec: base-p digits; others: integers.
    % Outputs: exact integer or struct with the C output field names.
    % Errors: ricemath:padic:<kind>, with C field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_padic_call("factorial_padic", p, n, prec);
end
