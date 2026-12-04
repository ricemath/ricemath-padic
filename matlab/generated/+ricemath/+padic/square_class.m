function result = square_class(x)
    % SQUARE_CLASS Call the C library square_class function.
    % Usage: result = ricemath.padic.square_class(x).
    % Inputs: real arrays broadcast; structs retain C field names.
    % p: prime; val: powers of p; prec: base-p digits; others: integers.
    % Outputs: exact integer or struct with the C output field names.
    % Errors: ricemath:padic:<kind>, with C field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_padic_call("square_class", x);
end
