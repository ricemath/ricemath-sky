function varargout = ecliptic_to_equatorial(longitude, latitude, obliquity)
% ECLIPTIC_TO_EQUATORIAL Call the C library's ecliptic_to_equatorial function.
% Usage: out = ricemath.sky.ecliptic_to_equatorial(longitude, latitude, obliquity)
% Inputs: longitude, latitude, obliquity.
% Units: angles: radians; jd*: Julian days TT/UT1; delta_t: seconds; height_m: metres.
% Distances: Moon/observer km, Sun au; pressure hPa; temperature degrees C.
% year: decimal years (julian_day: integer); month integer; day fractional days.
% rho*: equatorial radii; events: UT1 days; has_*: flags; quarter: code 0..3.
% kind: twilight code 0..2; real arrays broadcast; results keep input shape.
% Output: right_ascension, declination.
% [out, err]: C errors return [] and detail; err is [] on success.
% Errors: ricemath:sky:<C kind name>, with Rust Display text.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_sky_call('ecliptic_to_equatorial', longitude, latitude, obliquity);
end
