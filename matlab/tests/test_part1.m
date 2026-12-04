function test_part1()
    % TEST_PART1 Check scalar bindings, broadcasting, errors and generated coverage.
    % Copyright (c) 2026 Kevin J. Rice
end

%!test
%! % Given three modules, when called, then bits equal one native Rust replay run.
%! % Expected bits come from fixture_results, produced once by the gate Rust run.
%! names = {"neg", "sqrt", "log"};
%! source = fileread(getenv("RICEMATH_PADIC_RESULTS"));
%! rows = strsplit(strtrim(source), "\n");
%! functions = {"add", "sub", "mul", "div", "neg", "inverse", "log", "exp", ...
%!              "morita_gamma", "sqrt"};
%! for index = 1:numel(names)
%!     number = find(strcmp(functions, names{index})) - 1;
%!     for row = rows
%!         fields = strsplit(row{1}, "\t");
%!         if numel(fields) < 8 || str2double(fields{3}) ~= number || ...
%!                 str2double(fields{7}) ~= 0
%!             continue;
%!         end
%!         decode = @(text) bitor(bitshift(uint64(hex2dec(text(1:8))), 32), ...
%!                                uint64(hex2dec(text(9:16))));
%!         args = strsplit(fields{5}, ",");
%!         want = strsplit(fields{6}, ",");
%!         x = struct("p", decode(args{1}), "unit", decode(args{2}), ...
%!                    "val", typecast(decode(args{3}), "double"), ...
%!                    "prec", typecast(decode(args{4}), "double"));
%!         actual = ricemath_padic_call(names{index}, x);
%!         assert(actual.p, decode(want{1}));
%!         assert(actual.unit, decode(want{2}));
%!         assert(typecast(actual.val, "uint64"), decode(want{3}));
%!         assert(typecast(actual.prec, "uint64"), decode(want{4}));
%!         break;
%!     end
%!     assert(exist("actual", "var") == 1);
%!     clear actual;
%! end

%!test
%! % Given singleton dimensions, when broadcast, then the input shape is kept.
%! x = ricemath.padic.from_integer(5, [1, 2, 3], 4);
%! y = ricemath.padic.add(x, ricemath.padic.from_integer(5, [1; 2], 4));
%! assert(size(y), [2, 3]);
%! assert([y(1, :).unit], uint64([2, 3, 4]));
%! assert(size(ricemath.padic.valuation(5, zeros(0, 3))), [0, 3]);

%!test
%! % Given an invalid prime, when called, then its error identifier is preserved.
%! caught = false;
%! try
%!     ricemath.padic.from_integer(4, 1, 3);
%! catch failure
%!     caught = true;
%!     assert(failure.identifier, "ricemath:padic:invalid_input");
%! end
%! assert(caught);

%!test
%! % Given the build, when queried, then version and wrapper coverage match.
%! config = fileread("Cargo.toml");
%! version = regexp(config, 'version = "([^"]+)"', "tokens", "once");
%! assert(ricemath.padic.version(), version{1});
%! [status, text] = system("python3 -I tools/matlab/gen_mex.py --list");
%! assert(status, 0);
%! names = strsplit(strtrim(text));
%! assert(sort(ricemath_padic_mex("functions")), sort(names));
%! for name = names
%!     assert(exist(fullfile("matlab/generated/+ricemath/+padic", [name{1}, ".m"]), "file"), 2);
%! end

%!test
%! % Given malformed inputs, when called, then conversion fails before the C call.
%! for value = {NaN, Inf, 1.5, 2^53, 1i, sparse(1)}
%!     caught = false;
%!     try
%!         ricemath.padic.from_integer(5, value{1}, 4);
%!     catch failure
%!         caught = true;
%!         assert(failure.identifier, "ricemath:padic:invalid_input");
%!     end
%!     assert(caught);
%! end
