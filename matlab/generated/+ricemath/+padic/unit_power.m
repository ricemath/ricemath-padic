function result = unit_power(x, a)
    % UNIT_POWER Call the C library unit_power function.
    % Usage: result = ricemath.padic.unit_power(x, a).
    % Inputs: real arrays broadcast; structs retain C field names.
    % p: prime; val: powers of p; prec: base-p digits; others: integers.
    % Outputs: exact integer or struct with the C output field names.
    % Errors: ricemath:padic:<kind>, with C field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_padic_call("unit_power", x, a);
end
