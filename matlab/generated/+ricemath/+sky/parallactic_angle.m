function out = parallactic_angle(hour_angle, declination, latitude)
% PARALLACTIC_ANGLE Call the C library's parallactic_angle function.
% Usage: out = ricemath.sky.parallactic_angle(hour_angle, declination, latitude)
% Inputs: hour_angle, declination, latitude.
% Units: radians; jd*: Julian days TT/UT1; delta_t: seconds; height_m: metres.
% Distances: Moon/observer km, Sun au; pressure hPa; temperature degrees C.
% Calendar: year/month integers, day fractional; kind: twilight code 0..2.
% Output: double, C field names and units.
% Errors: ricemath:sky:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_sky_call('parallactic_angle', hour_angle, declination, latitude);
end
