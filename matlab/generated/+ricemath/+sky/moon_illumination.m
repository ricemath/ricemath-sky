function out = moon_illumination(jd_tt)
% MOON_ILLUMINATION Call the C library's moon_illumination function.
% Usage: out = ricemath.sky.moon_illumination(jd_tt)
% Inputs: jd_tt.
% Units: radians; jd*: Julian days TT/UT1; delta_t: seconds; height_m: metres.
% Distances: Moon/observer km, Sun au; pressure hPa; temperature degrees C.
% Calendar: year/month integers, day fractional; kind: twilight code 0..2.
% Output: elongation, phase_angle, illuminated_fraction, C field names and units.
% Errors: ricemath:sky:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_sky_call('moon_illumination', jd_tt);
end
