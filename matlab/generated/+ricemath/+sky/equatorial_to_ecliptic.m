function out = equatorial_to_ecliptic(right_ascension, declination, obliquity)
% EQUATORIAL_TO_ECLIPTIC Call the C library's equatorial_to_ecliptic function.
% Usage: out = ricemath.sky.equatorial_to_ecliptic(right_ascension, declination, obliquity)
% Inputs: right_ascension, declination, obliquity.
% Units: radians; jd*: Julian days TT/UT1; delta_t: seconds; height_m: metres.
% Distances: Moon/observer km, Sun au; pressure hPa; temperature degrees C.
% Calendar: year/month integers, day fractional; kind: twilight code 0..2.
% Output: longitude, latitude, C field names and units.
% Errors: ricemath:sky:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_sky_call('equatorial_to_ecliptic', right_ascension, declination, obliquity);
end
