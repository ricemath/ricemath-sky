function varargout = ricemath_sky_call(name, varargin)
    % RICEMATH_SKY_CALL Convert real numeric inputs to double and broadcast shapes.
    % Copyright (c) 2026 Kevin J. Rice
    shape = 0;
    for index = 1:numel(varargin)
        value = varargin{index};
        if isa(value, 'function_handle')
            continue
        end
        if ~(isnumeric(value) || islogical(value)) || ~isreal(value) || issparse(value)
            error('ricemath:sky:invalid_input', 'Inputs must be full real numeric arrays');
        end
        varargin{index} = double(value);
        try
            shape = bsxfun(@plus, shape, zeros(size(value)));
        catch
            error('ricemath:sky:invalid_input', 'Input shapes do not broadcast');
        end
    end
    for index = 1:numel(varargin)
        if ~isa(varargin{index}, 'function_handle')
            varargin{index} = bsxfun(@times, varargin{index}, ones(size(shape)));
        end
    end
    [out, err] = ricemath_sky_mex(name, varargin{:});
    if nargout < 2 && ~isempty(err)
        error(['ricemath:sky:' err.kind_name], '%s', err.message);
    end
    varargout = {out, err};
end
