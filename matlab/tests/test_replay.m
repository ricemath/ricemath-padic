function test_replay()
    % TEST_REPLAY Replay the native Rust wire results through every public wrapper.
    % Copyright (c) 2026 Kevin J. Rice
    path = getenv('RICEMATH_PADIC_RESULTS');
    assert(~isempty(path), 'RICEMATH_PADIC_RESULTS must name the native results file');
    started = tic;
    rows = strsplit(strtrim(fileread(path)), '\n');
    decoded = prepare_slots(rows);
    names = {'add', 'sub', 'mul', 'div', 'neg', 'inverse', 'log', 'exp', ...
             'morita_gamma', 'sqrt', 'pow', 'is_square', 'teichmuller', ...
             'from_integer', 'from_rational', 'new', 'zero', 'valuation', ...
             'rational_valuation', 'factorial_valuation', 'binomial_valuation', ...
             'padic_abs', 'digits', 'from_digits', 'to_rational', 'roots_mod_p', ...
             'hensel_lift', 'simple_roots', 'mahler_coefficients', 'mahler_values', ...
             'hensel_lift_general', 'newton_polygon', 'root_valuations', 'roots_in_zp', ...
             'factorial_unit', 'factorial_padic', 'binomial_padic', 'principal_unit', ...
             'unit_power', 'principal_root', 'nth_root_count', 'is_nth_power', ...
             'nth_root', 'hilbert_symbol', 'square_class', 'form_discriminant', ...
             'hasse_invariant', 'is_isotropic'};
    seen = false(size(names));
    count = 0;
    expected = -1;
    differences = {};
    for line = 1:numel(rows)
        if strncmp(rows{line}, 'END ', 4)
            expected = str2double(rows{line}(5:end));
        elseif strncmp(rows{line}, sprintf('R\t'), 2)
            fields = strsplit(rows{line}, '\t');
            number = str2double(fields{3}) + 1;
            name = names{number};
            seen(number) = true;
            count = count + 1;
            if mod(count, 1000) == 0
                fprintf('MATLAB replay: %d rows in %.3g seconds\n', count, toc(started));
            end
            try
                check_row(name, number, fields, decoded{line, 1}, decoded{line, 2});
            catch failure
                differences{end + 1} = sprintf('line %d %s: %s', line, name, failure.message);
            end
        end
    end
    fprintf('MATLAB replay: %d rows, %d functions, %d differences, %.3g seconds\n', ...
            count, sum(seen), numel(differences), toc(started));
    fprintf('%s\n', differences{1:min(10, numel(differences))});
    assert(isempty(differences), 'MATLAB fixture replay differs');
    assert(count == expected, 'MATLAB replay count differs from END');
    % Constructors are reserved on the wire; status queries have no fixture rows.
    seen([16, 17]) = true;
    assert(all(seen), 'A bound function has no fixture line');
    extras = {'new', 'zero', 'error_kind', 'error_kind_name', 'version'};
    assert(isempty(setxor(ricemath_padic_mex('functions'), [names, extras])));
    assert(ricemath.padic.new(5, 0, 1, 3), ricemath.padic.from_integer(5, 1, 3));
    zero = ricemath.padic.zero(5, 3);
    assert(zero.unit, uint64(0));
    assert(ricemath.padic.error_kind(257), 1);
    assert(ricemath.padic.error_kind_name(257), 'invalid_input');
    assert(~isempty(ricemath.padic.version()));
end

function check_row(name, number, fields, input, expected)
    % Compare integer bit patterns directly, including all NaN payloads.
    args = decode_args(number, input);
    wrapper = str2func(['ricemath.padic.', name]);
    [result, err] = wrapper(args{:});
    status = 0;
    field = '-';
    if ~isempty(err)
        status = err.status;
        if ~isempty(err.field)
            field = err.field;
        end
    end
    assert(status == str2double(fields{7}), 'status differs');
    assert(strcmp(field, fields{8}), 'detail field differs');
    assert(isequal(pack_bits(result), expected), 'result bits differ');
end

function decoded = prepare_slots(rows)
    % Decode all wire integers together, then slice them by their source row.
    texts = cell(numel(rows), 2);
    counts = zeros(numel(rows), 2);
    for line = 1:numel(rows)
        if strncmp(rows{line}, sprintf('R\t'), 2)
            fields = strsplit(rows{line}, '\t');
            for column = 1:2
                text = fields{column + 4};
                if ~strcmp(text, '-')
                    texts{line, column} = text;
                    counts(line, column) = (numel(text) + 1) / 17;
                end
            end
        end
    end
    bits = slots(strjoin(texts(~cellfun(@isempty, texts)), ','));
    decoded = cell(size(texts));
    offset = 0;
    for index = 1:numel(texts)
        decoded{index} = bits(offset + (1:counts(index)));
        offset = offset + counts(index);
    end
end

function bits = slots(text)
    % A dash denotes no slots; split hex halves avoid double rounding of u64.
    bits = zeros(1, 0, 'uint64');
    if ~strcmp(text, '-')
        hex = char(strsplit(text, ','));
        digits = uint64(hex) - uint64('0');
        letters = hex >= 'a';
        digits(letters) = digits(letters) - uint64(39);
        bits = zeros(size(hex, 1), 1, 'uint64');
        for column = 1:16
            bits = bitor(bitshift(bits, 4), digits(:, column));
        end
        bits = bits.';
    end
end

function args = decode_args(number, bits)
    % Wire layouts use v for a value, j for i128 and capital letters for slices.
    layouts = {'vv', 'vv', 'vv', 'vv', 'v', 'v', 'v', 'v', 'v', 'v', ...
               'vi', 'v', 'uus', 'ujs', 'ujjs', '', '', 'uj', 'ujj', ...
               'uu', 'uuu', 'ujj', 'v', 'usU', 'v', 'uI', 'uusI', 'usI', ...
               'V', 'V', 'uussI', 'uI', 'uI', 'usI', 'uus', 'uus', ...
               'uuus', 'v', 'vv', 'vu', 'uu', 'vu', 'vu', 'vv', 'v', 'V', 'V', 'V'};
    args = {};
    for kind = layouts{number}
        width = 1;
        switch kind
            case {'v', 'V'}
                width = 4;
                if kind == 'V'
                    width = numel(bits);
                end
                b = reshape(bits(1:width), 4, []);
                value = struct('p', num2cell(b(1, :)), 'unit', num2cell(b(2, :)), ...
                               'val', num2cell(typecast(b(3, :), 'double')), ...
                               'prec', num2cell(typecast(b(4, :), 'double')));
            case 'j'
                width = 2;
                value = struct('lo', bits(1), 'hi', bits(2));
            case {'i', 'I'}
                if kind == 'I'
                    width = numel(bits);
                end
                value = typecast(bits(1:width), 'int64');
            case 's'
                value = typecast(bits(1), 'double');
            otherwise
                if kind == 'U'
                    width = numel(bits);
                end
                value = bits(1:width);
        end
        args{end + 1} = value;
        bits = bits(width + 1:end);
    end
    % The C API places polynomial coefficients before the root and precision.
    orders = {[1, 4, 2, 3], [1, 3, 2], [1, 5, 2, 3, 4], [1, 3, 2]};
    position = find([27, 28, 31, 34] == number);
    if ~isempty(position)
        args = args(orders{position});
    end
    assert(isempty(bits), 'Unconsumed wire arguments');
end

function bits = pack_bits(value)
    % C struct field order is also the wire order, recursively for fractions.
    bits = zeros(1, 0, 'uint64');
    if isstruct(value)
        names = fieldnames(value);
        for element = 1:numel(value)
            for index = 1:numel(names)
                bits = [bits, pack_bits(value(element).(names{index}))];
            end
        end
    elseif ~isempty(value)
        bits = reshape(typecast(value(:), 'uint64'), 1, []);
    end
end

%!test
%! % Given the native results, when replayed, then status, bits and fields match.
%! test_replay();

%!test
%! % Given an unset path, when replayed, then the error names the variable.
%! previous = getenv('RICEMATH_PADIC_RESULTS');
%! restore = onCleanup(@() setenv('RICEMATH_PADIC_RESULTS', previous));
%! setenv('RICEMATH_PADIC_RESULTS', '');
%! fail('test_replay()', 'RICEMATH_PADIC_RESULTS');
