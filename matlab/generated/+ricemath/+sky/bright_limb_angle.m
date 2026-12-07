function varargout = bright_limb_angle(sun_right_ascension, sun_declination, moon_right_ascension, moon_declination)
% BRIGHT_LIMB_ANGLE Call the C library's bright_limb_angle function.
% Usage: out = ricemath.sky.bright_limb_angle(sun_right_ascension, sun_declination, moon_right_ascension, moon_declination)
% Inputs: sun_right_ascension, sun_declination, moon_right_ascension, moon_declination.
% Units: angles: radians; jd*: Julian days TT/UT1; delta_t: seconds; height_m: metres.
% Distances: Moon/observer km, Sun au; pressure hPa; temperature degrees C.
% year: decimal years (julian_day: integer); month integer; day fractional days.
% rho*: equatorial radii; events: UT1 days; has_*: flags; quarter: code 0..3.
% kind: twilight code 0..2; real arrays broadcast; results keep input shape.
% Output: double in radians.
% [out, err]: C errors return [] and detail; err is [] on success.
% Errors: ricemath:sky:<C kind name>, with Rust Display text.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_sky_call('bright_limb_angle', sun_right_ascension, sun_declination, moon_right_ascension, moon_declination);
end
