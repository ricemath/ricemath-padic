function result = nth_root_count(p, n)
    % NTH_ROOT_COUNT Call the C library nth_root_count function.
    % Usage: result = ricemath.padic.nth_root_count(p, n).
    % Inputs: real arrays broadcast; structs retain C field names.
    % p: prime; val: powers of p; prec: base-p digits; others: integers.
    % Outputs: exact integer or struct with the C output field names.
    % Errors: ricemath:padic:<kind>, with C field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_padic_call("nth_root_count", p, n);
end
