function varargout = greenwich_apparent_sidereal_time(jd_ut1, jd_tt)
% GREENWICH_APPARENT_SIDEREAL_TIME Call the C library's greenwich_apparent_sidereal_time function.
% Usage: out = ricemath.sky.greenwich_apparent_sidereal_time(jd_ut1, jd_tt)
% Inputs: jd_ut1, jd_tt.
% Units: angles: radians; jd*: Julian days TT/UT1; delta_t: seconds; height_m: metres.
% Distances: Moon/observer km, Sun au; pressure hPa; temperature degrees C.
% year: decimal years (julian_day: integer); month integer; day fractional days.
% rho*: equatorial radii; events: UT1 days; has_*: flags; quarter: code 0..3.
% kind: twilight code 0..2; real arrays broadcast; results keep input shape.
% Output: double in radians.
% [out, err]: C errors return [] and detail; err is [] on success.
% Errors: ricemath:sky:<C kind name>, with Rust Display text.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_sky_call('greenwich_apparent_sidereal_time', jd_ut1, jd_tt);
end
