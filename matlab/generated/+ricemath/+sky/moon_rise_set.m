function out = moon_rise_set(jd_ut1_start, delta_t, latitude, longitude)
% MOON_RISE_SET Call the C library's moon_rise_set function.
% Usage: out = ricemath.sky.moon_rise_set(jd_ut1_start, delta_t, latitude, longitude)
% Inputs: jd_ut1_start, delta_t, latitude, longitude.
% Units: radians; jd*: Julian days TT/UT1; delta_t: seconds; height_m: metres.
% Distances: Moon/observer km, Sun au; pressure hPa; temperature degrees C.
% Calendar: year/month integers, day fractional; kind: twilight code 0..2.
% Output: rise, transit, set, has_rise, has_transit, has_set, C field names and units.
% Errors: ricemath:sky:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_sky_call('moon_rise_set', jd_ut1_start, delta_t, latitude, longitude);
end
