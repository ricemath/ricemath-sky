function out = next_moon_quarter(jd_tt)
% NEXT_MOON_QUARTER Call the C library's next_moon_quarter function.
% Usage: out = ricemath.sky.next_moon_quarter(jd_tt)
% Inputs: jd_tt.
% Units: radians; jd*: Julian days TT/UT1; delta_t: seconds; height_m: metres.
% Distances: Moon/observer km, Sun au; pressure hPa; temperature degrees C.
% Calendar: year/month integers, day fractional; kind: twilight code 0..2.
% Output: quarter, jd_tt, C field names and units.
% Errors: ricemath:sky:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_sky_call('next_moon_quarter', jd_tt);
end
