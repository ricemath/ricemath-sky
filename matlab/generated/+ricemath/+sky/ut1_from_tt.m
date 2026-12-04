function out = ut1_from_tt(jd_tt, delta_t)
% UT1_FROM_TT Call the C library's ut1_from_tt function.
% Usage: out = ricemath.sky.ut1_from_tt(jd_tt, delta_t)
% Inputs: jd_tt, delta_t.
% Units: angles: radians; jd*: Julian days TT/UT1; delta_t: seconds; height_m: metres.
% Distances: Moon/observer km, Sun au; pressure hPa; temperature degrees C.
% year: decimal years (julian_day: integer); month integer; day fractional days.
% rho*: equatorial radii; events: UT1 days; has_*: flags; quarter: code 0..3.
% kind: twilight code 0..2; real arrays broadcast; results keep input shape.
% Output: double in UT1 Julian days.
% Errors: ricemath:sky:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_sky_call('ut1_from_tt', jd_tt, delta_t);
end
