function [guarded, state] = ricemath_sky_guard(body)
    % RICEMATH_SKY_GUARD Wrap a user function so that no error reaches the C library.
    % Usage: [guarded, state] = ricemath_sky_guard(body); state('error') keeps the MException.
    % Copyright (c) 2026 Kevin J. Rice
    state = containers.Map();
    guarded = @(jd_tt) guard_run(body, state, jd_tt);
end

function [right_ascension, declination, standard_altitude] = guard_run(body, state, jd_tt)
    % GUARD_RUN Call body; on any error keep the exception and return NaN.
    % Copyright (c) 2026 Kevin J. Rice
    try
        [right_ascension, declination, standard_altitude] = body(jd_tt);
    catch caught
        state('error') = caught;
        right_ascension = NaN;
        declination = NaN;
        standard_altitude = NaN;
    end
end
