function out = jd_from_unix(seconds)
% JD_FROM_UNIX Call the C library's jd_from_unix function.
% Usage: out = ricemath.sky.jd_from_unix(seconds)
% Inputs: seconds.
% Units: angles: radians; jd*: Julian days TT/UT1; delta_t: seconds; height_m: metres.
% Distances: Moon/observer km, Sun au; pressure hPa; temperature degrees C.
% year: decimal years (julian_day: integer); month integer; day fractional days.
% rho*: equatorial radii; events: UT1 days; has_*: flags; quarter: code 0..3.
% kind: twilight code 0..2; real arrays broadcast; results keep input shape.
% Output: double in radians.
% Errors: ricemath:sky:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_sky_call('jd_from_unix', seconds);
end
