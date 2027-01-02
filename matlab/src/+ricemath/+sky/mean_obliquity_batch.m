function varargout = mean_obliquity_batch(jd_tt)
    % MEAN_OBLIQUITY_BATCH Mean obliquity in radians for an array of TT Julian days.
    % Copyright (c) 2026 Kevin J. Rice
    % One call of the C batch function. An element with an invalid input is NaN.
    % [out, err] = ricemath.sky.mean_obliquity_batch(...): err is the error of the first invalid
    % element (its index field counts from 0 as in the C library), or empty.
    % With one output an invalid element raises an error.
    % Example: out = ricemath.sky.mean_obliquity_batch([2451545 2460389.5]);
    [varargout{1:max(nargout, 1)}] = ricemath_sky_batch('mean_obliquity', jd_tt);
end
