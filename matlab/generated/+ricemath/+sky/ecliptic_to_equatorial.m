function out = ecliptic_to_equatorial(longitude, latitude, obliquity)
% ECLIPTIC_TO_EQUATORIAL Call the C library's ecliptic_to_equatorial function.
% Usage: out = ricemath.sky.ecliptic_to_equatorial(longitude, latitude, obliquity)
% Inputs: longitude, latitude, obliquity.
% Units: radians; jd*: Julian days TT/UT1; delta_t: seconds; height_m: metres.
% Distances: Moon/observer km, Sun au; pressure hPa; temperature degrees C.
% Calendar: year/month integers, day fractional; kind: twilight code 0..2.
% Output: right_ascension, declination, C field names and units.
% Errors: ricemath:sky:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_sky_call('ecliptic_to_equatorial', longitude, latitude, obliquity);
end
