function varargout = tt_from_ut1_batch(jd_ut1, delta_t)
    % TT_FROM_UT1_BATCH TT Julian days from UT1 Julian days and delta_t in seconds.
    % Copyright (c) 2026 Kevin J. Rice
    % One call of the C batch function. An element with an invalid input is NaN.
    % [out, err] = ricemath.sky.tt_from_ut1_batch(...): err is the error of the first invalid
    % element (its index field counts from 0 as in the C library), or empty.
    % With one output an invalid element raises an error.
    % Example: out = ricemath.sky.tt_from_ut1_batch([2451545 2460389.5], [64 69]);
    [varargout{1:max(nargout, 1)}] = ricemath_sky_batch('tt_from_ut1', jd_ut1, delta_t);
end
