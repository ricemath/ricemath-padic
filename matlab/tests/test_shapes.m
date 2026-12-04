function test_shapes()
    % TEST_SHAPES Check slice bindings, column outputs and invalid lengths.
    % Expected cases below were recorded from one direct Rust core run.
    % Padic fields (p, val, unit, prec) and integer outputs are compared exactly.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given a value, when expanded, then digits are an exact uint64 column.
%! x = ricemath.padic.from_integer(5, 7, 3);
%! assert(ricemath.padic.digits(x), uint64([2; 1; 0]));
%! assert(ricemath.padic.from_digits(5, 0, [2, 1, 0]), x);

%!test
%! % Given vector polynomials, when called, then outputs match native Rust bits.
%! assert(ricemath.padic.roots_mod_p(7, [-2, 0, 1]), uint64([3; 4]));
%! expected = ricemath.padic.new(7, 0, 10, 2);
%! assert(ricemath.padic.hensel_lift(7, [-2, 0, 1], 3, 2), expected);
%! assert(ricemath.padic.hensel_lift_general(7, [-2, 0, 1], 3, 1, 2), expected);
%! expected(2, 1) = ricemath.padic.new(7, 0, 39, 2);
%! assert(ricemath.padic.simple_roots(7, [-2; 0; 1], 2), expected);
%! assert(ricemath.padic.roots_in_zp(7, [-2, 0, 1], 2), expected);

%!test
%! % Given samples, when transformed, then both Mahler directions keep Rust bits.
%! values = ricemath.padic.from_integer(5, [0, 1, 4], 3);
%! coefficients = ricemath.padic.from_integer(5, [0; 1; 2], 3);
%! assert(ricemath.padic.mahler_coefficients(values), coefficients);
%! assert(ricemath.padic.mahler_values(coefficients), values.');

%!test
%! % Given a Newton polygon, when returned, then vertices and slopes keep C types.
%! vertices = struct("degree", {0; 2}, "valuation", {2; 0});
%! assert(ricemath.padic.newton_polygon(2, [4, 0, 1]), vertices);
%! slope = struct("numerator", int64(1), "denominator", uint64(1), "multiplicity", 2);
%! assert(ricemath.padic.root_valuations(2, [4; 0; 1]), slope);

%!test
%! % Given a diagonal form, when classified, then all three results equal Rust.
%! diag = ricemath.padic.from_integer(5, [1; -1], 3);
%! assert(ricemath.padic.form_discriminant(diag), struct("lo", uint64(1), "hi", uint64(0)));
%! assert(ricemath.padic.hasse_invariant(diag), 1);
%! assert(ricemath.padic.is_isotropic(diag), 1);

%!test
%! % Given zero values or rootless polynomials, when called, then columns are empty.
%! assert(ricemath.padic.digits(ricemath.padic.zero(5, 3)), zeros(0, 1, "uint64"));
%! assert(ricemath.padic.roots_mod_p(7, 1), zeros(0, 1, "uint64"));
%! for name = {"simple_roots", "roots_in_zp"}
%!     actual = ricemath_padic_call(["@", name{1}], 7, 1, 2);
%!     assert(size(actual), [0, 1]);
%!     assert(isstruct(actual));
%!     assert(sort(fieldnames(actual)), sort({"p"; "unit"; "val"; "prec"}));
%! end

%!test
%! % Given maximal supported slices, when round-tripped, then no bits are lost.
%! bits = ones(1, 62);
%! x = ricemath.padic.from_digits(2, 0, bits);
%! assert(x.unit, bitshift(uint64(1), 62) - uint64(1));
%! assert(ricemath.padic.digits(x), uint64(bits.'));
%! samples = repmat(ricemath.padic.from_integer(5, 1, 3), 1, 64);
%! coefficients = ricemath.padic.mahler_coefficients(samples);
%! assert(size(coefficients), [64, 1]);
%! assert(ricemath.padic.mahler_values(coefficients), samples.');

%!test
%! % Given malformed slice lengths, when called, then the identifier is preserved.
%! calls = {@() ricemath.padic.from_digits(5, 0, []), ...
%!          @() ricemath.padic.roots_mod_p(7, []), ...
%!          @() ricemath.padic.mahler_values([]), ...
%!          @() ricemath.padic.mahler_coefficients([]), ...
%!          @() ricemath.padic.hensel_lift(7, [], 3, 2), ...
%!          @() ricemath.padic.hensel_lift_general(7, [], 3, 1, 2), ...
%!          @() ricemath.padic.simple_roots(7, [], 2), ...
%!          @() ricemath.padic.roots_in_zp(7, [], 2), ...
%!          @() ricemath.padic.newton_polygon(7, []), ...
%!          @() ricemath.padic.root_valuations(7, []), ...
%!          @() ricemath.padic.form_discriminant([]), ...
%!          @() ricemath.padic.hasse_invariant([]), ...
%!          @() ricemath.padic.is_isotropic([]), ...
%!          @() ricemath.padic.digits(repmat(ricemath.padic.zero(5, 3), 1, 2)), ...
%!          @() ricemath.padic.from_digits(5, 0, ones(2)), ...
%!          @() ricemath.padic.from_digits([5, 7], 0, [1, 2]), ...
%!          @() ricemath.padic.roots_mod_p(7, ones(1, 34)), ...
%!          @() ricemath.padic.from_digits(2, 0, ones(1, 65)), ...
%!          @() ricemath.padic.from_digits(5, 0, [1, NaN])};
%! for call = calls
%!     caught = false;
%!     try
%!         call{1}();
%!     catch failure
%!         caught = true;
%!         assert(failure.identifier, "ricemath:padic:invalid_input");
%!     end
%!     assert(caught);
%! end
