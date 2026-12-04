function result = hilbert_symbol(a, b)
    % HILBERT_SYMBOL Call the C library hilbert_symbol function.
    % Usage: result = ricemath.padic.hilbert_symbol(a, b).
    % Inputs: real arrays broadcast; structs retain C field names.
    % p: prime; val: powers of p; prec: base-p digits; others: integers.
    % Outputs: exact integer or struct with the C output field names.
    % Errors: ricemath:padic:<kind>, with C field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_padic_call("hilbert_symbol", a, b);
end
