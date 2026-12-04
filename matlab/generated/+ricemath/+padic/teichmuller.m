function result = teichmuller(p, a, prec)
    % TEICHMULLER Call the C library teichmuller function.
    % Usage: result = ricemath.padic.teichmuller(p, a, prec).
    % Inputs: real arrays broadcast; structs retain C field names.
    % p: prime; val: powers of p; prec: base-p digits; others: integers.
    % Outputs: exact integer or struct with the C output field names.
    % Errors: ricemath:padic:<kind>, with C field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    result = ricemath_padic_call("teichmuller", p, a, prec);
end
