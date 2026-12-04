function result = ricemath_padic_call(name, varargin)
    % RICEMATH_PADIC_CALL Broadcast real arrays and call the MEX gateway.
    % Struct fields retain the C integer representation and field names.
    % Copyright (c) 2026 Kevin J. Rice
    shape = 0;
    for index = 1:numel(varargin)
        value = varargin{index};
        if ~isstruct(value)
            if ~isnumeric(value) || ~isreal(value) || issparse(value)
                error('ricemath:padic:invalid_input', 'Expected real full numeric inputs');
            end
            varargin{index} = double(value);
        end
        shape = bsxfun(@plus, shape, zeros(size(value)));
    end
    for index = 1:numel(varargin)
        dimensions = size(varargin{index});
        dimensions(end + 1:ndims(shape)) = 1;
        varargin{index} = repmat(varargin{index}, size(shape) ./ max(dimensions, 1));
    end
    result = ricemath_padic_mex(name, varargin{:});
    if iscell(result) && ~strcmp(name, 'functions')
        result = reshape([result{:}], size(shape));
    end
end
