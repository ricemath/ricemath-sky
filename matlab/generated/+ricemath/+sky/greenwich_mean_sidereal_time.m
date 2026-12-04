function out = greenwich_mean_sidereal_time(jd_ut1)
% GREENWICH_MEAN_SIDEREAL_TIME Call the C library's greenwich_mean_sidereal_time function.
% Usage: out = ricemath.sky.greenwich_mean_sidereal_time(jd_ut1)
% Inputs: jd_ut1.
% Units: radians; jd*: Julian days TT/UT1; delta_t: seconds; height_m: metres.
% Distances: Moon/observer km, Sun au; pressure hPa; temperature degrees C.
% Calendar: year/month integers, day fractional; kind: twilight code 0..2.
% Output: double, C field names and units.
% Errors: ricemath:sky:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_sky_call('greenwich_mean_sidereal_time', jd_ut1);
end
