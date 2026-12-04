function result = is_nth_power(x, n)
    % IS_NTH_POWER Call the C library is_nth_power function.
    % Usage: result = ricemath.padic.is_nth_power(x, n).
    % Inputs: real arrays broadcast; structs retain C field names.
    % p: prime; val: powers of p; prec: base-p digits; others: integers.
    % Outputs: exact integer or struct with the C output field names.
    % Errors: ricemath:padic:<kind>, with C field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_padic_call("is_nth_power", x, n);
end
