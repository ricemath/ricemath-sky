function out = equatorial_to_galactic(right_ascension, declination)
% EQUATORIAL_TO_GALACTIC Call the C library's equatorial_to_galactic function.
% Usage: out = ricemath.sky.equatorial_to_galactic(right_ascension, declination)
% Inputs: right_ascension, declination.
% Units: radians; jd*: Julian days TT/UT1; delta_t: seconds; height_m: metres.
% Distances: Moon/observer km, Sun au; pressure hPa; temperature degrees C.
% Calendar: year/month integers, day fractional; kind: twilight code 0..2.
% Output: longitude, latitude, C field names and units.
% Errors: ricemath:sky:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_sky_call('equatorial_to_galactic', right_ascension, declination);
end
