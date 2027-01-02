function varargout = ricemath_sky_batch(name, varargin)
    % RICEMATH_SKY_BATCH Call the C batch function once for real numeric arrays.
    % Copyright (c) 2026 Kevin J. Rice
    % The arrays must have one size. Result [out, err]: out has that size, an invalid
    % element is NaN, and err is the error of the first invalid element (empty if none).
    % Units are those of the scalar function (degrees, Julian days, or seconds).
    % Example: [out, err] = ricemath_sky_batch('julian_day', [2000 2001], [1 1], [1 1]);
    for index = 1:numel(varargin)
        value = varargin{index};
        if ~(isnumeric(value) || islogical(value)) || ~isreal(value) || issparse(value)
            error('ricemath:sky:invalid_input', 'Inputs must be full real numeric arrays');
        end
        varargin{index} = double(value);
        if ~isequal(size(varargin{index}), size(varargin{1}))
            error('ricemath:sky:invalid_input', 'Batch inputs must have one size');
        end
    end
    [varargout{1:max(nargout, 1)}] = ricemath_sky_mex('batch', name, varargin{:});
end
