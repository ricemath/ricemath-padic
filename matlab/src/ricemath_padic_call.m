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
        if ~isstruct(value)
            if ~isnumeric(value) || ~isreal(value) || issparse(value)
                error('ricemath:padic:invalid_input', 'Expected real full numeric inputs');
            end
            if ~isinteger(value)
                varargin{index} = double(value);
            end
        end
        if ~vector_call
            shape = bsxfun(@plus, shape, zeros(size(value)));
        end
    end
    if vector_call
    else
        for index = 1:numel(varargin)
            dimensions = size(varargin{index});
            dimensions(end + 1:ndims(shape)) = 1;
            varargin{index} = repmat(varargin{index}, size(shape) ./ max(dimensions, 1));
        end
    end
    [result, err] = ricemath_padic_mex(name, varargin{:});
    if ~isempty(err)
        err.message = [strrep(err.kind_name, '_', ' '), ': ', err.reason];
        if strcmp(err.kind_name, 'invalid_input')
            err.message = ['invalid input ', err.field, ': ', err.reason];
        end
        if nargout < 2
            error(['ricemath:padic:', err.kind_name], '%s', err.message);
        end
        return
    end
    if ~vector_call && iscell(result) && ~strcmp(name, 'functions')
        result = reshape([result{:}], size(shape));
    end
end
