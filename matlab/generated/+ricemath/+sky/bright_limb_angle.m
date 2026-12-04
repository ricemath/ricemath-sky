function out = bright_limb_angle(sun_right_ascension, sun_declination, moon_right_ascension, moon_declination)
% BRIGHT_LIMB_ANGLE Call the C library's bright_limb_angle function.
% Usage: out = ricemath.sky.bright_limb_angle(sun_right_ascension, sun_declination, moon_right_ascension, moon_declination)
% Inputs: sun_right_ascension, sun_declination, moon_right_ascension, moon_declination.
% Units: radians; jd*: Julian days TT/UT1; delta_t: seconds; height_m: metres.
% Distances: Moon/observer km, Sun au; pressure hPa; temperature degrees C.
% Calendar: year/month integers, day fractional; kind: twilight code 0..2.
% Output: double, C field names and units.
% Errors: ricemath:sky:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_sky_call('bright_limb_angle', sun_right_ascension, sun_declination, moon_right_ascension, moon_declination);
end
