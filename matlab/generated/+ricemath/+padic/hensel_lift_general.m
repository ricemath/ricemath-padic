function [result, varargout] = hensel_lift_general(p, coeffs, a0, k, prec)
    % HENSEL_LIFT_GENERAL Call the C library hensel_lift_general function.
    % Usage: result = ricemath.padic.hensel_lift_general(p, coeffs, a0, k, prec).
    % Inputs: real row/column slices, scalars; abs(integer) < 2^53.
    % Slice lengths are inferred; buffer outputs are column vectors.
    % Structs: p/unit or lo/hi uint64; val/prec double; fields use C names.
    % p: prime; val: powers of p; prec: base-p digits; others: integers.
    % Outputs: exact integer or struct with the C output field names.
    % Errors: ricemath:padic:<kind>, with C field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    [result, varargout{1:nargout-1}] = ricemath_padic_call("@hensel_lift_general", p, coeffs, a0, k, prec);
end
