function varargout = angular_separation(ra1, dec1, ra2, dec2)
% ANGULAR_SEPARATION Call the C library's angular_separation function.
% Usage: out = ricemath.sky.angular_separation(ra1, dec1, ra2, dec2)
% Inputs: ra1, dec1, ra2, dec2.
% Units: angles: radians; jd*: Julian days TT/UT1; delta_t: seconds; height_m: metres.
% Distances: Moon/observer km, Sun au; pressure hPa; temperature degrees C.
% year: decimal years (julian_day: integer); month integer; day fractional days.
% rho*: equatorial radii; events: UT1 days; has_*: flags; quarter: code 0..3.
% kind: twilight code 0..2; real arrays broadcast; results keep input shape.
% Output: double in radians.
% [out, err]: C errors return [] and detail; err is [] on success.
% Errors: ricemath:sky:<C kind name>, with Rust Display text.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_sky_call('angular_separation', ra1, dec1, ra2, dec2);
end
