function varargout = ricemath_sky_call(name, varargin)
    % RICEMATH_SKY_CALL Convert real numeric inputs to double and broadcast shapes.
    % Copyright (c) 2026 Kevin J. Rice
    shape = 0;
    tables = [];
    for index = 1:numel(varargin)
        value = varargin{index};
        if iscell(value)
            % A one-cell argument is a row table: checked, never broadcast.
            table = check_table(value{1});
            varargin{index} = double(table);
            tables(end + 1) = index;
            continue
        end
        if isa(value, 'function_handle')
            continue
        end
        if isstruct(value)
            % A record is read only after the numeric check meets a non-number.
            [varargout{1:max(nargout, 1)}] = ricemath_sky_measured(name, varargin);
            return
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
        if ~isa(varargin{index}, 'function_handle') && ~any(index == tables)
            varargin{index} = bsxfun(@times, varargin{index}, ones(size(shape)));
        end
    end
    [out, err] = ricemath_sky_mex(name, varargin{:});
    if nargout < 2 && ~isempty(err)
        error(['ricemath:sky:' err.kind_name], '%s', err.message);
    end
    varargout = {out, err};
end

function table = check_table(table)
    % CHECK_TABLE Accept a full real N x 4 numeric table (radians), or an empty one.
    % Example: table = check_table(zeros(0, 4)); an invalid table is an error.
    if ~isnumeric(table) || ~isreal(table) || issparse(table) || ndims(table) ~= 2 || ...
            (~isempty(table) && columns(table) ~= 4)
        error('ricemath:sky:invalid_input', 'boundaries: expected an N x 4 real table');
    end
end
