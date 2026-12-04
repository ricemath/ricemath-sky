function out = geocentric_observer(latitude, height_m)
% GEOCENTRIC_OBSERVER Call the C library's geocentric_observer function.
% Usage: out = ricemath.sky.geocentric_observer(latitude, height_m)
% Inputs: latitude, height_m.
% Units: radians; jd*: Julian days TT/UT1; delta_t: seconds; height_m: metres.
% Distances: Moon/observer km, Sun au; pressure hPa; temperature degrees C.
% Calendar: year/month integers, day fractional; kind: twilight code 0..2.
% Output: rho_sin, rho_cos, C field names and units.
% Errors: ricemath:sky:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_sky_call('geocentric_observer', latitude, height_m);
end
