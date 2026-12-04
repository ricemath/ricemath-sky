function out = phase_angle(elongation, sun_distance_km, moon_distance_km)
% PHASE_ANGLE Call the C library's phase_angle function.
% Usage: out = ricemath.sky.phase_angle(elongation, sun_distance_km, moon_distance_km)
% Inputs: elongation, sun_distance_km, moon_distance_km.
% Units: radians; jd*: Julian days TT/UT1; delta_t: seconds; height_m: metres.
% Distances: Moon/observer km, Sun au; pressure hPa; temperature degrees C.
% Calendar: year/month integers, day fractional; kind: twilight code 0..2.
% Output: double, C field names and units.
% Errors: ricemath:sky:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_sky_call('phase_angle', elongation, sun_distance_km, moon_distance_km);
end
