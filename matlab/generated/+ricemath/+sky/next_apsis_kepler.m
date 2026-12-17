function varargout = next_apsis_kepler(jd_tt, apsis, epoch_jd_tt, mean_anomaly, mean_motion, semi_major_axis, eccentricity)
% NEXT_APSIS_KEPLER Call the C library's next_apsis_kepler function.
% Usage: out = ricemath.sky.next_apsis_kepler(jd_tt, apsis, epoch_jd_tt, mean_anomaly, mean_motion, semi_major_axis, eccentricity)
% Inputs: jd_tt, apsis, epoch_jd_tt, mean_anomaly, mean_motion, semi_major_axis, eccentricity.
% Units: angles: radians; jd*: Julian days TT/UT1; delta_t: seconds; height_m: metres.
% Distances: Moon/observer km, Sun au; pressure hPa; temperature degrees C.
% year: decimal years (julian_day: integer); month integer; day fractional days.
% rho*: equatorial radii; events: UT1 days; has_*: flags; quarter: code 0..3.
% kind: twilight code 0..2; real arrays broadcast; results keep input shape.
% Output: jd_tt, distance.
% [out, err]: C errors return [] and detail; err is [] on success.
% Errors: ricemath:sky:<C kind name>, with Rust Display text.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_sky_call('next_apsis_kepler', jd_tt, apsis, epoch_jd_tt, mean_anomaly, mean_motion, semi_major_axis, eccentricity);
end
