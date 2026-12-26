function varargout = sun_times(year, month, day, utc_offset_hours, latitude_deg, longitude_deg)
% SUN_TIMES Call the C library's sun_times function.
% Usage: out = ricemath.sky.sun_times(year, month, day, utc_offset_hours, latitude_deg, longitude_deg)
% Inputs: year, month, day, utc_offset_hours, latitude_deg, longitude_deg.
% Units: angles: radians; jd*: Julian days TT/UT1; delta_t: seconds; height_m: metres.
% Distances: Moon/observer km, Sun au; pressure hPa; temperature degrees C.
% year: decimal years (julian_day: integer); month integer; day fractional days.
% rho*: equatorial radii; events: UT1 days; has_*: flags; quarter: code 0..3.
% kind: twilight code 0..2; real arrays broadcast; results keep input shape.
% Output: sunrise, noon, sunset, civil_dawn, civil_dusk, nautical_dawn, nautical_dusk, astronomical_dawn, astronomical_dusk, has_sunrise, has_noon, has_sunset, has_civil_dawn, has_civil_dusk, has_nautical_dawn, has_nautical_dusk, has_astronomical_dawn, has_astronomical_dusk, day_length, kind, delta_t.
% [out, err]: C errors return [] and detail; err is [] on success.
% Errors: ricemath:sky:<C kind name>, with Rust Display text.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_sky_call('sun_times', year, month, day, utc_offset_hours, latitude_deg, longitude_deg);
end
