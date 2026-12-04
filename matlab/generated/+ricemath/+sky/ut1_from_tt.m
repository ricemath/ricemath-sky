function out = ut1_from_tt(jd_tt, delta_t)
% UT1_FROM_TT Call the C library's ut1_from_tt function.
% Usage: out = ricemath.sky.ut1_from_tt(jd_tt, delta_t)
% Inputs: jd_tt, delta_t.
% Units: radians; jd*: Julian days TT/UT1; delta_t: seconds; height_m: metres.
% Distances: Moon/observer km, Sun au; pressure hPa; temperature degrees C.
% Calendar: year/month integers, day fractional; kind: twilight code 0..2.
% Output: double, C field names and units.
% Errors: ricemath:sky:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_sky_call('ut1_from_tt', jd_tt, delta_t);
end
