function varargout = equatorial_to_ecliptic(right_ascension, declination, obliquity)
% EQUATORIAL_TO_ECLIPTIC Call the C library's equatorial_to_ecliptic function.
% Usage: out = ricemath.sky.equatorial_to_ecliptic(right_ascension, declination, obliquity)
% Inputs: right_ascension, declination, obliquity.
% Units: angles: radians; jd*: Julian days TT/UT1; delta_t: seconds; height_m: metres.
% Distances: Moon/observer km, Sun au; pressure hPa; temperature degrees C.
% year: decimal years (julian_day: integer); month integer; day fractional days.
% rho*: equatorial radii; events: UT1 days; has_*: flags; quarter: code 0..3.
% kind: twilight code 0..2; real arrays broadcast; results keep input shape.
% Output: longitude, latitude.
% [out, err]: C errors return [] and detail; err is [] on success.
% Errors: ricemath:sky:<C kind name>, with Rust Display text.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_sky_call('equatorial_to_ecliptic', right_ascension, declination, obliquity);
end
