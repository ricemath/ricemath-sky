function out = tt_from_ut1(jd_ut1, delta_t)
% TT_FROM_UT1 Call the C library's tt_from_ut1 function.
% Usage: out = ricemath.sky.tt_from_ut1(jd_ut1, delta_t)
% Inputs: jd_ut1, delta_t.
% Units: radians; jd*: Julian days TT/UT1; delta_t: seconds; height_m: metres.
% Distances: Moon/observer km, Sun au; pressure hPa; temperature degrees C.
% Calendar: year/month integers, day fractional; kind: twilight code 0..2.
% Output: double, C field names and units.
% Errors: ricemath:sky:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_sky_call('tt_from_ut1', jd_ut1, delta_t);
end
