function varargout = ricemath_sky_measured(name, args)
    % RICEMATH_SKY_MEASURED Run a function whose arguments include scalar measurement structs.
    % Each struct has the fields value and std_dev; a plain number is exact. The result has
    % value, std_dev and gradient (one slope per input, in argument order).
    % Units: radians, degrees, days or seconds, as for the plain call. A bad std_dev is an error.
    % Example: out = ricemath_sky_measured('delta_t', {struct('value', 2000, 'std_dev', 1)});
    % Copyright (c) 2026 Kevin J. Rice
    count = numel(args);
    values = zeros(1, count);
    deviations = zeros(1, count);
    for index = 1:count
        [values(index), deviations(index)] = split_argument(name, index, args{index});
    end
    [out, err] = ricemath_sky_mex('measured', name, values, deviations);
    if nargout < 2 && ~isempty(err)
        error(['ricemath:sky:' err.kind_name], '%s', err.message);
    end
    varargout = {out, err};
end

function [value, deviation] = split_argument(name, index, arg)
    % SPLIT_ARGUMENT Return the nominal value and std_dev of one argument.
    % Units: those of the plain call (radians, days, years). A non-finite std_dev is an error.
    % Example: [v, s] = split_argument('delta_t', 1, struct('value', 2000, 'std_dev', 1));
    deviation = 0;
    if isstruct(arg)
        if ~isscalar(arg)
            error('ricemath:sky:invalid_input', '%s: argument %d is a struct array', name, index);
        end
        if ~all(isfield(arg, {'value', 'std_dev'}))
            error('ricemath:sky:invalid_input', ...
                  '%s: argument %d needs the fields value and std_dev', name, index);
        end
        deviation = arg.std_dev;
        if ~is_real_scalar(deviation) || ~isfinite(deviation) || deviation < 0
            error('ricemath:sky:invalid_input', ...
                  'invalid input std_dev: argument %d needs a finite number of 0 or more', index);
        end
        arg = arg.value;
    end
    if ~is_real_scalar(arg)
        error('ricemath:sky:invalid_input', '%s: argument %d must be a real scalar', name, index);
    end
    value = double(arg);
    deviation = double(deviation);
end

function result = is_real_scalar(value)
    % IS_REAL_SCALAR True for a full real numeric scalar.
    % A value of any size other than one, or a complex value, is outside the range: false.
    % Units: none (radians, days or seconds are all plain doubles). Example: is_real_scalar(1.5).
    result = (isnumeric(value) || islogical(value)) && isreal(value) && isscalar(value) && ...
             ~issparse(value);
end
