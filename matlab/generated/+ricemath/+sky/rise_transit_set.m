function varargout = rise_transit_set(jd_ut1_start, delta_t, latitude, longitude, body)
% RISE_TRANSIT_SET Call the C library's rise_transit_set function.
% Usage: out = ricemath.sky.rise_transit_set(jd_ut1_start, delta_t, latitude, longitude, body)
% Inputs: jd_ut1_start, delta_t, latitude, longitude, body.
% Units: angles: radians; jd*: Julian days TT/UT1; delta_t: seconds; height_m: metres.
% Distances: Moon/observer km, Sun au; pressure hPa; temperature degrees C.
% year: decimal years (julian_day: integer); month integer; day fractional days.
% rho*: equatorial radii; events: UT1 days; has_*: flags; quarter: code 0..3.
% kind: twilight code 0..2; real arrays broadcast; results keep input shape.
% body: function handle; [right_ascension, declination, standard_altitude] = body(jd_tt),
% real scalars; an error in it reaches the caller.
% Output: rise, transit, set, has_rise, has_transit, has_set.
% [out, err]: C errors return [] and detail; err is [] on success.
% Errors: ricemath:sky:<C kind name>, with Rust Display text.
% Copyright (c) 2026 Kevin J. Rice
if ~isa(body, 'function_handle')
    error('ricemath:sky:invalid_input', 'body: expected a function handle');
end
state = containers.Map();
body_guarded = ricemath_sky_guard(body, state);
try
    [varargout{1:nargout}] = ricemath_sky_call('rise_transit_set', jd_ut1_start, delta_t, latitude, longitude, body_guarded);
catch caught
    if isKey(state, 'error')
        rethrow(state('error'));
    end
    rethrow(caught);
end
end
