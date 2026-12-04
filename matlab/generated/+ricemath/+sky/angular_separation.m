function out = angular_separation(ra1, dec1, ra2, dec2)
% ANGULAR_SEPARATION Call the C library's angular_separation function.
% Usage: out = ricemath.sky.angular_separation(ra1, dec1, ra2, dec2)
% Inputs: ra1, dec1, ra2, dec2.
% Units: radians; jd*: Julian days TT/UT1; delta_t: seconds; height_m: metres.
% Distances: Moon/observer km, Sun au; pressure hPa; temperature degrees C.
% Calendar: year/month integers, day fractional; kind: twilight code 0..2.
% Output: double, C field names and units.
% Errors: ricemath:sky:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_sky_call('angular_separation', ra1, dec1, ra2, dec2);
end
