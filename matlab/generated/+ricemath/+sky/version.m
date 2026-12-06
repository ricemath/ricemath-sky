function [out, err] = version()
% VERSION Return the C library version string.
% Usage: out = ricemath.sky.version(); no inputs, string output, no C errors.
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_sky_mex('version');
err = [];
end
