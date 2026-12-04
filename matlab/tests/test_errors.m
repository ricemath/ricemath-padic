function test_errors()
    % TEST_ERRORS Check both public error forms against the C detail contract.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given each fixture error kind, when called in either form, then details agree.
%! calls = {@() ricemath.padic.from_integer(4, 1, 3), ...
%!          @() ricemath.padic.valuation(5, 0)};
%! kinds = {"invalid_input", "no_value"};
%! messages = {"invalid input p: must be a prime", ...
%!             "no value: the valuation of 0 is infinite"};
%! fields = {"p", ""};
%! for index = 1:numel(calls)
%!     [result, err] = calls{index}();
%!     assert(isempty(result));
%!     assert(err.kind_name, kinds{index});
%!     codes = [257, 2];
%!     assert(err.status, codes(index));
%!     assert(err.field, fields{index});
%!     assert(err.message, messages{index});
%!     assert(~isfield(err, "expected"));
%!     caught = false;
%!     try
%!         calls{index}();
%!     catch failure
%!         caught = true;
%!         assert(failure.identifier, ["ricemath:padic:", kinds{index}]);
%!         assert(failure.message, err.message);
%!     end
%!     assert(caught);
%! end

%!test
%! % Given success after failure, when two outputs are requested, then err is empty.
%! [result, err] = ricemath.padic.from_integer(5, 1, 3);
%! assert(result.unit, uint64(1));
%! assert(isempty(err));
%! [result, err] = ricemath.padic.from_integer(5, [1, 2], 3);
%! assert([result.unit], uint64([1, 2]));
%! assert(isempty(err));
%! [result, err] = ricemath.padic.from_integer([5, 4], 1, 3);
%! assert(isempty(result));
%! assert(err.field, "p");
