function varargout = refraction_from_apparent(altitude, pressure_hpa, temperature_c)
% REFRACTION_FROM_APPARENT Call the C library's refraction_from_apparent function.
% Usage: out = ricemath.sky.refraction_from_apparent(altitude, pressure_hpa, temperature_c)
% Inputs: altitude, pressure_hpa, temperature_c.
% Units: angles: radians; jd*: Julian days TT/UT1; delta_t: seconds; height_m: metres.
% Distances: Moon/observer km, Sun au; pressure hPa; temperature degrees C.
% year: decimal years (julian_day: integer); month integer; day fractional days.
% rho*: equatorial radii; events: UT1 days; has_*: flags; quarter: code 0..3.
% kind: twilight code 0..2; real arrays broadcast; results keep input shape.
% Output: double in radians.
% [out, err]: C errors return [] and detail; err is [] on success.
% Errors: ricemath:sky:<C kind name>, with Rust Display text.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_sky_call('refraction_from_apparent', altitude, pressure_hpa, temperature_c);
end
