function [result, varargout] = simple_roots(p, coeffs, prec)
    % SIMPLE_ROOTS Call the C library simple_roots function.
    % Usage: result = ricemath.padic.simple_roots(p, coeffs, prec).
    % Inputs: real row/column slices, scalars; abs(integer) < 2^53.
    % Slice lengths are inferred; buffer outputs are column vectors.
    % Structs: p/unit or lo/hi uint64; val/prec double; fields use C names.
    % p: prime; val: powers of p; prec: base-p digits; others: integers.
    % Outputs: exact integer or struct with the C output field names.
    % Errors: ricemath:padic:<kind>, with C field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    [result, varargout{1:nargout-1}] = ricemath_padic_call("@simple_roots", p, coeffs, prec);
end
