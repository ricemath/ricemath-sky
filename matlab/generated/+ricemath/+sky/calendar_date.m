function out = calendar_date(jd)
% CALENDAR_DATE Call the C library's calendar_date function.
% Usage: out = ricemath.sky.calendar_date(jd)
% Inputs: jd.
% Units: radians; jd*: Julian days TT/UT1; delta_t: seconds; height_m: metres.
% Distances: Moon/observer km, Sun au; pressure hPa; temperature degrees C.
% Calendar: year/month integers, day fractional; kind: twilight code 0..2.
% Output: year, month, day, C field names and units.
% Errors: ricemath:sky:<C kind name>, with C field and reason.
% Copyright (c) 2026 Kevin J. Rice
out = ricemath_sky_call('calendar_date', jd);
end
