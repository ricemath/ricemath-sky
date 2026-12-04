function out = horizontal_to_equatorial(azimuth, altitude, latitude)
% HORIZONTAL_TO_EQUATORIAL Call the C library's horizontal_to_equatorial function.
% Usage: out = ricemath.sky.horizontal_to_equatorial(azimuth, altitude, latitude)
% Inputs: azimuth, altitude, latitude.
% Units: radians; jd*: Julian days TT/UT1; delta_t: seconds; height_m: metres.
% Distances: Moon/observer km, Sun au; pressure hPa; temperature degrees C.
% Calendar: year/month integers, day fractional; kind: twilight code 0..2.
% Output: hour_angle, declination, C field names and units.
% Errors: ricemath:sky:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_sky_call('horizontal_to_equatorial', azimuth, altitude, latitude);
end
