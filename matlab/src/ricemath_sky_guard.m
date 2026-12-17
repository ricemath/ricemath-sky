function [guarded, state] = ricemath_sky_guard(body, state)
    % RICEMATH_SKY_GUARD Wrap a user function so that no error reaches the C library.
    % Usage: [guarded, state] = ricemath_sky_guard(body); state('error') keeps the MException.
    % Give the same state to guard several functions of one call.
    % Copyright (c) 2026 Kevin J. Rice
    if nargin < 2
        state = containers.Map();
    end
    guarded = @(jd_tt) guard_run(body, state, jd_tt);
end

function varargout = guard_run(body, state, jd_tt)
    % GUARD_RUN Call body; on any error keep the exception and return NaN.
    % Copyright (c) 2026 Kevin J. Rice
    try
        [varargout{1:nargout}] = body(jd_tt);
    catch caught
        state('error') = caught;
        varargout = repmat({NaN}, 1, max(nargout, 1));
    end
end
