function varargout = ut1_from_tt_batch(jd_tt, delta_t)
    % UT1_FROM_TT_BATCH UT1 Julian days from TT Julian days and delta_t in seconds.
    % Copyright (c) 2026 Kevin J. Rice
    % One call of the C batch function. An element with an invalid input is NaN.
    % [out, err] = ricemath.sky.ut1_from_tt_batch(...): err is the error of the first
    % invalid element (its index field counts from 0 as in the C library), or empty.
    % With one output an invalid element raises an error.
    % Example: out = ricemath.sky.ut1_from_tt_batch([2451545 2460389.5], [64 69]);
    [varargout{1:max(nargout, 1)}] = ricemath_sky_batch('ut1_from_tt', jd_tt, delta_t);
end
