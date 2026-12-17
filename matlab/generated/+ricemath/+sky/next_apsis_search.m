function varargout = next_apsis_search(jd_tt, apsis, step_days, distance)
% NEXT_APSIS_SEARCH Call the C library's next_apsis_search function.
% Usage: out = ricemath.sky.next_apsis_search(jd_tt, apsis, step_days, distance)
% Inputs: jd_tt, apsis, step_days, distance.
% Units: angles: radians; jd*: Julian days TT/UT1; delta_t: seconds; height_m: metres.
% Distances: Moon/observer km, Sun au; pressure hPa; temperature degrees C.
% year: decimal years (julian_day: integer); month integer; day fractional days.
% rho*: equatorial radii; events: UT1 days; has_*: flags; quarter: code 0..3.
% kind: twilight code 0..2; real arrays broadcast; results keep input shape.
% distance: function handle; distance_au = distance(jd_tt),
% real scalars; an error in it reaches the caller.
% Output: jd_tt, distance.
% [out, err]: C errors return [] and detail; err is [] on success.
% Errors: ricemath:sky:<C kind name>, with Rust Display text.
% Copyright (c) 2026 Kevin J. Rice
if ~isa(distance, 'function_handle')
    error('ricemath:sky:invalid_input', 'distance: expected a function handle');
end
state = containers.Map();
distance_guarded = ricemath_sky_guard(distance, state);
try
    [varargout{1:nargout}] = ricemath_sky_call('next_apsis_search', jd_tt, apsis, step_days, distance_guarded);
catch caught
    if isKey(state, 'error')
        rethrow(state('error'));
    end
    rethrow(caught);
end
end
