function out = topocentric_equatorial(right_ascension, declination, distance_km, latitude, height_m, local_sidereal_time)
% TOPOCENTRIC_EQUATORIAL Call the C library's topocentric_equatorial function.
% Usage: out = ricemath.sky.topocentric_equatorial(right_ascension, declination, distance_km, latitude, height_m, local_sidereal_time)
% Inputs: right_ascension, declination, distance_km, latitude, height_m, local_sidereal_time.
% Units: radians; jd*: Julian days TT/UT1; delta_t: seconds; height_m: metres.
% Distances: Moon/observer km, Sun au; pressure hPa; temperature degrees C.
% Calendar: year/month integers, day fractional; kind: twilight code 0..2.
% Output: right_ascension, declination, C field names and units.
% Errors: ricemath:sky:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_sky_call('topocentric_equatorial', right_ascension, declination, distance_km, latitude, height_m, local_sidereal_time);
end
