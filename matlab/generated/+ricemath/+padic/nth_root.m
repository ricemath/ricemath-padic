function result = nth_root(x, n)
    % NTH_ROOT Call the C library nth_root function.
    % Usage: result = ricemath.padic.nth_root(x, n).
    % Inputs: real arrays broadcast; structs retain C field names.
    % p: prime; val: powers of p; prec: base-p digits; others: integers.
    % Outputs: exact integer or struct with the C output field names.
    % Errors: ricemath:padic:<kind>, with C field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_padic_call("nth_root", x, n);
end
