function varargout = planet_transit_search(jd_tt_start, jd_tt_end, sun_radius_km, planet_radius_km, sun, planet)
% PLANET_TRANSIT_SEARCH Call the C library's planet_transit_search function.
% Usage: out = ricemath.sky.planet_transit_search(jd_tt_start, jd_tt_end, sun_radius_km, planet_radius_km, sun, planet)
% Inputs: jd_tt_start, jd_tt_end, sun_radius_km, planet_radius_km, sun, planet.
% Units: angles: radians; jd*: Julian days TT/UT1; delta_t: seconds; height_m: metres.
% Distances: Moon/observer km, Sun au; pressure hPa; temperature degrees C.
% year: decimal years (julian_day: integer); month integer; day fractional days.
% rho*: equatorial radii; events: UT1 days; has_*: flags; quarter: code 0..3.
% kind: twilight code 0..2; real arrays broadcast; results keep input shape.
% sun: function handle; [right_ascension, declination, distance_au] = sun(jd_tt),
% real scalars; an error in it reaches the caller.
% planet: function handle; [right_ascension, declination, distance_au] = planet(jd_tt),
% real scalars; an error in it reaches the caller.
% Output: has_transit, has_interior, exterior_ingress, interior_ingress, greatest, interior_egress, exterior_egress, min_separation.
% [out, err]: C errors return [] and detail; err is [] on success.
% Errors: ricemath:sky:<C kind name>, with Rust Display text.
% Copyright (c) 2026 Kevin J. Rice
if ~isa(sun, 'function_handle')
    error('ricemath:sky:invalid_input', 'sun: expected a function handle');
end
if ~isa(planet, 'function_handle')
    error('ricemath:sky:invalid_input', 'planet: expected a function handle');
end
state = containers.Map();
sun_guarded = ricemath_sky_guard(sun, state);
planet_guarded = ricemath_sky_guard(planet, state);
try
    [varargout{1:nargout}] = ricemath_sky_call('planet_transit_search', jd_tt_start, jd_tt_end, sun_radius_km, planet_radius_km, sun_guarded, planet_guarded);
catch caught
    if isKey(state, 'error')
        rethrow(state('error'));
    end
    rethrow(caught);
end
end
