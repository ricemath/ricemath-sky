function out = illuminated_fraction(phase_angle)
% ILLUMINATED_FRACTION Call the C library's illuminated_fraction function.
% Usage: out = ricemath.sky.illuminated_fraction(phase_angle)
% Inputs: phase_angle.
% Units: radians; jd*: Julian days TT/UT1; delta_t: seconds; height_m: metres.
% Distances: Moon/observer km, Sun au; pressure hPa; temperature degrees C.
% Calendar: year/month integers, day fractional; kind: twilight code 0..2.
% Output: double, C field names and units.
% Errors: ricemath:sky:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_sky_call('illuminated_fraction', phase_angle);
end
