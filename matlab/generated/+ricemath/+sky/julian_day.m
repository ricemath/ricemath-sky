function out = julian_day(year, month, day)
% JULIAN_DAY Call the C library's julian_day function.
% Usage: out = ricemath.sky.julian_day(year, month, day)
% Inputs: year, month, day.
% Units: radians; jd*: Julian days TT/UT1; delta_t: seconds; height_m: metres.
% Distances: Moon/observer km, Sun au; pressure hPa; temperature degrees C.
% Calendar: year/month integers, day fractional; kind: twilight code 0..2.
% Output: double, C field names and units.
% Errors: ricemath:sky:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_sky_call('julian_day', year, month, day);
end
