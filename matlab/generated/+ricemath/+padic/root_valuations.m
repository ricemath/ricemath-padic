function [result, varargout] = root_valuations(p, coeffs)
    % ROOT_VALUATIONS Call the C library root_valuations function.
    % Usage: result = ricemath.padic.root_valuations(p, coeffs).
    % Inputs: real row/column slices, scalars; abs(integer) < 2^53.
    % Slice lengths are inferred; buffer outputs are column vectors.
    % Structs: p/unit or lo/hi uint64; val/prec double; fields use C names.
    % p: prime; val: powers of p; prec: base-p digits; others: integers.
    % Outputs: exact integer or struct with the C output field names.
    % Errors: ricemath:padic:<kind>, with C field and reason.
    % Copyright (c) 2026 Kevin J. Rice
    [result, varargout{1:nargout-1}] = ricemath_padic_call("@root_valuations", p, coeffs);
end
