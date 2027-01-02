function varargout = illuminated_fraction_batch(phase_angle)
    % ILLUMINATED_FRACTION_BATCH Illuminated fraction for an array of phase angles in radians.
    % Copyright (c) 2026 Kevin J. Rice
    % One call of the C batch function. An element with an invalid input is NaN.
    % [out, err] = ricemath.sky.illuminated_fraction_batch(...): err is the error of the first invalid
    % element (its index field counts from 0 as in the C library), or empty.
    % With one output an invalid element raises an error.
    % Example: out = ricemath.sky.illuminated_fraction_batch([0 1.5]);
    [varargout{1:max(nargout, 1)}] = ricemath_sky_batch('illuminated_fraction', phase_angle);
end
