function result = new(p, val, unit, prec)
    % NEW Call the C library new function.
    % Usage: result = ricemath.padic.new(p, val, unit, prec).
    % Inputs: real arrays broadcast; structs retain C field names.
    % p: prime; val: powers of p; prec: base-p digits; others: integers.
    % Outputs: exact integer or struct with the C output field names.
    % Errors: ricemath:padic:<kind>, with C field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_padic_call("new", p, val, unit, prec);
end
