function result = rational_valuation(p, num, den)
    % RATIONAL_VALUATION Call the C library rational_valuation function.
    % Usage: result = ricemath.padic.rational_valuation(p, num, den).
    % Inputs: real arrays broadcast; structs retain C field names.
    % p: prime; val: powers of p; prec: base-p digits; others: integers.
    % Outputs: exact integer or struct with the C output field names.
    % Errors: ricemath:padic:<kind>, with C field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_padic_call("rational_valuation", p, num, den);
end
