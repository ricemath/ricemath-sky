function varargout = local_solar_eclipse(jd_tt, delta_t, latitude, longitude, height_m)
% LOCAL_SOLAR_ECLIPSE Call the C library's local_solar_eclipse function.
% Usage: out = ricemath.sky.local_solar_eclipse(jd_tt, delta_t, latitude, longitude, height_m)
% Inputs: jd_tt, delta_t, latitude, longitude, height_m.
% Units: angles: radians; jd*: Julian days TT/UT1; delta_t: seconds; height_m: metres.
% Distances: Moon/observer km, Sun au; pressure hPa; temperature degrees C.
% year: decimal years (julian_day: integer); month integer; day fractional days.
% rho*: equatorial radii; events: UT1 days; has_*: flags; quarter: code 0..3.
% kind: twilight code 0..2; real arrays broadcast; results keep input shape.
% Output: has_eclipse, has_second_contact, has_third_contact, kind, maximum_jd_tt, maximum_sun_altitude, magnitude, moon_sun_ratio, first_contact_jd_tt, first_contact_sun_altitude, second_contact_jd_tt, second_contact_sun_altitude, third_contact_jd_tt, third_contact_sun_altitude, fourth_contact_jd_tt, fourth_contact_sun_altitude.
% [out, err]: C errors return [] and detail; err is [] on success.
% Errors: ricemath:sky:<C kind name>, with Rust Display text.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_sky_call('local_solar_eclipse', jd_tt, delta_t, latitude, longitude, height_m);
end
