function varargout = moon_rise_set(jd_ut1_start, delta_t, latitude, longitude)
% MOON_RISE_SET Call the C library's moon_rise_set function.
% Usage: out = ricemath.sky.moon_rise_set(jd_ut1_start, delta_t, latitude, longitude)
% Inputs: jd_ut1_start, delta_t, latitude, longitude.
% Units: angles: radians; jd*: Julian days TT/UT1; delta_t: seconds; height_m: metres.
% Distances: Moon/observer km, Sun au; pressure hPa; temperature degrees C.
% year: decimal years (julian_day: integer); month integer; day fractional days.
% rho*: equatorial radii; events: UT1 days; has_*: flags; quarter: code 0..3.
% kind: twilight code 0..2; real arrays broadcast; results keep input shape.
% Output: rise, transit, set, has_rise, has_transit, has_set.
% [out, err]: C errors return [] and detail; err is [] on success.
% Errors: ricemath:sky:<C kind name>, with Rust Display text.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_sky_call('moon_rise_set', jd_ut1_start, delta_t, latitude, longitude);
end
