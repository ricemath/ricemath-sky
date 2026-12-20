function varargout = constellation_at(right_ascension, declination, jd_tt, boundaries)
% CONSTELLATION_AT Call the C library's constellation_at function.
% Usage: out = ricemath.sky.constellation_at(right_ascension, declination, jd_tt, boundaries)
% Inputs: right_ascension, declination, jd_tt, boundaries.
% Units: angles: radians; jd*: Julian days TT/UT1; delta_t: seconds; height_m: metres.
% Distances: Moon/observer km, Sun au; pressure hPa; temperature degrees C.
% year: decimal years (julian_day: integer); month integer; day fractional days.
% rho*: equatorial radii; events: UT1 days; has_*: flags; quarter: code 0..3.
% kind: twilight code 0..2; real arrays broadcast; results keep input shape.
% boundaries: N x 4 matrix, one row per boundary: ra_low, ra_high, dec_low
% (radians) and the label packed as 65536*a + 256*b + c; [] is an empty table.
% abbreviation: the packed label of the match, 0 when has_match is 0.
% Example: r = ricemath.sky.constellation_at(right_ascension, declination, jd_tt, []);
% Output: has_match, abbreviation.
% [out, err]: C errors return [] and detail; err is [] on success.
% Errors: ricemath:sky:<C kind name>, with Rust Display text.
% Copyright (c) 2026 Kevin J. Rice
[varargout{1:nargout}] = ricemath_sky_call('constellation_at', right_ascension, declination, jd_tt, {boundaries});
end
