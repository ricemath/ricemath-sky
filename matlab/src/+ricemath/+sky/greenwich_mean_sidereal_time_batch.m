function varargout = greenwich_mean_sidereal_time_batch(jd_ut)
    % GREENWICH_MEAN_SIDEREAL_TIME_BATCH Greenwich mean sidereal time, radians, UT1 days.
    % Copyright (c) 2026 Kevin J. Rice
    % One call of the C batch function. An element with an invalid input is NaN.
    % [out, err] = ricemath.sky.greenwich_mean_sidereal_time_batch(...): err is the first
    % invalid element (its index field counts from 0 as in the C library), or empty.
    % With one output an invalid element raises an error.
    % Example: out = ricemath.sky.greenwich_mean_sidereal_time_batch([2451545 2460389.5]);
    [varargout{1:max(nargout, 1)}] = ricemath_sky_batch('greenwich_mean_sidereal_time', jd_ut);
end
