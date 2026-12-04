function test_shapes()
    % TEST_SHAPES Check slice bindings, column outputs and invalid lengths.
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
%! % Given malformed slice lengths, when called, then the identifier is preserved.
%! calls = {@() ricemath.padic.from_digits(5, 0, []), ...
%!          @() ricemath.padic.roots_mod_p(7, []), ...
%!          @() ricemath.padic.mahler_values([])};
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
