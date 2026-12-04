function [result, err] = ricemath_padic_call(name, varargin)
    % RICEMATH_PADIC_CALL Broadcast real arrays and call the MEX gateway.
    % Struct fields retain the C integer representation and field names.
    % Copyright (c) 2026 Kevin J. Rice
    vector_call = strncmp(name, '@', 1);
    if vector_call
        name = name(2:end);
    end
    shape = 0;
    for index = 1:numel(varargin)
        value = varargin{index};
        varargin{index} = numeric_input(value);
        if ~vector_call && ~isscalar(value)
            shape = bsxfun(@plus, shape, zeros(size(value)));
        end
    end
    if ~vector_call && ~isscalar(shape)
        for index = 1:numel(varargin)
            dimensions = size(varargin{index});
            dimensions(end + 1:ndims(shape)) = 1;
            varargin{index} = repmat(varargin{index}, size(shape) ./ max(dimensions, 1));
        end
    end
    [result, err] = ricemath_padic_mex(name, varargin{:});
    if ~isempty(err)
        err.message = error_message(err);
        if nargout < 2
            error(['ricemath:padic:', err.kind_name], '%s', err.message);
        end
        return
    end
    if ~vector_call && iscell(result) && ~strcmp(name, 'functions')
        result = shape_result(result, size(shape), name);
    end
end

function message = error_message(err)
    % Match the Rust Display words, retaining the C field and reason verbatim.
    message = [strrep(err.kind_name, '_', ' '), ': ', err.reason];
    if strcmp(err.kind_name, 'invalid_input')
        message = ['invalid input ', err.field, ': ', err.reason];
    end
end

function value = numeric_input(value)
    % Keep integer arrays exact; ordinary real numeric arrays use doubles.
    if ~isstruct(value)
        if ~isnumeric(value) || ~isreal(value) || issparse(value)
            error('ricemath:padic:invalid_input', 'Expected real full numeric inputs');
        end
        if ~isa(value, 'uint64') && ~isa(value, 'int64')
            value = double(value);
        end
    end
end

function result = shape_result(result, shape, name)
    % Keep each status name as one string rather than broadcasting its letters.
    if strcmp(name, 'error_kind_name')
        result = reshape(result, shape);
        if isscalar(result)
            result = result{1};
        end
    else
        result = reshape([result{:}], shape);
    end
end
